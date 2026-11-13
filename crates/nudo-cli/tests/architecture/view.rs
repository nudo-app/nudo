//! TUI state does not import the view, and the view does not write the state behind a
//! shared reference (ARCHITECTURE.md, "Rules and budgets": one direction, `view → state`).

use crate::scan::{code_lines, identifiers, is_identifier_char, strip_visibility};
use crate::{assert_no_violations, read};

const TUI: &str = "crates/nudo-cli/src/tui";

/// TUI modules that hold state or logic. They must not depend on the view.
const STATE_MODULES: &[&str] = &[
    "shared/anim.rs",
    "app.rs",
    "app/changes.rs",
    "app/chrome.rs",
    "app/data.rs",
    "app/detail.rs",
    "app/focus.rs",
    "app/label_filter.rs",
    "app/links.rs",
    "app/list.rs",
    "app/list/grouped.rs",
    "app/modal.rs",
    "app/reorders.rs",
    "app/search.rs",
    "app/session.rs",
    "app/testing.rs",
    "app/views.rs",
    "runtime/effect.rs",
    "runtime/worker.rs",
    "runtime/write.rs",
    "runtime/state.rs",
    "app/undo.rs",
    "runtime/live.rs",
    "runtime/follow.rs",
    "shared/dates.rs",
    "shared/keymap.rs",
    "shared/links.rs",
    "runtime/msg.rs",
    "app/select.rs",
    "shared/at_date.rs",
    "app/task_index.rs",
    "runtime/delete_question.rs",
    "app/frame_map.rs",
    "components/mod.rs",
    "components/confirm.rs",
    "components/help.rs",
    "components/label_picker.rs",
    "components/picker.rs",
    "components/text_input.rs",
    "update/mod.rs",
    "update/detail.rs",
    "update/list.rs",
    "update/modal.rs",
    "update/mouse.rs",
    "update/sidebar.rs",
];

/// The view modules of the TUI: everything under `view/`.
const VIEW_MODULES: &[&str] = &["view"];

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

/// Whether `line` has a path `<module>::…` whose first segment is exactly `module`.
fn has_path_through(line: &str, module: &str) -> bool {
    line.match_indices(&format!("{module}::")).any(|(at, _)| {
        !line[..at]
            .chars()
            .next_back()
            .is_some_and(is_identifier_char)
    })
}

/// Reaches into the view that the allowlist does not cover, allowlist entries that match
/// nothing, and modules that are gone. `None` stands for a module that does not exist.
fn view_import_violations(
    modules: &[(&str, Option<&str>)],
    allowlist: &[(&str, &str)],
) -> Vec<String> {
    let mut violations = Vec::new();
    let mut matched = vec![false; allowlist.len()];
    for &(module, src) in modules {
        let Some(src) = src else {
            violations.push(format!(
                "{TUI}/{module} is gone: update STATE_MODULES with where its code went"
            ));
            continue;
        };
        for (number, code) in view_imports(src, VIEW_MODULES) {
            if !allow(allowlist, &mut matched, module, &code) {
                violations.push(format!(
                    "{module}:{number} reaches the view with `{code}`: state must not depend \
                     on the view; move what it needs out of the view, into the state or a \
                     leaf module"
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

/// The cells in the state modules. A module that does not exist has none here;
/// [`view_import_violations`] reports it.
fn cell_violations(modules: &[(&str, Option<&str>)]) -> Vec<String> {
    modules
        .iter()
        .filter_map(|&(module, src)| Some((module, src?)))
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

/// Whether an allowlist entry covers `code` in `module`, marking every entry that does.
fn allow(allowlist: &[(&str, &str)], matched: &mut [bool], module: &str, code: &str) -> bool {
    let mut allowed = false;
    for (&(listed, needle), matched) in allowlist.iter().zip(matched) {
        if listed == module && code.contains(needle) {
            *matched = true;
            allowed = true;
        }
    }
    allowed
}

/// The source of each of the [`STATE_MODULES`], `None` for one that does not exist.
fn state_sources() -> Vec<(&'static str, Option<String>)> {
    STATE_MODULES
        .iter()
        .map(|&module| (module, read(&format!("{TUI}/{module}"))))
        .collect()
}

fn borrowed<'a>(sources: &'a [(&'a str, Option<String>)]) -> Vec<(&'a str, Option<&'a str>)> {
    sources
        .iter()
        .map(|(module, src)| (*module, src.as_deref()))
        .collect()
}

#[test]
fn state_modules_do_not_import_the_view() {
    let sources = state_sources();
    assert_no_violations(
        "TUI state that depends on the view",
        &view_import_violations(&borrowed(&sources), VIEW_IMPORT_ALLOWLIST),
    );
}

#[test]
fn state_modules_hold_no_cells() {
    let sources = state_sources();
    assert_no_violations(
        "TUI state that the view can write through a shared reference",
        &cell_violations(&borrowed(&sources)),
    );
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

    let violations = cell_violations(&[("a.rs", Some(src)), ("gone.rs", None)]);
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
        &[("a.rs", Some(src)), ("gone.rs", None)],
        &[
            ("a.rs", "view::draw"),
            ("a.rs", "use super::{"),
            ("a.rs", "view::removed"),
        ],
    );
    assert_eq!(violations.len(), 4, "{violations:#?}");
    assert!(violations[0].starts_with("a.rs:1 reaches the view"));
    assert!(violations[1].starts_with("a.rs:6 reaches the view"));
    assert!(violations[2].contains("gone.rs is gone"));
    assert!(violations[3].contains("view::removed"));
}
