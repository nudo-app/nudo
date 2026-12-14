//! Every function of every crate, tests and build scripts included, has a cognitive
//! complexity of 15 or less (ARCHITECTURE.md, "Rules and budgets"). `SonarQube`'s rule
//! (rust:S3776) counts it; clippy's `cognitive_complexity` counts differently, so it cannot
//! hold this budget. The measure comes from Mozilla's `rust-code-analysis-cli`, the same
//! as `SonarQube`'s except in rare cases. It is a binary rather than a dev-dependency: the
//! crate is MPL-2.0 (not in `deny.toml`), builds ten C/C++ grammars on every `cargo test`
//! and brings old duplicates into `Cargo.lock` (#492).

use std::io::ErrorKind;
use std::process::Command;

use serde_json::Value;

use crate::{assert_no_violations, workspace_root};

const MAX_COGNITIVE: f64 = 15.0;

/// The binary that measures, overridable with this environment variable.
const BINARY_VAR: &str = "RUST_CODE_ANALYSIS_CLI";
const BINARY: &str = "rust-code-analysis-cli";

/// The functions over the budget in `json`, the stream of one JSON object per file that
/// `rust-code-analysis-cli -m -O json` prints. A closure has no entry of its own: it counts
/// towards the function that contains it. An output with no file is a violation too: a
/// check that measured nothing checked nothing.
fn over_budget(json: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let mut files = 0;
    for file in serde_json::Deserializer::from_str(json).into_iter::<Value>() {
        let file = file.unwrap_or_else(|e| panic!("reading the output of {BINARY}: {e}"));
        let name = file["name"].as_str().unwrap_or("?");
        functions_over_budget(name, &file, &mut violations);
        files += 1;
    }
    if files == 0 {
        violations.push(format!("{BINARY} measured no file"));
    }
    violations
}

/// The functions of `space` and of the spaces inside it (impls, traits, modules, nested
/// functions) that go over the budget.
fn functions_over_budget(file: &str, space: &Value, violations: &mut Vec<String>) {
    let name = space["name"].as_str().unwrap_or("?");
    if space["kind"] == "function" && name != "<anonymous>" {
        let cognitive = space["metrics"]["cognitive"]["sum"].as_f64().unwrap_or(0.0);
        if cognitive > MAX_COGNITIVE {
            let line = &space["start_line"];
            violations.push(format!(
                "{file}:{line} {name}: cognitive {cognitive} (max {MAX_COGNITIVE}); split it \
                 into smaller functions"
            ));
        }
    }
    for inner in space["spaces"].as_array().into_iter().flatten() {
        functions_over_budget(file, inner, violations);
    }
}

/// The metrics of every `.rs` file under `crates/`, as `rust-code-analysis-cli` prints them.
fn measure() -> String {
    let binary = std::env::var(BINARY_VAR).unwrap_or_else(|_| BINARY.to_string());
    let output = Command::new(&binary)
        .args(["-m", "-O", "json", "-p", "crates/"])
        .current_dir(workspace_root())
        .output()
        .unwrap_or_else(|e| {
            assert!(
                e.kind() != ErrorKind::NotFound,
                "{binary} not found: install it once with \
                 `cargo install rust-code-analysis-cli --locked` (docs/development.md, \"Build from \
                 source\"), or point {BINARY_VAR} at it"
            );
            panic!("running {binary}: {e}")
        });
    assert!(
        output.status.success(),
        "{binary} failed ({}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("rust-code-analysis-cli prints UTF-8")
}

#[test]
#[cfg_attr(
    windows,
    ignore = "needs rust-code-analysis-cli, which only the Linux job installs; the check does not depend on the platform"
)]
fn functions_stay_within_the_cognitive_complexity_budget() {
    assert_no_violations(
        "cognitive complexity above 15 (rust-code-analysis)",
        &over_budget(&measure()),
    );
}

/// A file as `rust-code-analysis-cli` prints it, with one function of complexity
/// `cognitive` inside an impl, and a closure in it.
fn fixture(file: &str, cognitive: u32) -> String {
    format!(
        r#"{{"name":"{file}","start_line":1,"end_line":40,"kind":"unit","spaces":[
  {{"name":"Store","start_line":3,"end_line":30,"kind":"impl","spaces":[
    {{"name":"update","start_line":7,"end_line":29,"kind":"function","spaces":[
      {{"name":"<anonymous>","start_line":9,"end_line":9,"kind":"function","spaces":[],
        "metrics":{{"cognitive":{{"sum":{cognitive}.0}}}}}}
    ],"metrics":{{"cognitive":{{"sum":{cognitive}.0}}}}}}
  ],"metrics":{{"cognitive":{{"sum":{cognitive}.0}}}}}}
],"metrics":{{"cognitive":{{"sum":{cognitive}.0}}}}}}
"#
    )
}

#[test]
fn complexity_check_reports_functions_over_15_and_an_empty_measure() {
    let json = fixture("a.rs", 16) + &fixture("b.rs", 15);
    assert_eq!(
        over_budget(&json),
        ["a.rs:7 update: cognitive 16 (max 15); split it into smaller functions"]
    );
    assert_eq!(over_budget(&fixture("b.rs", 15)), Vec::<String>::new());
    assert_eq!(over_budget(""), ["rust-code-analysis-cli measured no file"]);
}
