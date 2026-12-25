//! The TUI's role folders are layers (ADR 0035; ARCHITECTURE.md, "Rules and budgets"): a
//! module imports from its own folder and from the folders its row of [`LAYERS`] allows,
//! and only the runtime talks to the outside world ([`OUTSIDE_WORLD`], [`DISK_METHODS`]; ADR 0141).
//!
//! Each file's layer is read from the folder it sits in, as in `view.rs`, so a new file is
//! checked from the day it is added. Every `use` (its `{…}` groups expanded) and every path
//! in the code is resolved from the file's module path: `super::` climbs from it, `self::`
//! stays in it, and `crate::tui::<folder>` names a layer. Comments and `#[cfg(test)]`
//! modules are skipped, as is `tui/tests/`, which reaches into every layer.
//!
//! A path that hides where it leads cannot be checked, so outside the root a `use` may not
//! bring in `crate`, `crate::tui` or `std` whole, by a glob or under another name
//! ([`OPAQUE`]). A `super::` inside an inline module that is not a test (`mod x { … }`) is
//! read one level too high, as the module path comes from the file alone; outside
//! `tui/mod.rs`, the TUI has none.

use crate::assert_no_violations;
use crate::scan::{is_identifier_char, statements, strip_visibility};
use crate::view::tui_files;

/// What `tui/mod.rs` is: the root, which wires the runtime to the view and may import
/// anything.
const ROOT: &str = "mod.rs";

/// The role folders, each with the other folders it may import from. `app.rs` is the top
/// of `app/`.
const LAYERS: &[(&str, &[&str])] = &[
    ("shared", &[]),
    ("components", &["shared"]),
    ("app", &["shared", "components"]),
    ("update", &["shared", "components", "app"]),
    ("view", &["shared", "components", "app"]),
    ("runtime", &["shared", "components", "app", "update"]),
];

/// The paths that reach the outside world, which only the runtime and the root may name:
/// the server, the network, files, processes, the environment and the terminal (ADR 0141).
const OUTSIDE_WORLD: &[&[&str]] = &[
    &["crate", "client"],
    &["ureq"],
    &["std", "fs"],
    &["std", "process"],
    &["std", "net"],
    &["std", "env"],
    &["terminal_colorsaurus"],
];

/// The methods that ask the disk about a path, searched as `.name(`: outside the runtime
/// they are as much the outside world as `std::fs` (ADR 0141).
const DISK_METHODS: &[&str] = &[
    "canonicalize",
    "exists",
    "try_exists",
    "metadata",
    "symlink_metadata",
    "is_file",
    "is_dir",
    "is_symlink",
    "read_dir",
    "read_link",
];

/// The files outside the runtime that may call [`DISK_METHODS`], as a written exception of
/// ADR 0141: `App::resolve_local_paths` looks up the local paths of notes on the main thread.
/// They may also open a file to read how it starts ([`DISK_EXCEPTION_PATH`]).
const DISK_EXCEPTIONS: &[&str] = &["app/local_paths.rs"];

/// The one path of [`OUTSIDE_WORLD`] that [`DISK_EXCEPTIONS`] may name (ADR
/// 2026-12-25-the-tui-asks-before-opening-a-file-that-can-run).
const DISK_EXCEPTION_PATH: &[&str] = &["std", "fs", "File", "open"];

/// The disk methods called in `code`, one statement of source: each name found as `.name(`.
fn disk_calls(code: &str) -> Vec<&'static str> {
    DISK_METHODS
        .iter()
        .copied()
        .filter(|name| code.contains(&format!(".{name}(")))
        .collect()
}

/// The layer of the file at `relative`, a path relative to `tui/`: its first folder, or
/// `app` for `app.rs`; [`ROOT`] for `mod.rs`; `None` for the TUI's tests.
fn layer(relative: &str) -> Option<&str> {
    if relative == ROOT {
        return Some(ROOT);
    }
    match relative.split('/').next() {
        Some("tests") => None,
        Some("app.rs") => Some("app"),
        first => first,
    }
}

/// The module path of the file at `relative` under `crate::tui`: `a/b.rs` is `a::b`,
/// `a/mod.rs` is `a`, and `mod.rs` is the TUI itself.
fn module_path(relative: &str) -> Vec<&str> {
    let relative = relative.strip_suffix(".rs").unwrap_or(relative);
    let mut path: Vec<&str> = relative.split('/').collect();
    if path.last() == Some(&"mod") {
        path.pop();
    }
    path
}

