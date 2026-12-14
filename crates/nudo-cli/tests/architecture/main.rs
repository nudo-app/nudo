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
mod identity;
mod migrations;
mod scan;
mod test_setup;
mod theme_colours;
mod today;
mod tui_layers;
mod tui_layout;
mod typed_client;
mod view;
mod wire;

use std::fs;
use std::path::{Path, PathBuf};

/// The source folders of the workspace's crates, relative to the workspace root.
const SOURCE_DIRS: &[&str] = &[
    "crates/nudo-cli/src",
    "crates/nudo-core/src",
    "crates/nudod/src",
];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The file at `path`, relative to the workspace root, or `None` if it does not exist.
fn read(path: &str) -> Option<String> {
    fs::read_to_string(workspace_root().join(path)).ok()
}

/// The `.rs` files under `dir`, relative to the workspace root, in its subdirectories too,
/// with their sources, sorted by path.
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
                // `/` on every platform: the checks and their allowlists spell paths with it.
                found.push((relative.display().to_string().replace('\\', "/"), src));
            }
        }
    }
    found.sort();
    found
}

/// The `.rs` files of every crate's [`SOURCE_DIRS`], with their sources.
fn source_files() -> Vec<(String, String)> {
    SOURCE_DIRS.iter().flat_map(|dir| rust_files(dir)).collect()
}

fn assert_no_violations(rule: &str, violations: &[String]) {
    assert!(
        violations.is_empty(),
        "{rule}:\n- {}",
        violations.join("\n- ")
    );
}
