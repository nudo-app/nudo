//! "Today" comes from the client, in its time zone, never from the server (AGENTS.md): the
//! server and the store name neither the local clock nor the parser of due dates, which
//! reads "today" and "tomorrow".

use crate::scan::named;
use crate::{assert_no_violations, rust_files};

/// The code that runs on the server.
const SERVER_DIRS: &[&str] = &["crates/nudod/src", "crates/nudo-core/src/store"];

/// What only a client may name: the local clock (`chrono::Local`) and the due-date parser.
const TODAY: &[&str] = &["Local", "due::"];

/// Where the server's `files` (path, source) name a part of [`TODAY`], and a `dir` of
/// [`SERVER_DIRS`] with no file: a check that finds no file at all checks nothing.
fn today_violations(dirs: &[(&str, Vec<(String, String)>)]) -> Vec<String> {
    let mut violations = Vec::new();
    for (dir, files) in dirs {
        if files.is_empty() {
            violations.push(format!("no .rs file under {dir}: update the test"));
        }
        violations.extend(named(files, TODAY).into_iter().map(|(path, number, code)| {
            format!(
                "{path}:{number} has `{code}`: the server knows no 'today': the client sends \
                 it (AGENTS.md)"
            )
        }));
    }
    violations
}

#[test]
fn nudod_knows_no_today() {
    let dirs: Vec<_> = SERVER_DIRS
        .iter()
        .map(|&dir| (dir, rust_files(dir)))
        .collect();
    assert_no_violations("server code that reads 'today'", &today_violations(&dirs));
}

#[test]
fn today_scan_catches_the_clock_and_the_parser() {
    let src = "\
use chrono::{Local, Utc};
fn f(query: Query) {
    let now = chrono::Local::now();
    let due = nudo_core::due::parse_due(s);
    let set = LocalSet::new();
    let today = query.today;
    // Local::now() in a comment.
}
#[cfg(test)]
mod tests {
    use chrono::Local;
}
";
    let files = vec![("crates/nudod/src/a.rs".to_string(), src.to_string())];
    let violations = today_violations(&[("crates/nudod/src", files), ("empty", Vec::new())]);
    assert_eq!(violations.len(), 4, "{violations:#?}");
    assert!(violations[0].starts_with("crates/nudod/src/a.rs:1 has `use chrono::{Local, Utc};`"));
    assert!(violations[1].starts_with("crates/nudod/src/a.rs:3 "));
    assert!(violations[2].starts_with("crates/nudod/src/a.rs:4 "));
    assert_eq!(violations[3], "no .rs file under empty: update the test");
}
