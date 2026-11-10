//! Architecture fitness tests: the rules of AGENTS.md and ARCHITECTURE.md that a test can
//! check, so that they hold without depending on whoever makes the next change. One module
//! per rule.
//!
//! Each check is a pure function that returns its violations. One test runs it on the real
//! workspace, and a self-test feeds it bad input, so a check that stops catching anything
//! fails too. The text scans assume rustfmt's layout, which CI enforces with
//! `cargo fmt --check`.

mod budgets;
mod complexity;
mod dependencies;
mod migrations;
mod scan;
mod test_setup;
mod tui_layout;
mod view;
mod wire;

use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The file at `path`, relative to the workspace root, or `None` if it does not exist.
fn read(path: &str) -> Option<String> {
    fs::read_to_string(workspace_root().join(path)).ok()
}

fn assert_no_violations(rule: &str, violations: &[String]) {
    assert!(
        violations.is_empty(),
        "{rule}:\n- {}",
        violations.join("\n- ")
    );
}
