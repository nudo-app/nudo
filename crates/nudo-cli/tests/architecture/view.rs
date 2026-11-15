//! TUI state does not import the view, and the view does not write the state behind a
//! shared reference (ARCHITECTURE.md, "Rules and budgets": one direction, `view → state`).
//!
//! No list of modules is kept by hand: each file's role is read from the folder it sits in
//! (see [`role`]), so a new file is checked from the day it is added. For that to hold, no
//! module is declared with `#[path]`, and the leaves in `shared/` import nothing from the TUI
//! but each other.

use std::fs;

use crate::scan::{allow, code_lines, has_path_through, identifiers, strip_visibility};
use crate::{assert_no_violations, rust_files, source_files, workspace_root};

const TUI: &str = "crates/nudo-cli/src/tui";

/// The TUI's view: everything under `view/`.
const VIEW: &str = "view";

/// What a file of the TUI is, by where it sits.
#[derive(Debug, PartialEq)]
enum Role {
    /// `tui/mod.rs`, which wires the state to the view and may call both.
    Root,
    /// Everything under `view/`.
    View,
    /// Everything else: the state and its logic, which must not depend on the view.
    State,
}

/// The role of the file at `relative`, a path relative to `tui/`; `None` for the TUI's
/// tests (`tests/`), which reach into every layer.
fn role(relative: &str) -> Option<Role> {
    if relative == "mod.rs" {
        return Some(Role::Root);
    }
    match relative.split('/').next() {
        Some("tests") => None,
        Some(VIEW) => Some(Role::View),
        _ => Some(Role::State),
    }
}

/// The files of the TUI, with their paths relative to `tui/`.
fn tui_files() -> Vec<(String, String)> {
    rust_files(TUI)
        .into_iter()
        .map(|(path, src)| (path[TUI.len() + 1..].to_string(), src))
        .collect()
}

/// The TUI files whose [`role`] is the state.
fn state_sources() -> Vec<(String, String)> {
    tui_files()
        .into_iter()
        .filter(|(path, _)| role(path) == Some(Role::State))
        .collect()
}

/// Known reaches from state into the view, as (module, text of the offending line or `use`
/// statement). Empty since T10 (#411), and it stays so: an entry that matches nothing fails
/// the test, so one is only ever removed together with the code.
const VIEW_IMPORT_ALLOWLIST: &[(&str, &str)] = &[];

/// Where `src` reaches a view module, as (line number, code): a `use` statement that names
/// it, or a path through it such as `view::draw` (but not `preview::draw`).
fn view_imports(src: &str, views: &[&str]) -> Vec<(usize, String)> {
    let mut code = code_lines(src).into_iter();
    let mut found = Vec::new();
    while let Some((number, line)) = code.next() {
        let line = line.trim();
        if strip_visibility(line).starts_with("use ") {
            let statement = use_statement(line, &mut code);
            if identifiers(&statement).any(|id| views.contains(&id)) {
                found.push((number, statement));
            }
            continue;
        }
        if views.iter().any(|view| has_path_through(line, view)) {
            found.push((number, line.to_string()));
        }
    }
    found
}

/// The `use` statement that starts at `first`, joined into one line with the lines after it.
fn use_statement<'a>(first: &str, rest: &mut impl Iterator<Item = (usize, &'a str)>) -> String {
    let mut statement = first.to_string();
    while !statement.ends_with(';') {
        let Some((_, line)) = rest.next() else { break };
        statement.push(' ');
        statement.push_str(line.trim());
    }
    statement
}

/// The code of `src` with each `use` statement joined into one line, as (line number, code).
fn statements(src: &str) -> Vec<(usize, String)> {
    let mut code = code_lines(src).into_iter();
    let mut found = Vec::new();
    while let Some((number, line)) = code.next() {
        let line = line.trim();
        if strip_visibility(line).starts_with("use ") {
            found.push((number, use_statement(line, &mut code)));
        } else {
            found.push((number, line.to_string()));
        }
    }
    found
}