/// The paths a `use` statement brings in, each as its segments joined by `::`, with its
/// `{…}` groups expanded, `as` renames dropped, a leading `::` and a trailing `self` taken
/// off: `use a::{b, c::{self, d as e}};` brings `a::b`, `a::c` and `a::c::d`.
fn use_paths(statement: &str) -> Vec<String> {
    let tree = strip_visibility(statement.trim());
    let tree = tree.strip_prefix("use ").unwrap_or(tree);
    let tree = tree.trim_end_matches(';');
    let mut words = tree.split_whitespace().peekable();
    let mut compact = String::new();
    while let Some(word) = words.next() {
        if word == "as" {
            // The new name, and whatever closes the group after it.
            let name = words.next().unwrap_or_default();
            compact.push_str(name.trim_start_matches(is_identifier_char));
            continue;
        }
        compact.push_str(word);
    }
    let mut paths = Vec::new();
    expand(
        compact.strip_prefix("::").unwrap_or(&compact),
        "",
        &mut paths,
    );
    paths
        .into_iter()
        .map(|path| path.strip_suffix("::self").unwrap_or(&path).to_string())
        .collect()
}

/// Pushes onto `out` the paths of `tree`, a use tree without spaces, under `prefix`.
fn expand(tree: &str, prefix: &str, out: &mut Vec<String>) {
    let Some(open) = tree.find('{') else {
        if !tree.is_empty() {
            out.push(format!("{prefix}{tree}"));
        }
        return;
    };
    let head = format!("{prefix}{}", &tree[..open]);
    let inner = tree[open + 1..]
        .strip_suffix('}')
        .unwrap_or(&tree[open + 1..]);
    let (mut depth, mut start) = (0, 0);
    for (at, c) in inner.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            ',' if depth == 0 => {
                expand(&inner[start..at], &head, out);
                start = at + 1;
            }
            _ => {}
        }
    }
    expand(&inner[start..], &head, out);
}

/// The paths in `code`, a line that is not a `use`: each run of identifiers joined by `::`
/// that has at least one `::`, such as `super::view::draw` in `super::view::draw(f)`.
fn inline_paths(code: &str) -> Vec<String> {
    code.split(|c: char| !is_identifier_char(c) && c != ':')
        .map(|run| run.trim_matches(':'))
        .filter(|run| run.contains("::"))
        .map(str::to_string)
        .collect()
}

/// `path`, as written in the module `module` (see [`module_path`]), from the crate's root:
/// `super::` and `self::` are resolved; any other path is returned as it is, as it starts
/// at the crate's root, at another crate, or at a module or item of `module` itself.
fn absolute(module: &[&str], path: &str) -> Vec<String> {
    let mut segments = path.split("::").peekable();
    if !matches!(segments.peek(), Some(&("super" | "self"))) {
        return segments.map(str::to_string).collect();
    }
    let mut base: Vec<String> = ["crate", "tui"]
        .iter()
        .chain(module)
        .map(ToString::to_string)
        .collect();
    while let Some(&first) = segments.peek() {
        match first {
            "super" => {
                base.pop();
            }
            "self" => {}
            _ => break,
        }
        segments.next();
    }
    base.extend(segments.map(str::to_string));
    base
}

/// The role folder that an absolute path (see [`absolute`]) reaches into, if any.
fn folder_of(path: &[String]) -> Option<&str> {
    match path {
        [krate, tui, folder, ..] if krate == "crate" && tui == "tui" => {
            let folder = folder.as_str();
            LAYERS
                .iter()
                .any(|&(name, _)| name == folder)
                .then_some(folder)
        }
        _ => None,
    }
}

/// Whether the layer `from` may import from the role folder `to`.
fn may_import(from: &str, to: &str) -> bool {
    from == ROOT
        || from == to
        || LAYERS
            .iter()
            .any(|&(name, allowed)| name == from && allowed.contains(&to))
}

/// Whether an absolute path reaches the outside world (see [`OUTSIDE_WORLD`]).
fn reaches_outside(path: &[String]) -> bool {
    OUTSIDE_WORLD
        .iter()
        .any(|prefix| path.len() >= prefix.len() && path.iter().zip(*prefix).all(|(a, b)| a == b))
}

