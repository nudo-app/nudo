//! Applied migrations are never edited (AGENTS.md).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use crate::{assert_no_violations, workspace_root};

const MIGRATIONS_DIR: &str = "crates/nudo-core/migrations";

/// Every applied migration and the [`fnv1a`] hash of its bytes. A new migration adds its
/// line (the test prints it); a line never changes and is never removed.
const MIGRATIONS: &[(&str, &str)] = &[
    ("V1__init.sql", "d32ee5ea420ee1cf"),
    ("V2__project_keys.sql", "189ded91f7669600"),
    ("V3__labels.sql", "2d8c8cadfb85f3bf"),
    ("V4__comments.sql", "9d5a097766759310"),
    ("V5__remote_links.sql", "8abd486cc0fb2ea7"),
    ("V6__comment_author.sql", "d1bc33957d328704"),
    ("V7__users_and_sessions.sql", "854cfe14304c7a16"),
    ("V8__pairings.sql", "6169cc9ad29817ed"),
    ("V9__due_time.sql", "6ec6ef008547f32b"),
    ("V10__task_dependencies.sql", "d5bb515f2bb9f93d"),
    ("V11__task_stage.sql", "b01ef9745208f569"),
    ("V12__stage_refinement.sql", "ce5d7d818f2e65e9"),
    ("V13__links_shared_by_tasks.sql", "0fa65118a25547b1"),
    ("V14__completed_from.sql", "2cd949bcb20f2a5c"),
    ("V15__link_names.sql", "38a20ec06c83832f"),
    ("V16__comment_questions.sql", "c11d4ba19dcb876c"),
    ("V17__rename_stages.sql", "f5923fba55b6db2e"),
    ("V18__project_stages.sql", "48b9bb20c4e13fce"),
    ("V19__task_notes_history.sql", "18d880ed40457327"),
    ("V20__stage_entered_at.sql", "c27e74c72308c944"),
    ("V21__rename_preparing_to_planning.sql", "24ad79d1329a669c"),
    ("V22__stage_tone.sql", "bb1bfa6fbf4cd70d"),
    ("V23__project_activity_indexes.sql", "17462e1a161ba791"),
];

/// FNV-1a, 64 bits, in hex, of `bytes` without `\r`, so that a checkout with CRLF line
/// endings hashes the same. Not cryptographic: it catches edits, not attacks.
fn fnv1a(bytes: &[u8]) -> String {
    let hash = bytes
        .iter()
        .filter(|&&b| b != b'\r')
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, &b| {
            (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{hash:016x}")
}

/// Differences between the listed migrations and the files found, as name → hash.
fn migration_violations(listed: &[(&str, &str)], found: &BTreeMap<String, String>) -> Vec<String> {
    let mut violations = Vec::new();
    for &(name, hash) in listed {
        match found.get(name) {
            None => violations.push(format!(
                "{name} is gone: applied migrations are never deleted; restore it"
            )),
            Some(actual) if actual != hash => violations.push(format!(
                "{name} changed (hash {actual}, listed {hash}): never edit an applied \
                 migration; revert it and add a new V<n>__<name>.sql. Only if it has never \
                 been applied anywhere, update its hash in MIGRATIONS"
            )),
            Some(_) => {}
        }
    }
    let listed: BTreeSet<&str> = listed.iter().map(|&(name, _)| name).collect();
    for (name, hash) in found {
        if !listed.contains(name.as_str()) {
            violations.push(format!(
                "{name} is not in MIGRATIONS: add (\"{name}\", \"{hash}\"),"
            ));
        }
    }
    violations
}

#[test]
fn applied_migrations_are_unchanged() {
    let dir = workspace_root().join(MIGRATIONS_DIR);
    let found: BTreeMap<String, String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()))
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, fnv1a(&fs::read(&path).unwrap()))
        })
        .collect();
    assert_no_violations(
        "migrations that differ from MIGRATIONS",
        &migration_violations(MIGRATIONS, &found),
    );
}

#[test]
fn migration_check_catches_new_gone_and_changed_files() {
    // Reference values of FNV-1a 64.
    assert_eq!(fnv1a(b""), "cbf29ce484222325");
    assert_eq!(fnv1a(b"a"), "af63dc4c8601ec8c");
    assert_eq!(fnv1a(b"a\r\nb"), fnv1a(b"a\nb"));

    let found = |files: &[(&str, &str)]| -> BTreeMap<String, String> {
        files
            .iter()
            .map(|&(name, hash)| (name.to_string(), hash.to_string()))
            .collect()
    };
    let listed = [("V1__a.sql", "1"), ("V2__b.sql", "2")];
    assert_eq!(
        migration_violations(&listed, &found(&listed)),
        Vec::<String>::new()
    );

    let violations =
        migration_violations(&listed, &found(&[("V2__b.sql", "9"), ("V3__c.sql", "3")]));
    assert_eq!(violations.len(), 3, "{violations:#?}");
    assert!(violations[0].starts_with("V1__a.sql is gone"));
    assert!(violations[1].starts_with("V2__b.sql changed (hash 9, listed 2)"));
    assert!(violations[2].ends_with("add (\"V3__c.sql\", \"3\"),"));
}
