//! Code-line ratchet for the files that grew too large, and the caps on the files of the
//! TUI's view, of the slices of its state and of its update handlers (ARCHITECTURE.md,
//! "Rules and budgets").

use std::fs;

use crate::scan::code_lines;
use crate::{assert_no_violations, read, workspace_root};

/// Code-line budgets of the files that grew too large, counted by [`budget_lines`].
///
/// The rule: nobody raises a budget. New code goes to a module of its own, and every PR
/// that shrinks one of these files lowers its budget to the new count (the test asks for
/// it once the file is more than [`SLACK`] lines under). A file that is split or moved is
/// replaced here by its parts, with their counts.
const BUDGETS: &[(&str, usize)] = &[("crates/nudo-cli/src/tui/app.rs", 606)];

/// The TUI's view: one module per panel, none of them over [`VIEW_FILE_CAP`].
const VIEW_DIR: &str = "crates/nudo-cli/src/tui/view";

/// Code lines a file of the view may have, counted by [`code_lines`]. A panel that needs
/// more is two widgets, or a part that deserves a module of its own.
const VIEW_FILE_CAP: usize = 400;

/// The slices of the TUI's state that `App` is made of (T12, #414), none of them over
/// [`SLICE_FILE_CAP`].
const SLICE_DIR: &str = "crates/nudo-cli/src/tui/app";

/// Code lines a slice may have, counted by [`code_lines`]: the budget of a file in
/// ARCHITECTURE.md. A slice that needs more owns two things, each worth a slice.
const SLICE_FILE_CAP: usize = 600;

/// What each message does to the TUI's state (T13, #415): one module per focus, none of
/// them over [`UPDATE_FILE_CAP`].
const UPDATE_DIR: &str = "crates/nudo-cli/src/tui/update";

/// Code lines a module of the update handlers may have, counted by [`code_lines`]: the
/// budget of a file in ARCHITECTURE.md.
const UPDATE_FILE_CAP: usize = 600;

/// How far under its budget a file may go before the budget has to come down. Without it,
/// every PR that touches one of the files would have to edit this test.
const SLACK: usize = 50;

/// How many lines of `src` count against a budget: its [`code_lines`] without lint-level
/// attributes (`#[allow(..)]`, `#[expect(..)]`), on one line or spread over several as
/// rustfmt lays them out. They mark debt rather than add code: putting an
/// `#[expect(clippy::too_many_lines, ..)]` on an item must not push its file over the
/// budget, and deleting it once the item is fixed is not a shrink.
fn budget_lines(src: &str) -> usize {
    let mut in_attribute = false;
    code_lines(src)
        .into_iter()
        .filter(|(_, line)| {
            let line = line.trim();
            in_attribute |= line.starts_with("#[allow(") || line.starts_with("#[expect(");
            let counts = !in_attribute;
            in_attribute &= !line.ends_with(")]");
            counts
        })
        .count()
}

/// What is wrong with a file of `count` code lines (`None`: it does not exist) and this
/// budget, if anything.
fn budget_violation(path: &str, count: Option<usize>, budget: usize) -> Option<String> {
    let Some(count) = count else {
        return Some(format!(
            "{path} is gone: it was split or moved, so replace its entry in BUDGETS with the \
             new files and their code-line counts"
        ));
    };
    if count > budget {
        Some(format!(
            "{path} has {count} code lines, over its budget of {budget}: move the new code to \
             a module of its own instead of raising the budget"
        ))
    } else if count + SLACK < budget {
        Some(format!(
            "{path} has {count} code lines, {} under its budget of {budget}: lower the budget \
             in BUDGETS to {count}",
            budget - count
        ))
    } else {
        None
    }
}

#[test]
fn tui_files_stay_within_their_code_line_budgets() {
    let violations: Vec<String> = BUDGETS
        .iter()
        .filter_map(|&(path, budget)| {
            let count = read(path).map(|src| budget_lines(&src));
            budget_violation(path, count, budget)
        })
        .collect();
    assert_no_violations("files over or well under their budget", &violations);
}