/// The roots that a `use` must not bring in whole, by a glob or under another name: what
/// comes through them is out of sight of the check (`use crate::tui as t;` and then
/// `t::view::x`, `use std as s;` and then `s::fs::read`).
const OPAQUE: &[&[&str]] = &[&["crate"], &["crate", "tui"], &["std"]];

/// Whether `path`, an absolute path that a `use` brings in, is one of [`OPAQUE`], with or
/// without a glob after it.
fn hides_its_paths(path: &[String]) -> bool {
    let path = match path {
        [rest @ .., glob] if glob == "*" => rest,
        _ => path,
    };
    OPAQUE
        .iter()
        .any(|root| path.len() == root.len() && path.iter().zip(*root).all(|(a, b)| a == b))
}

/// A path in the source of a module: where it is, and whether a `use` brings it in.
struct Reach {
    number: usize,
    code: String,
    /// From the crate's root (see [`absolute`]).
    target: Vec<String>,
    by_use: bool,
}

/// The paths in `src`, the source of the file at `relative`.
fn reaches(relative: &str, src: &str) -> Vec<Reach> {
    let module = module_path(relative);
    let mut found = Vec::new();
    for (number, code) in statements(src) {
        let by_use = strip_visibility(&code).starts_with("use ");
        let paths = if by_use {
            use_paths(&code)
        } else {
            inline_paths(&code)
        };
        for path in paths {
            found.push(Reach {
                number,
                code: code.clone(),
                target: absolute(&module, &path),
                by_use,
            });
        }
    }
    found
}

/// Where `files` (path relative to `tui/`, source) break a row of [`LAYERS`] or name the
/// outside world outside the runtime, and the files whose folder has no row.
fn layer_violations(files: &[(String, String)]) -> Vec<String> {
    let mut violations = Vec::new();
    for (path, src) in files {
        let Some(from) = layer(path) else { continue };
        if from != ROOT && !LAYERS.iter().any(|&(name, _)| name == from) {
            violations.push(format!(
                "tui/{path} sits in {from}/, which has no row in LAYERS: add one, with the \
                 folders it may import from"
            ));
            continue;
        }
        let reaches = reaches(path, src);
        violations.extend(
            reaches
                .iter()
                .flat_map(|reach| reach_violations(path, from, reach)),
        );
        if from != ROOT && from != "runtime" && !DISK_EXCEPTIONS.contains(&path.as_str()) {
            for (number, code) in statements(src) {
                for name in disk_calls(&code) {
                    violations.push(format!(
                        "{path}:{number} asks the disk with `.{name}(`: only runtime/ talks to \
                         files; see ADR 0141 for the one exception"
                    ));
                }
            }
        }
    }
    violations
}

/// What is wrong with `reach`, a path in the file at `path` of the layer `from`.
fn reach_violations(path: &str, from: &str, reach: &Reach) -> Vec<String> {
    let Reach {
        number,
        code,
        target,
        by_use,
    } = reach;
    if from != ROOT && *by_use && hides_its_paths(target) {
        return vec![format!(
            "{path}:{number} brings in `{}` whole with `{code}`: import what it needs by its \
             full path, so that the layers can be checked",
            target.join("::")
        )];
    }
    let mut violations = Vec::new();
    if let Some(to) = folder_of(target).filter(|to| !may_import(from, to)) {
        violations.push(format!(
            "{path}:{number} reaches {to}/ with `{code}`: {from}/ may import only from {}; \
             move what both need to a lower layer",
            allowed(from)
        ));
    }
    if from != ROOT
        && from != "runtime"
        && reaches_outside(target)
        && !(DISK_EXCEPTIONS.contains(&path) && target == DISK_EXCEPTION_PATH)
    {
        violations.push(format!(
            "{path}:{number} reaches the outside world with `{code}`: only runtime/ talks to \
             the server, the network, files, processes, the environment and the terminal"
        ));
    }
    violations
}

/// The folders `from` may import from, for a message.
fn allowed(from: &str) -> String {
    let (_, allowed) = LAYERS.iter().find(|&&(name, _)| name == from).unwrap();
    if allowed.is_empty() {
        "itself".to_string()
    } else {
        allowed.join(", ")
    }
}

