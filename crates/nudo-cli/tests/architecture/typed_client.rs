//! No API JSON is built or read by hand (AGENTS.md): in `nudo`, only the typed client and
//! the `/events` stream speak HTTP, and `nudod` builds no JSON outside its wire types.

use crate::scan::named;
use crate::{assert_no_violations, rust_files};

const CLI_DIR: &str = "crates/nudo-cli/src";

/// The files of `nudo` that may name the HTTP client: one typed method per route, its
/// transport, the `/events` stream, and the requests that are not to nudod: GitHub's
/// latest release, for the notice of a newer version (ADR 0161) and `nudo upgrade`, and the
/// download of the installers that `nudo upgrade` runs (ADR 0167).
const HTTP_FILES: &[&str] = &[
    "crates/nudo-cli/src/client.rs",
    "crates/nudo-cli/src/client/transport.rs",
    "crates/nudo-cli/src/events.rs",
    "crates/nudo-cli/src/latest_release.rs",
    "crates/nudo-cli/src/upgrade/run.rs",
];

const SERVER_DIR: &str = "crates/nudod/src";

/// What builds or reads JSON without a type.
const UNTYPED_JSON: &[&str] = &["json!", "serde_json::Value"];

/// The files among `files` of `dir` outside `allowed` that name one of `needles`, saying
/// what to do instead, and an empty `dir`: a check that finds no file at all checks nothing.
fn naming_violations(
    dir: &str,
    files: &[(String, String)],
    needles: &[&str],
    allowed: &[&str],
    instead: &str,
) -> Vec<String> {
    if files.is_empty() {
        return vec![format!("no .rs file under {dir}: update the test")];
    }
    named(files, needles)
        .into_iter()
        .filter(|(path, _, _)| !allowed.contains(&path.as_str()))
        .map(|(path, number, code)| format!("{path}:{number} has `{code}`: {instead}"))
        .collect()
}

#[test]
fn only_the_client_speaks_http() {
    let instead = "call the route through a typed method of nudo-cli/src/client.rs (AGENTS.md)";
    assert_no_violations(
        "HTTP outside the typed client",
        &naming_violations(
            CLI_DIR,
            &rust_files(CLI_DIR),
            &["ureq"],
            HTTP_FILES,
            instead,
        ),
    );
}

#[test]
fn nudod_builds_no_json_by_hand() {
    let instead = "use a wire type of nudo_core::{api, model, backup, project} (AGENTS.md)";
    assert_no_violations(
        "JSON built by hand in nudod",
        &naming_violations(
            SERVER_DIR,
            &rust_files(SERVER_DIR),
            UNTYPED_JSON,
            &[],
            instead,
        ),
    );
}

#[test]
fn http_scan_catches_ureq_outside_the_client() {
    let other = "\
use ureq::Agent;
fn f() {
    let agent = ureq::agent();
    // ureq in a comment.
}
#[cfg(test)]
mod tests {
    use ureq::Agent;
}
";
    let files = [
        (
            "crates/nudo-cli/src/client.rs".to_string(),
            other.to_string(),
        ),
        (
            "crates/nudo-cli/src/output.rs".to_string(),
            other.to_string(),
        ),
        (
            "crates/nudo-cli/src/tui/tests/a.rs".to_string(),
            other.to_string(),
        ),
    ];
    let violations = naming_violations(CLI_DIR, &files, &["ureq"], HTTP_FILES, "use it");
    assert_eq!(violations.len(), 2, "{violations:#?}");
    assert_eq!(
        violations[0],
        "crates/nudo-cli/src/output.rs:1 has `use ureq::Agent;`: use it"
    );
    assert!(violations[1].starts_with("crates/nudo-cli/src/output.rs:3 "));
    assert!(naming_violations("d", &[], &["ureq"], &[], "x")[0].contains("no .rs file under d"));
}

#[test]
fn json_scan_catches_untyped_json() {
    let src = "\
fn f() -> String {
    let body = serde_json::json!({ \"id\": 1 });
    let value: serde_json::Value = serde_json::from_str(s)?;
    serde_json::to_string(&envelope).unwrap()
}
#[cfg(test)]
mod tests {
    use serde_json::json;
    fn t() { let _ = json!({}); }
}
";
    let files = [("crates/nudod/src/a.rs".to_string(), src.to_string())];
    let violations = naming_violations(SERVER_DIR, &files, UNTYPED_JSON, &[], "type it");
    assert_eq!(violations.len(), 2, "{violations:#?}");
    assert!(violations[0].starts_with("crates/nudod/src/a.rs:2 "));
    assert!(violations[1].starts_with("crates/nudod/src/a.rs:3 "));
}
