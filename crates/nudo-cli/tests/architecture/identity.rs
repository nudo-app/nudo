//! Project identity is resolved client-side; the server only receives the result
//! (AGENTS.md): the server and the store neither call the resolver nor run commands such as
//! `git` to find a project.

use crate::scan::{allow, named};
use crate::{assert_no_violations, rust_files};

/// The code that runs on the server.
const SERVER_DIRS: &[&str] = &["crates/nudod/src", "crates/nudo-core/src/store"];

/// What resolves a project: the resolver, and a subprocess such as `git`.
const IDENTITY: &[&str] = &[
    "project::resolve",
    "resolve_with",
    "process::Command",
    "Command::new(",
];

/// Known uses of [`IDENTITY`] that resolve no project, as (file, text of the line). An entry
/// that matches nothing fails the test, so the list cannot go stale.
const IDENTITY_ALLOWLIST: &[(&str, &str)] = &[
    // The address `nudod` listens on, from `tailscale ip -4`.
    ("crates/nudod/src/cli.rs", "use std::process::Command;"),
    ("crates/nudod/src/cli.rs", "Command::new(\"tailscale\")"),
];

/// Where the server's files, grouped by `dir`, name a part of [`IDENTITY`] that `allowlist`
/// does not cover, allowlist entries that match nothing, and a `dir` with no file.
fn identity_violations(
    dirs: &[(&str, Vec<(String, String)>)],
    allowlist: &[(&str, &str)],
) -> Vec<String> {
    let mut violations = Vec::new();
    let mut matched = vec![false; allowlist.len()];
    for (dir, files) in dirs {
        if files.is_empty() {
            violations.push(format!("no .rs file under {dir}: update the test"));
        }
        for (path, number, code) in named(files, IDENTITY) {
            if !allow(allowlist, &mut matched, &path, &code) {
                violations.push(format!(
                    "{path}:{number} has `{code}`: the client resolves the project and sends \
                     the result; the server does not (AGENTS.md)"
                ));
            }
        }
    }
    let unmatched = allowlist.iter().zip(matched).filter(|&(_, m)| !m);
    violations.extend(unmatched.map(|(&(path, needle), _)| {
        format!(
            "IDENTITY_ALLOWLIST has (\"{path}\", \"{needle}\"), which no longer matches \
             anything: remove it"
        )
    }));
    violations
}

#[test]
fn the_server_does_not_resolve_project_identity() {
    let dirs: Vec<_> = SERVER_DIRS
        .iter()
        .map(|&dir| (dir, rust_files(dir)))
        .collect();
    assert_no_violations(
        "server code that resolves project identity",
        &identity_violations(&dirs, IDENTITY_ALLOWLIST),
    );
}

#[test]
fn identity_scan_catches_the_resolver_and_commands() {
    let src = "\
use std::process::Command;
fn f(dir: &Path) {
    let id = project::resolve(dir);
    let id = nudo_core::project::resolve_with(dir, git);
    let out = Command::new(\"git\").arg(\"remote\").output();
    let ip = Command::new(\"tailscale\").output();
    // project::resolve in a comment.
}
";
    let files = vec![("crates/nudod/src/a.rs".to_string(), src.to_string())];
    let violations = identity_violations(
        &[("crates/nudod/src", files), ("empty", Vec::new())],
        &[
            ("crates/nudod/src/a.rs", "Command::new(\"tailscale\")"),
            ("crates/nudod/src/a.rs", "Command::new(\"gone\")"),
        ],
    );
    assert_eq!(violations.len(), 6, "{violations:#?}");
    assert!(violations[0].starts_with("crates/nudod/src/a.rs:1 has `use std::process::Command;`"));
    assert!(violations[1].starts_with("crates/nudod/src/a.rs:3 "));
    assert!(violations[2].starts_with("crates/nudod/src/a.rs:4 "));
    assert!(violations[3].starts_with("crates/nudod/src/a.rs:5 "));
    assert_eq!(violations[4], "no .rs file under empty: update the test");
    assert!(violations[5].starts_with("IDENTITY_ALLOWLIST has"));
    assert!(violations[5].contains("Command::new(\"gone\")"));
}
