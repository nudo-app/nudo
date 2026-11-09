//! TUI tests set up the app the way real use does: data through the worker's load result,
//! the settings and the terminal through the setters `tui::run` and the event loop call, a
//! few other states through the stand-ins of `tui/app/testing.rs`, the rest through keys
//! (`tui/tests/fixture.rs`). None writes a field of `App` (ARCHITECTURE.md, "Rules and
//! budgets": tests never go through private fields). Since T12 (#414) its fields are
//! private slices, so the compiler refuses most such writes; this scan still catches one
//! through a value named `app` of any other type.

use std::fs;

use crate::scan::{code_lines, is_identifier_char};
use crate::{assert_no_violations, workspace_root};

const TUI_TESTS: &str = "crates/nudo-cli/src/tui/tests";

/// Methods that change the value they are called on.
const MUTATORS: &[&str] = &[
    "append",
    "borrow_mut",
    "clear",
    "drain",
    "entry",
    "extend",
    "get_mut",
    "insert",
    "iter_mut",
    "pop",
    "push",
    "remove",
    "replace",
    "retain",
    "set",
    "sort",
    "swap",
    "take",
    "truncate",
];

/// Where `src` writes a field through a value named `app`, as (line number, code): an
/// assignment (`f.app.view = …`, `app.older.total += …`, `app.projects[0].name = …`), a
/// call that changes a field (`app.paths.insert(…)`, `app.help_offset.set(…)`), or
/// `&mut app.projects`. A chain that rustfmt splits over lines counts as one line.
fn field_writes(src: &str) -> Vec<(usize, String)> {
    let mut statements: Vec<(usize, String)> = Vec::new();
    for (number, line) in code_lines(src) {
        let line = line.trim();
        match statements.last_mut() {
            Some((_, joined)) if line.starts_with('.') => joined.push_str(line),
            _ => statements.push((number, line.to_string())),
        }
    }
    statements.retain(|(_, code)| writes_a_field(code));
    statements
}

fn writes_a_field(code: &str) -> bool {
    code.match_indices("app.").any(|(at, _)| {
        let before = &code[..at];
        if before.chars().next_back().is_some_and(is_identifier_char) {
            return false;
        }
        let receiver = before.trim_end_matches(|c: char| is_identifier_char(c) || c == '.');
        receiver.ends_with("&mut ") || changes(&code[at + "app.".len()..])
    })
}

/// Whether the path that starts `rest` (a field, maybe further fields and indexes) is
/// assigned to or has a changing method called on it.
fn changes(mut rest: &str) -> bool {
    let mut segments = 0;
    let mut last;
    loop {
        let len = rest
            .find(|c: char| !is_identifier_char(c))
            .unwrap_or(rest.len());
        if len == 0 {
            return false;
        }
        (last, rest) = rest.split_at(len);
        segments += 1;
        while let Some(index) = rest.strip_prefix('[') {
            let Some(close) = index.find(']') else {
                return false;
            };
            rest = &index[close + 1..];
        }
        match rest.strip_prefix('.') {
            Some(next) => rest = next,
            None => break,
        }
    }
    let rest = rest.trim_start();
    if rest.starts_with('(') {
        // A method of the field, not of the app.
        return segments > 1 && MUTATORS.contains(&last);
    }
    let rest = rest.trim_start_matches(['+', '-', '*', '/', '%', '|', '&', '^']);
    rest.starts_with('=') && !rest.starts_with("==")
}

/// The writes of each file, as violations.
fn field_write_violations(files: &[(String, String)]) -> Vec<String> {
    files
        .iter()
        .flat_map(|(name, src)| {
            field_writes(src).into_iter().map(move |(number, code)| {
                format!(
                    "{name}:{number} writes a field of App: `{code}`; set it up through the \
                     Fixture, a key, an App setter, or a stand-in in tui/app/testing.rs"
                )
            })
        })
        .collect()
}

#[test]
fn tui_tests_do_not_write_app_fields() {
    let dir = workspace_root().join(TUI_TESTS);
    // The Rust files only: `snapshots/` holds the screens that `screens.rs` pins.
    let mut files: Vec<(String, String)> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read_to_string(&path).unwrap())
        })
        .collect();
    files.sort();
    assert!(files.iter().any(|(name, _)| name == "fixture.rs"));
    assert_no_violations(
        "TUI tests that write App fields",
        &field_write_violations(&files),
    );
}

#[test]
fn field_write_scan_catches_assignments_changing_calls_and_mut_borrows() {
    let src = "\
fn writes(f: &mut Fixture, app: &mut App) {
    f.app.view = View::Today;
    app.older.total += 3;
    f.app.projects[0].project.name = name;
    f.app.paths.insert(id, path);
    f.app
        .projects
        .iter_mut()
        .for_each(drop);
    let projects = std::mem::take(&mut f.app.projects);
    app.help_offset.set(3);
}
fn reads(f: &mut Fixture, app: &App) {
    assert!(f.app.view == View::Today);
    assert!(app.older.total != 3 && app.selected >= 1 && app.selected <= 9);
    let x = app.selected - 1;
    app.set_view(View::Today);
    f.app.set_paths(paths);
    app.rows()[app.selected].clone();
    let frame_map = app.frame_map.borrow();
    let last = app.undo.last();
    snapshot_app.view = View::Today;
    // f.app.view = View::Today;
}
";
    let lines: Vec<usize> = field_writes(src).iter().map(|&(n, _)| n).collect();
    assert_eq!(lines, [2, 3, 4, 5, 6, 10, 11]);
    assert_eq!(
        field_writes(src)[4].1,
        "f.app.projects.iter_mut().for_each(drop);"
    );

    let violations = field_write_violations(&[("a.rs".into(), src.into())]);
    assert_eq!(violations.len(), 7, "{violations:#?}");
    assert!(violations[0].starts_with("a.rs:2 writes a field of App"));
}
