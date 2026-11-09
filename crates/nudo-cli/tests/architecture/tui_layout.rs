//! The top of `tui/` holds only `mod.rs` and `app.rs`; every other module sits in the
//! folder of its role (ARCHITECTURE.md, "Code map").

use std::fs;
use std::path::Path;

use crate::{assert_no_violations, workspace_root};

const TUI: &str = "crates/nudo-cli/src/tui";

/// The files that may sit at the top of `tui/`.
const TOP_LEVEL: &[&str] = &["mod.rs", "app.rs"];

/// The `.rs` files among `names`, the entries at the top of `tui/`, that belong in a folder.
fn top_level_violations(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .filter(|name| Path::new(name).extension().is_some_and(|e| e == "rs"))
        .filter(|name| !TOP_LEVEL.contains(name))
        .map(|name| {
            format!(
                "tui/{name}: put it in the folder of its role: app/, components/, update/, \
                 view/, runtime/, shared/"
            )
        })
        .collect()
}

#[test]
fn the_top_of_the_tui_holds_only_its_entry_points() {
    let dir = workspace_root().join(TUI);
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()))
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    assert_no_violations("files at the top of tui/", &top_level_violations(&names));
}

#[test]
fn layout_check_catches_a_file_at_the_top() {
    assert_eq!(
        top_level_violations(&["app", "app.rs", "mod.rs", "view"]),
        Vec::<String>::new()
    );
    let violations = top_level_violations(&["app.rs", "mod.rs", "loose.rs", "stray.rs"]);
    assert_eq!(violations.len(), 2, "{violations:#?}");
    assert!(violations[0].starts_with("tui/loose.rs: put it in the folder of its role"));
    assert!(violations[1].starts_with("tui/stray.rs:"));
}