/// Reaches into the view that the allowlist does not cover, and allowlist entries that match
/// nothing, in `files` (path relative to `tui/`, source).
fn view_import_violations(files: &[(String, String)], allowlist: &[(&str, &str)]) -> Vec<String> {
    let mut violations = Vec::new();
    let mut matched = vec![false; allowlist.len()];
    for (module, src) in files {
        for (number, code) in view_imports(src, &[VIEW]) {
            if !allow(allowlist, &mut matched, module, &code) {
                violations.push(format!(
                    "{module}:{number} reaches the view with `{code}`: state must not depend \
                     on the view; move what it needs out of the view, into the state or a \
                     leaf module in shared/"
                ));
            }
        }
    }
    let unmatched = allowlist
        .iter()
        .zip(matched)
        .filter(|&(_, matched)| !matched);
    violations.extend(unmatched.map(|(&(module, needle), _)| {
        format!(
            "VIEW_IMPORT_ALLOWLIST has (\"{module}\", \"{needle}\"), which no longer matches \
             anything: remove it"
        )
    }));
    violations
}

/// Types that let a shared reference write: drawing reads `&App`, so a field of one of these
/// in the state is the view writing the state where nobody sees it.
const INTERIOR_MUTABILITY: &[&str] = &["Cell", "RefCell", "OnceCell", "UnsafeCell"];

/// Where `src` names a type of [`INTERIOR_MUTABILITY`] or `std::cell`, as (line number,
/// code).
fn cells(src: &str) -> Vec<(usize, String)> {
    code_lines(src)
        .into_iter()
        .filter(|(_, line)| {
            line.contains("std::cell")
                || line.contains("core::cell")
                || identifiers(line).any(|id| INTERIOR_MUTABILITY.contains(&id))
        })
        .map(|(number, line)| (number, line.trim().to_string()))
        .collect()
}

/// The cells in `files`, the state modules.
fn cell_violations(files: &[(String, String)]) -> Vec<String> {
    files
        .iter()
        .flat_map(|(module, src)| {
            cells(src).into_iter().map(move |(number, code)| {
                format!(
                    "{module}:{number} has `{code}`: the state is written through `&mut`, and \
                     drawing hands back what it settled in a `FrameMap` (`App::drawn`)"
                )
            })
        })
        .collect()
}

