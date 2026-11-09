//! Code-line ratchet for the files that grew too large (ARCHITECTURE.md, "Rules and
//! budgets").

use crate::scan::code_lines;
use crate::{assert_no_violations, read};

/// Code-line budgets of the files that grew too large, counted by [`budget_lines`].
///
/// The rule: nobody raises a budget. New code goes to a module of its own, and every PR
/// that shrinks one of these files lowers its budget to the new count (the test asks for
/// it once the file is more than [`SLACK`] lines under). A file that is split or moved is
/// replaced here by its parts, with their counts.
const BUDGETS: &[(&str, usize)] = &[
    ("crates/nudo-cli/src/tui/app.rs", 2354),
    ("crates/nudo-cli/src/tui/ui.rs", 1533),
];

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
