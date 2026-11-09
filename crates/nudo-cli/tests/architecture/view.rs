//! TUI state does not import the view (ARCHITECTURE.md, "Rules and budgets": one direction,
//! `view → state`).

use crate::scan::{code_lines, identifiers, is_identifier_char, strip_visibility};
use crate::{assert_no_violations, read};

const TUI: &str = "crates/nudo-cli/src/tui";

/// TUI modules that hold state or logic. They must not depend on the view.
const STATE_MODULES: &[&str] = &[
    "app.rs",
    "job.rs",
    "worker.rs",
    "state.rs",
    "undo.rs",
    "live.rs",
    "follow.rs",
    "dates.rs",
    "keymap.rs",
    "select.rs",
    "at_date.rs",
    "task_index.rs",
    "delete_question.rs",
    "components/mod.rs",
    "components/confirm.rs",
    "components/help.rs",
    "components/picker.rs",
    "components/text_input.rs",
];

/// The view modules of the TUI: `ui`, and `row_layout`, which measures the list rows that
/// `ui` builds. T11 (#413) moves the view to `view/`: add it here then.
const VIEW_MODULES: &[&str] = &["ui", "row_layout"];

/// Known reaches from state into the view, as (module, text of the offending line or `use`
/// statement). T10 (#411) removes them. This list only shrinks: an entry that matches
/// nothing fails the test, so it is removed together with the code.
const VIEW_IMPORT_ALLOWLIST: &[(&str, &str)] = &[
    ("app.rs", "use super::ui;"),
    ("app.rs", "ui::logo_animating_at"),
    ("app.rs", "ui::spinner_frame"),
];

/// Where `src` reaches a view module, as (line number, code): a `use` statement that names
/// it, or a path through it such as `ui::draw` (but not `tui::draw` or `build_ui::draw`).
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
        } else if views.iter().any(|view| has_path_through(line, view)) {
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

#[test]
fn state_modules_do_not_import_the_view() {
    let sources: Vec<(&str, Option<String>)> = STATE_MODULES
        .iter()
        .map(|&module| (module, read(&format!("{TUI}/{module}"))))
        .collect();
    let modules: Vec<(&str, Option<&str>)> = sources
        .iter()
        .map(|(module, src)| (*module, src.as_deref()))
        .collect();
    assert_no_violations(
        "TUI state that depends on the view",
        &view_import_violations(&modules, VIEW_IMPORT_ALLOWLIST),
    );
}

#[test]
fn view_import_scan_catches_use_and_paths() {
    let src = "\
use super::ui;
use super::{
    app,
    ui,
};
use crate::tui::ui::spinner_frame;
use ratatui::widgets::Paragraph;
fn f() {
    ui::draw(f);
    tui::run();
    build_ui::x();
    // ui::x
}
";
    let found = view_imports(src, &["ui"]);
    let lines: Vec<usize> = found.iter().map(|&(n, _)| n).collect();
    assert_eq!(lines, [1, 2, 6, 9]);
    assert_eq!(found[1].1, "use super::{ app, ui, };");
    // A `use` cut short by the end of the file is still read.
    assert_eq!(view_imports("use super::{\n    ui,", &["ui"]).len(), 1);

    let violations = view_import_violations(
        &[("a.rs", Some(src)), ("gone.rs", None)],
        &[
            ("a.rs", "ui::draw"),
            ("a.rs", "use super::{"),
            ("a.rs", "ui::removed"),
        ],
    );
    assert_eq!(violations.len(), 4, "{violations:#?}");
    assert!(violations[0].starts_with("a.rs:1 reaches the view"));
    assert!(violations[1].starts_with("a.rs:6 reaches the view"));
    assert!(violations[2].contains("gone.rs is gone"));
    assert!(violations[3].contains("ui::removed"));
}