/// The directories under `tui/`, relative to it, in their subdirectories too.
fn tui_dirs() -> Vec<String> {
    let root = workspace_root().join(TUI);
    let mut found = Vec::new();
    let mut pending = vec![root.clone()];
    while let Some(dir) = pending.pop() {
        let entries =
            fs::read_dir(&dir).unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()));
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                let relative = path.strip_prefix(&root).unwrap();
                found.push(relative.display().to_string());
                pending.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The checks that would check nothing: a directory under `tui/` (`dirs`, outside its
/// tests) with no `.rs` file in it at any depth, and no state module at all among `files`
/// (paths relative to `tui/`).
fn empty_dir_violations(dirs: &[String], files: &[&str]) -> Vec<String> {
    let mut violations: Vec<String> = dirs
        .iter()
        .filter(|dir| role(&format!("{dir}/")).is_some())
        .filter(|dir| {
            let prefix = format!("{dir}/");
            !files.iter().any(|file| file.starts_with(&prefix))
        })
        .map(|dir| format!("tui/{dir} has no .rs file: remove it, or the checks pass on nothing"))
        .collect();
    if !files.iter().any(|file| role(file) == Some(Role::State)) {
        violations.push(format!(
            "no state module under {TUI}: the checks on the state check nothing"
        ));
    }
    violations
}

/// The `#[path]` attributes in `files`: a module declared that way sits somewhere other than
/// where its `mod` line says, and the checks read each file's role from where it sits.
fn path_attribute_violations(files: &[(String, String)]) -> Vec<String> {
    files
        .iter()
        .flat_map(|(path, src)| {
            code_lines(src)
                .into_iter()
                .filter(|(_, line)| line.trim().starts_with("#[path"))
                .map(move |(number, line)| {
                    format!(
                        "{path}:{number} has `{}`: declare the module where its file sits; the \
                         architecture checks read a module's role from its folder",
                        line.trim()
                    )
                })
        })
        .collect()
}

/// Whether `code` from the file `module` of `shared/` (path relative to `tui/`) names a part
/// of the TUI other than `shared/`: a path `crate::tui::x` with `x` not `shared`, a
/// `super::super`, or, from `shared/mod.rs`, any `super::`.
fn reaches_out_of_shared(module: &str, code: &str) -> bool {
    let through_crate = code
        .match_indices("crate::tui::")
        .any(|(at, needle)| !code[at + needle.len()..].starts_with("shared"));
    through_crate
        || code.contains("super::super")
        || (module == "shared/mod.rs" && has_path_through(code, "super"))
}

/// Where the files of `shared/` among `files` (paths relative to `tui/`) import from the
/// rest of the TUI.
fn shared_import_violations(files: &[(String, String)]) -> Vec<String> {
    files
        .iter()
        .filter(|(module, _)| module.starts_with("shared/"))
        .flat_map(|(module, src)| {
            statements(src)
                .into_iter()
                .filter(|(_, code)| reaches_out_of_shared(module, code))
                .map(move |(number, code)| {
                    format!(
                        "{module}:{number} reaches out of shared/ with `{code}`: the leaves \
                         import nothing from the TUI but each other; move what it needs into \
                         shared/ too"
                    )
                })
        })
        .collect()
}

#[test]
fn state_modules_do_not_import_the_view() {
    assert_no_violations(
        "TUI state that depends on the view",
        &view_import_violations(&state_sources(), VIEW_IMPORT_ALLOWLIST),
    );
}

#[test]
fn state_modules_hold_no_cells() {
    assert_no_violations(
        "TUI state that the view can write through a shared reference",
        &cell_violations(&state_sources()),
    );
}

#[test]
fn every_tui_directory_has_modules() {
    let files = tui_files();
    let paths: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    assert_no_violations(
        "TUI checks that check nothing",
        &empty_dir_violations(&tui_dirs(), &paths),
    );
}

#[test]
fn no_module_is_declared_with_a_path_attribute() {
    assert_no_violations(
        "modules declared with #[path]",
        &path_attribute_violations(&source_files()),
    );
}

#[test]
fn the_shared_leaves_import_only_each_other() {
    assert_no_violations(
        "shared/ modules that depend on the rest of the TUI",
        &shared_import_violations(&tui_files()),
    );
}

/// `(path, source)` pairs, as the checks take them.
fn owned(files: &[(&str, &str)]) -> Vec<(String, String)> {
    files
        .iter()
        .map(|&(path, src)| (path.to_string(), src.to_string()))
        .collect()
}

#[test]
fn roles_come_from_the_folder() {
    assert_eq!(role("mod.rs"), Some(Role::Root));
    assert_eq!(role("app.rs"), Some(Role::State));
    assert_eq!(role("app/list/grouped.rs"), Some(Role::State));
    assert_eq!(role("shared/mod.rs"), Some(Role::State));
    assert_eq!(role("runtime/event_loop.rs"), Some(Role::State));
    assert_eq!(role("view/mod.rs"), Some(Role::View));
    assert_eq!(role("view/detail.rs"), Some(Role::View));
    assert_eq!(role("tests/fixture.rs"), None);
    assert_eq!(role("viewer.rs"), Some(Role::State));
}

#[test]
fn empty_dir_check_catches_an_empty_folder_and_no_state() {
    let dirs = ["app".to_string(), "app/list".to_string()];
    let files = ["mod.rs", "app.rs", "app/list/grouped.rs"];
    assert_eq!(empty_dir_violations(&dirs, &files), Vec::<String>::new());

    let dirs = [
        "app".to_string(),
        "empty".to_string(),
        "tests".to_string(),
        "tests/snapshots".to_string(),
        "view".to_string(),
    ];
    let violations = empty_dir_violations(&dirs, &["mod.rs", "app/a.rs", "tests/b.rs"]);
    assert_eq!(violations.len(), 2, "{violations:#?}");
    assert!(violations[0].starts_with("tui/empty has no .rs file"));
    assert!(violations[1].starts_with("tui/view has no .rs file"));

    let violations = empty_dir_violations(&[], &["mod.rs", "view/a.rs"]);
    assert_eq!(violations.len(), 1, "{violations:#?}");
    assert!(violations[0].starts_with("no state module under"));
}

#[test]
fn path_attribute_scan_catches_the_attribute() {
    let src = "\
// #[path = \"in_a_comment.rs\"]
mod a;
#[path = \"elsewhere.rs\"]
mod b;
    #[path = \"nested.rs\"]
    mod c;
";
    let violations = path_attribute_violations(&owned(&[("x.rs", src)]));
    assert_eq!(violations.len(), 2, "{violations:#?}");
    assert!(violations[0].starts_with("x.rs:3 has `#[path = \"elsewhere.rs\"]`"));
    assert!(violations[1].starts_with("x.rs:5 has"));
}

#[test]
fn shared_scan_catches_reaches_out_of_the_leaves() {
    let src = "\
//! Read by `crate::tui::runtime` and the view.
use super::theme::X;
use crate::tui::shared::text;
use crate::tui::app::App;
use super::super::x;
use crate::tui::{
    app,
    shared,
};
pub(in crate::tui) fn f() {
    crate::tui::view::x();
}
#[cfg(test)]
mod tests {
    use crate::tui::app::App;
}
";
    let violations = shared_import_violations(&owned(&[
        ("shared/a.rs", src),
        (
            "shared/mod.rs",
            "use super::app;\npub(in crate::tui) mod a;\n",
        ),
        ("app/b.rs", "use crate::tui::view::x;\n"),
    ]));
    assert_eq!(violations.len(), 5, "{violations:#?}");
    assert!(violations[0].starts_with("shared/a.rs:4 reaches out of shared/"));
    assert!(violations[1].starts_with("shared/a.rs:5 "));
    assert!(violations[2].starts_with("shared/a.rs:6 ") && violations[2].contains("app, shared,"));
    assert!(violations[3].starts_with("shared/a.rs:11 "));
    assert!(violations[4].starts_with("shared/mod.rs:1 "));
}

#[test]
fn cell_scan_catches_the_types_and_their_module() {
    let src = "\
use std::cell::Cell;
struct A {
    offset: Cell<usize>,
    map: std::cell::RefCell<Map>,
    // A Cell in a comment.
    cell: usize,
    cells: Vec<Cellar>,
}
#[cfg(test)]
mod tests {
    use std::cell::Cell;
}
";
    let lines: Vec<usize> = cells(src).iter().map(|&(n, _)| n).collect();
    assert_eq!(lines, [1, 3, 4]);

    let violations = cell_violations(&owned(&[("a.rs", src)]));
    assert_eq!(violations.len(), 3, "{violations:#?}");
    assert!(violations[1].starts_with("a.rs:3 has `offset: Cell<usize>,`"));
}

#[test]
fn view_import_scan_catches_use_and_paths() {
    let src = "\
use super::view;
use super::{
    app,
    view,
};
use crate::tui::view::header::Header;
use ratatui::widgets::Paragraph;
fn f() {
    view::draw(f);
    preview::draw(app.view);
    let all = View::All;
    // view::x
}
";
    let found = view_imports(src, &["view"]);
    let lines: Vec<usize> = found.iter().map(|&(n, _)| n).collect();
    assert_eq!(lines, [1, 2, 6, 9]);
    assert_eq!(found[1].1, "use super::{ app, view, };");
    // A `use` cut short by the end of the file is still read.
    assert_eq!(view_imports("use super::{\n    view,", &["view"]).len(), 1);

    let violations = view_import_violations(
        &owned(&[("a.rs", src)]),
        &[
            ("a.rs", "view::draw"),
            ("a.rs", "use super::{"),
            ("a.rs", "view::removed"),
        ],
    );
    assert_eq!(violations.len(), 3, "{violations:#?}");
    assert!(violations[0].starts_with("a.rs:1 reaches the view"));
    assert!(violations[1].starts_with("a.rs:6 reaches the view"));
    assert!(violations[2].contains("view::removed"));
}