#[test]
fn the_tui_layers_import_only_downwards() {
    let files = tui_files();
    assert!(
        files.iter().any(|(path, _)| layer(path) == Some("runtime")),
        "no runtime module under tui/: the check checks nothing"
    );
    assert_no_violations(
        "TUI modules that break the layers",
        &layer_violations(&files),
    );
}

#[test]
fn layers_come_from_the_folder() {
    assert_eq!(layer("mod.rs"), Some(ROOT));
    assert_eq!(layer("app.rs"), Some("app"));
    assert_eq!(layer("app/list/grouped.rs"), Some("app"));
    assert_eq!(layer("shared/mod.rs"), Some("shared"));
    assert_eq!(layer("tests/fixture.rs"), None);
    assert_eq!(module_path("mod.rs"), Vec::<&str>::new());
    assert_eq!(module_path("app.rs"), ["app"]);
    assert_eq!(module_path("shared/mod.rs"), ["shared"]);
    assert_eq!(
        module_path("app/list/grouped.rs"),
        ["app", "list", "grouped"]
    );
}

#[test]
fn use_trees_are_expanded() {
    assert_eq!(use_paths("use super::App;"), ["super::App"]);
    assert_eq!(
        use_paths(
            "pub(in crate::tui) use crate::tui::{ app::{select::{A, B as C}, self}, view, };"
        ),
        [
            "crate::tui::app::select::A",
            "crate::tui::app::select::B",
            "crate::tui::app",
            "crate::tui::view",
        ]
    );
    assert_eq!(use_paths("use std::{fs as f, io};"), ["std::fs", "std::io"]);
    assert_eq!(use_paths("use ::ureq::Agent;"), ["ureq::Agent"]);
    assert_eq!(use_paths("use ::std::{fs, io};"), ["std::fs", "std::io"]);
    assert_eq!(use_paths("use crate::{self as k};"), ["crate"]);
    assert_eq!(
        inline_paths("let x = super::super::view::draw(f, Self::A, a.b);"),
        ["super::super::view::draw", "Self::A"]
    );
    let from = |module: &[&str], path| absolute(module, path).join("::");
    assert_eq!(
        from(&["app", "list"], "super::super::view::x"),
        "crate::tui::view::x"
    );
    assert_eq!(
        from(&["app", "list"], "self::grouped::x"),
        "crate::tui::app::list::grouped::x"
    );
    assert_eq!(
        from(&["app"], "super::super::client::Client"),
        "crate::client::Client"
    );
    assert_eq!(from(&["app"], "std::fs::read"), "std::fs::read");
}

/// `(path, source)` pairs, as the check takes them.
fn owned(files: &[(&str, &str)]) -> Vec<(String, String)> {
    files
        .iter()
        .map(|&(path, src)| (path.to_string(), src.to_string()))
        .collect()
}

#[test]
fn layer_check_catches_imports_against_the_table() {
    let app = "\
//! Talks to `crate::tui::update` in a comment only.
use super::App;
use super::super::shared::text;
use crate::tui::components::confirm::Confirm;
use crate::tui::update::delete_question;
pub(in crate::tui) fn f() {
    crate::tui::view::draw();
}
#[cfg(test)]
mod tests {
    use crate::tui::runtime::write;
}
";
    let violations = layer_violations(&owned(&[
        ("app/a.rs", app),
        // `super::super` from `app/list.rs` leaves `app/`; from `app/list/grouped.rs` it
        // does not.
        ("app/list.rs", "use super::super::view::x;\n"),
        ("app/list/grouped.rs", "use super::super::list::x;\n"),
        (
            "runtime/b.rs",
            "use crate::tui::update::update;\nuse crate::tui::view::x;\n",
        ),
        (
            "update/c.rs",
            "use crate::tui::{\n    app::{select::{A, B}, App},\n    view,\n};\n",
        ),
        (
            "shared/mod.rs",
            "pub(in crate::tui) mod a;\nuse super::app;\n",
        ),
        ("shared/a.rs", "use super::theme::X;\n"),
        (
            "mod.rs",
            "use view::x;\nuse crate::tui::view::y;\nuse runtime::z;\n",
        ),
        ("tests/d.rs", "use crate::tui::view::x;\n"),
        ("widgets/e.rs", "use crate::tui::app::App;\n"),
    ]));
    assert_eq!(violations.len(), 7, "{violations:#?}");
    assert!(
        violations[0].starts_with("app/a.rs:5 reaches update/"),
        "{}",
        violations[0]
    );
    assert!(violations[1].starts_with("app/a.rs:7 reaches view/"));
    assert!(violations[2].starts_with("app/list.rs:1 reaches view/"));
    assert!(violations[3].starts_with("runtime/b.rs:2 reaches view/"));
    assert!(violations[4].starts_with("update/c.rs:1 reaches view/"));
    assert!(
        violations[5].starts_with("shared/mod.rs:2 reaches app/")
            && violations[5].contains("only from itself")
    );
    assert!(violations[6].starts_with("tui/widgets/e.rs sits in widgets/"));
}

