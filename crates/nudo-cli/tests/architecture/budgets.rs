//! The cap on the code lines of every production file, the ratchet for the files that grew
//! over it, and the tighter cap on the files of the TUI's view (ARCHITECTURE.md, "Rules and
//! budgets").

use crate::scan::code_lines;
use crate::{assert_no_violations, read, rust_files, source_files};

/// Code lines a production file may have, counted by [`budget_lines`]: the budget of a file
/// in ARCHITECTURE.md. Tests are left out: the files under a `tests/` folder and the
/// `#[cfg(test)]` modules.
const FILE_CAP: usize = 600;

/// The production files over [`FILE_CAP`], with their code-line budgets, counted by
/// [`budget_lines`].
///
/// The rule: nobody raises a budget, and nobody adds a file. New code goes to a module of
/// its own, and every PR that shrinks one of these files lowers its budget to the new count
/// (the test asks for it once the file is more than [`SLACK`] lines under). A file back
/// within the cap leaves the list. A file that is split or moved is replaced here by its
/// parts over the cap, with their counts.
const BUDGETS: &[(&str, usize)] = &[
    ("crates/nudo-cli/src/output.rs", 678),
    ("crates/nudo-cli/src/tui/app.rs", 606),
    ("crates/nudo-cli/src/tui/runtime/worker.rs", 673),
];

/// The TUI's view: one module per panel, none of them over [`VIEW_FILE_CAP`].
const VIEW_DIR: &str = "crates/nudo-cli/src/tui/view";

/// Code lines a file of the view may have, counted by [`code_lines`]. A panel that needs
/// more is two widgets, or a part that deserves a module of its own.
const VIEW_FILE_CAP: usize = 400;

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
             new files over the cap and their code-line counts"
        ));
    };
    if budget <= FILE_CAP || count <= FILE_CAP {
        Some(format!(
            "{path} has {count} code lines and a budget of {budget}, within the cap of \
             {FILE_CAP}: remove it from BUDGETS"
        ))
    } else if count > budget {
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
fn files_over_the_cap_stay_within_their_budgets() {
    let violations: Vec<String> = BUDGETS
        .iter()
        .filter_map(|&(path, budget)| {
            let count = read(path).map(|src| budget_lines(&src));
            budget_violation(path, count, budget)
        })
        .collect();
    assert_no_violations("files over or well under their budget", &violations);
}

/// The files among `files` that the general cap judges: the production ones (not under a
/// `tests/` folder), less those with an entry in `budgets`, which their budget judges.
fn capped_files<'a>(
    files: &'a [(String, String)],
    budgets: &[(&str, usize)],
) -> Vec<&'a (String, String)> {
    files
        .iter()
        .filter(|(path, _)| !path.split('/').any(|segment| segment == "tests"))
        .filter(|(path, _)| !budgets.iter().any(|&(listed, _)| listed == path))
        .collect()
}

/// The `files` of `dir` over `cap` lines as `measure` counts them, saying how to split one,
/// and an empty `dir`: a check that finds no file at all checks nothing.
fn cap_violations(
    dir: &str,
    files: &[&(String, String)],
    cap: usize,
    measure: fn(&str) -> usize,
    split: &str,
) -> Vec<String> {
    if files.is_empty() {
        return vec![format!("no .rs file under {dir}: update the test")];
    }
    files
        .iter()
        .filter_map(|(path, src)| {
            let count = measure(src);
            (count > cap)
                .then(|| format!("{path} has {count} code lines, over the cap of {cap}: {split}"))
        })
        .collect()
}

fn code_line_count(src: &str) -> usize {
    code_lines(src).len()
}

#[test]
fn production_files_stay_within_the_cap() {
    let files = source_files();
    let split = "move code to a module of its own; BUDGETS only ever shrinks";
    assert_no_violations(
        "production files over the cap",
        &cap_violations(
            "crates/*/src",
            &capped_files(&files, BUDGETS),
            FILE_CAP,
            budget_lines,
            split,
        ),
    );
}

#[test]
fn view_files_stay_within_the_cap() {
    let files = rust_files(VIEW_DIR);
    let files: Vec<_> = files.iter().collect();
    let split = "split it by what each part draws";
    assert_no_violations(
        "view files over the cap",
        &cap_violations(VIEW_DIR, &files, VIEW_FILE_CAP, code_line_count, split),
    );
}

#[test]
fn the_cap_catches_a_file_over_it_and_an_empty_dir() {
    let file = |lines: usize| "fn f() {}\n".repeat(lines);
    let files = [
        ("a.rs".to_string(), file(3)),
        ("b.rs".to_string(), file(4)),
        ("c.rs".to_string(), format!("{}// A comment.\n\n", file(3))),
        (
            "d.rs".to_string(),
            format!("{}#[expect(dead_code)]\n", file(3)),
        ),
    ];
    let files: Vec<_> = files.iter().collect();
    let violations = cap_violations("d", &files, 3, budget_lines, "split it");
    assert_eq!(violations.len(), 1, "{violations:#?}");
    assert_eq!(
        violations[0],
        "b.rs has 4 code lines, over the cap of 3: split it"
    );
    let raw = cap_violations("d", &files, 3, code_line_count, "split it");
    assert_eq!(raw.len(), 2, "{raw:#?}");
    assert!(
        cap_violations("d", &[], 3, budget_lines, "split it")[0].contains("no .rs file under d")
    );
}

#[test]
fn the_cap_leaves_out_tests_and_budgeted_files() {
    let files = [
        ("crates/x/src/a.rs".to_string(), String::new()),
        ("crates/x/src/big.rs".to_string(), String::new()),
        (
            "crates/x/src/tui/tests/fixture.rs".to_string(),
            String::new(),
        ),
        ("crates/x/src/tests/mod.rs".to_string(), String::new()),
        ("crates/x/src/tests_util.rs".to_string(), String::new()),
    ];
    let capped: Vec<&str> = capped_files(&files, &[("crates/x/src/big.rs", 700)])
        .iter()
        .map(|(path, _)| path.as_str())
        .collect();
    assert_eq!(capped, ["crates/x/src/a.rs", "crates/x/src/tests_util.rs"]);
}

#[test]
fn budgets_catch_growth_slack_missing_files_and_files_within_the_cap() {
    let (budget, cap) = (FILE_CAP + 100, FILE_CAP);
    assert_eq!(budget_violation("f.rs", Some(budget), budget), None);
    assert_eq!(budget_violation("f.rs", Some(budget - SLACK), budget), None);
    let over = budget_violation("f.rs", Some(budget + 1), budget).unwrap();
    assert!(
        over.contains(&format!("over its budget of {budget}")),
        "{over}"
    );
    let stale = budget_violation("f.rs", Some(budget - SLACK - 1), budget).unwrap();
    let lowered = budget - SLACK - 1;
    assert!(stale.contains(&format!("lower the budget in BUDGETS to {lowered}")));
    let gone = budget_violation("f.rs", None, budget).unwrap();
    assert!(gone.contains("f.rs is gone"), "{gone}");
    let within = budget_violation("f.rs", Some(cap - 10), cap).unwrap();
    assert!(within.contains("remove it from BUDGETS"), "{within}");
    let shrunk = budget_violation("f.rs", Some(cap), cap + 20).unwrap();
    assert!(shrunk.contains("remove it from BUDGETS"), "{shrunk}");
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