/// The `.rs` files under `dir`, relative to the workspace root, in its subdirectories too,
/// with their sources.
fn rust_files(dir: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut pending = vec![workspace_root().join(dir)];
    while let Some(dir) = pending.pop() {
        let entries =
            fs::read_dir(&dir).unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()));
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            if path.extension().is_some_and(|ext| ext == "rs") {
                let src = fs::read_to_string(&path).unwrap();
                let relative = path.strip_prefix(workspace_root()).unwrap_or(&path);
                found.push((relative.display().to_string(), src));
            }
        }
    }
    found.sort();
    found
}

/// The files of `dir` over `cap` code lines, saying how to split one, and an empty `dir`:
/// a check that finds no file at all checks nothing.
fn cap_violations(dir: &str, files: &[(String, String)], cap: usize, split: &str) -> Vec<String> {
    if files.is_empty() {
        return vec![format!("no .rs file under {dir}: update the test")];
    }
    files
        .iter()
        .filter_map(|(path, src)| {
            let count = code_lines(src).len();
            (count > cap)
                .then(|| format!("{path} has {count} code lines, over the cap of {cap}: {split}"))
        })
        .collect()
}

#[test]
fn view_files_stay_within_the_cap() {
    let split = "split it by what each part draws";
    assert_no_violations(
        "view files over the cap",
        &cap_violations(VIEW_DIR, &rust_files(VIEW_DIR), VIEW_FILE_CAP, split),
    );
}

#[test]
fn state_slices_stay_within_the_cap() {
    let split = "split it by what each part owns";
    assert_no_violations(
        "state slices over the cap",
        &cap_violations(SLICE_DIR, &rust_files(SLICE_DIR), SLICE_FILE_CAP, split),
    );
}

#[test]
fn update_handlers_stay_within_the_cap() {
    let split = "split it by focus, or by group of actions";
    assert_no_violations(
        "update handlers over the cap",
        &cap_violations(UPDATE_DIR, &rust_files(UPDATE_DIR), UPDATE_FILE_CAP, split),
    );
}

#[test]
fn the_cap_catches_a_file_over_it_and_an_empty_view() {
    let file = |lines: usize| "fn f() {}\n".repeat(lines);
    let files = [
        ("a.rs".to_string(), file(3)),
        ("b.rs".to_string(), file(4)),
        ("c.rs".to_string(), format!("{}// A comment.\n\n", file(3))),
    ];
    let violations = cap_violations("d", &files, 3, "split it");
    assert_eq!(violations.len(), 1, "{violations:#?}");
    assert_eq!(
        violations[0],
        "b.rs has 4 code lines, over the cap of 3: split it"
    );
    assert!(cap_violations("d", &[], 3, "split it")[0].contains("no .rs file under d"));
}

#[test]
fn budgets_catch_growth_slack_and_missing_files() {
    assert_eq!(budget_violation("f.rs", Some(100), 100), None);
    assert_eq!(budget_violation("f.rs", Some(100 - SLACK), 100), None);
    let over = budget_violation("f.rs", Some(101), 100).unwrap();
    assert!(over.contains("over its budget of 100"), "{over}");
    let stale = budget_violation("f.rs", Some(99 - SLACK), 100).unwrap();
    assert!(stale.contains(&format!("lower the budget in BUDGETS to {}", 99 - SLACK)));
    let gone = budget_violation("f.rs", None, 100).unwrap();
    assert!(gone.contains("f.rs is gone"), "{gone}");
}

#[test]
fn budget_lines_leave_out_lint_attributes() {
    let src = "\
#[allow(clippy::struct_excessive_bools, reason = \"clap flags\")]
#[derive(Debug)]
struct A {
    flag: bool,
}

impl A {
    #[expect(
        clippy::too_many_lines,
        reason = \"one match over every key; see #1\"
    )]
    fn long(&self) -> bool {
        // A comment.
        self.flag
    }
}
";
    // `#[derive(Debug)]`, `struct A {`, `flag`, `}`, `impl A {`, `fn long`, `self.flag`,
    // `}`, `}`: the attribute on the next line after a lint attribute still counts.
    assert_eq!(budget_lines(src), 9);
    assert_eq!(budget_lines("#[expect(dead_code)]\nfn a() {}\n"), 1);
}