#[test]
fn layer_check_keeps_the_outside_world_in_the_runtime() {
    let app = "\
use ureq::Agent;
use std::{fs, io};
use super::super::super::client::Client;
fn f() {
    std::process::Command::new(\"open\");
    let s = ureq_free::x();
    let v = std::env::var(\"X\");
}
";
    let violations = layer_violations(&owned(&[
        ("app/a.rs", app),
        ("runtime/b.rs", app),
        ("mod.rs", app),
        (
            "view/c.rs",
            "use std::net::TcpStream;\nuse std::io::Write;\n",
        ),
        ("view/d.rs", "use terminal_colorsaurus::QueryOptions;\n"),
    ]));
    let lines: Vec<&str> = violations
        .iter()
        .map(|v| v.split(' ').next().unwrap())
        .collect();
    assert_eq!(
        lines,
        [
            "app/a.rs:1",
            "app/a.rs:2",
            "app/a.rs:3",
            "app/a.rs:5",
            "app/a.rs:7",
            "view/c.rs:1",
            "view/d.rs:1"
        ]
    );
    assert!(
        violations
            .iter()
            .all(|v| v.contains("reaches the outside world"))
    );
}

#[test]
fn layer_check_catches_disk_methods_outside_the_runtime() {
    let calls = "\
fn f(p: &Path) {
    let a = p.canonicalize();
    let b = p.exists();
    let o = std::fs::File::open(p);
    let c = p.exists_in(\"x\");
    let d = metadata(p);
}
";
    let tested = "\
#[cfg(test)]
mod tests {
    fn g(p: &Path) {
        p.exists();
    }
}
";
    let violations = layer_violations(&owned(&[
        ("app/a.rs", calls),
        ("app/local_paths.rs", calls),
        ("runtime/b.rs", calls),
        ("mod.rs", calls),
        ("app/c.rs", tested),
    ]));
    assert_eq!(violations.len(), 3, "{violations:#?}");
    let all = violations.join("\n");
    assert!(all.contains("app/a.rs:2 asks the disk with `.canonicalize(`"));
    assert!(all.contains("app/a.rs:3 asks the disk with `.exists(`"));
    assert!(all.contains("app/a.rs:4 reaches the outside world"));

    let write = "fn f() {\n    std::fs::write(p, \"\");\n}\n";
    let violations = layer_violations(&owned(&[("app/local_paths.rs", write)]));
    assert_eq!(violations.len(), 1, "{violations:#?}");
}

#[test]
fn layer_check_refuses_globs_and_aliases_of_the_roots() {
    let app = "\
use super::super::*;
use crate::tui as t;
use std as s;
use crate::{self as k};
use super::*;
use std::io::*;
use ::ureq::Agent;
use ::std::fs;
fn f() {
    view::hyperlink::target(\"x\");
}
";
    let violations = layer_violations(&owned(&[
        ("app/effects.rs", app),
        ("update/a.rs", "use super::super::*;\n"),
        ("mod.rs", "use crate::tui as t;\nuse super::*;\n"),
    ]));
    let lines: Vec<&str> = violations
        .iter()
        .map(|v| v.split(' ').next().unwrap())
        .collect();
    assert_eq!(
        lines,
        [
            "app/effects.rs:1",
            "app/effects.rs:2",
            "app/effects.rs:3",
            "app/effects.rs:4",
            "app/effects.rs:7",
            "app/effects.rs:8",
            "update/a.rs:1"
        ],
        "{violations:#?}"
    );
    assert!(violations[0].contains("brings in `crate::tui::*` whole"));
    assert!(violations[3].contains("brings in `crate` whole"));
    assert!(violations[4].contains("reaches the outside world"));
}
