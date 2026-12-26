//! How long the keys, paths and machine names of a project can be.

use nudo_core::model::{MAX_MACHINE_CHARS, MAX_PROJECT_PATH_CHARS, Project};
use nudo_core::project::ProjectIdentity;
use nudo_core::{Error, Result, Store};

mod common;
use common::{MACHINE, dir_identity, git_identity};

/// A path or key of `chars` characters.
fn path_of(chars: usize) -> String {
    format!("/{}", "a".repeat(chars - 1))
}

/// Every identity field set in turn to `chars` characters, with the machine to send it from.
fn identities(chars: usize) -> [(&'static str, ProjectIdentity, String); 3] {
    let base = || git_identity("forgejo/xleon/foo", "/src/foo");
    let key = ProjectIdentity {
        key: path_of(chars),
        ..base()
    };
    let alias = ProjectIdentity {
        aliases: vec![path_of(chars)],
        ..base()
    };
    let root = ProjectIdentity {
        root: path_of(chars).into(),
        ..base()
    };
    [
        ("key", key, MACHINE),
        ("alias", alias, MACHINE),
        ("root", root, MACHINE),
    ]
    .map(|(field, identity, machine)| (field, identity, machine.to_owned()))
}

#[track_caller]
fn assert_too_long<T: std::fmt::Debug>(result: Result<T>, max: usize, what: &str) {
    let Err(Error::Invalid(message)) = result else {
        panic!("{what}: {result:?}");
    };
    assert!(message.contains(&max.to_string()), "{what}: {message}");
    assert!(
        message.contains(&(max + 1).to_string()),
        "{what}: {message}"
    );
    assert!(!message.contains("aaaa"), "{what}: {message}");
}

type Operation = fn(&mut Store, &ProjectIdentity, &str, &Project) -> Result<()>;

const OPERATIONS: [(&str, Operation); 3] = [
    ("resolve", |store, identity, machine, _| {
        store.resolve_project(identity, machine).map(drop)
    }),
    ("init", |store, identity, machine, _| {
        store.init_project(identity, machine).map(drop)
    }),
    ("rekey", |store, identity, machine, project| {
        store
            .rekey_project(project.id, identity, machine, None)
            .map(drop)
    }),
];

/// A store with one repo, apart from the one the identities name.
fn store_with_repo() -> (Store, Project) {
    let mut store = Store::open_in_memory().unwrap();
    let repo = store
        .resolve_project(&git_identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    (store, repo)
}

fn state(store: &Store, machine: &str) -> String {
    let projects = store.list_projects(None).unwrap();
    let paths = store.project_paths(machine).unwrap();
    format!("{projects:?} {paths:?}")
}

#[test]
fn an_identity_at_the_limits_is_taken() {
    for (name, operation) in OPERATIONS {
        let cases = identities(MAX_PROJECT_PATH_CHARS).into_iter().chain([(
            "machine",
            git_identity("forgejo/xleon/foo", "/src/foo"),
            "m".repeat(MAX_MACHINE_CHARS),
        )]);
        for (field, identity, machine) in cases {
            let (mut store, repo) = store_with_repo();
            let result = operation(&mut store, &identity, &machine, &repo);
            assert!(result.is_ok(), "{name} {field}: {result:?}");
        }
    }
}

#[test]
fn an_identity_over_a_limit_is_refused_and_writes_nothing() {
    for (name, operation) in OPERATIONS {
        let long = identities(MAX_PROJECT_PATH_CHARS + 1)
            .into_iter()
            .map(|case| (case, MAX_PROJECT_PATH_CHARS))
            .chain([(
                (
                    "machine",
                    git_identity("forgejo/xleon/foo", "/src/foo"),
                    "m".repeat(MAX_MACHINE_CHARS + 1),
                ),
                MAX_MACHINE_CHARS,
            )]);
        for ((field, identity, machine), max) in long {
            let (mut store, repo) = store_with_repo();
            let before = state(&store, &machine);
            let result = operation(&mut store, &identity, &machine, &repo);
            assert_too_long(result, max, &format!("{name} {field}"));
            assert_eq!(state(&store, &machine), before, "{name} {field}");
        }
    }
}

#[test]
fn linking_and_moving_take_paths_and_machines_up_to_the_limits() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .init_project(&dir_identity("/src/notes"), MACHINE)
        .unwrap()
        .project;
    let path = path_of(MAX_PROJECT_PATH_CHARS);
    let long = path_of(MAX_PROJECT_PATH_CHARS + 1);
    let machine = "m".repeat(MAX_MACHINE_CHARS);
    let long_machine = "m".repeat(MAX_MACHINE_CHARS + 1);
    let before = state(&store, MACHINE);

    let linked = store.link_path(project.id, MACHINE, &long);
    assert_too_long(linked, MAX_PROJECT_PATH_CHARS, "link path");
    let linked = store.link_path(project.id, &long_machine, "/src/other");
    assert_too_long(linked, MAX_MACHINE_CHARS, "link machine");
    let moved = store.move_project(project.id, MACHINE, "/src/notes", &long);
    assert_too_long(moved, MAX_PROJECT_PATH_CHARS, "move path");
    let moved = store.move_project(project.id, &long_machine, "/src/notes", "/src/other");
    assert_too_long(moved, MAX_MACHINE_CHARS, "move machine");
    assert_eq!(state(&store, MACHINE), before);
    assert_eq!(store.project_paths(&long_machine).unwrap(), []);

    store.link_path(project.id, &machine, &path).unwrap();
    store
        .move_project(project.id, MACHINE, "/src/notes", &path)
        .unwrap();
}

#[test]
fn a_project_can_be_moved_off_a_path_stored_before_the_limit() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("nudo.db");
    let mut store = Store::open(&file).unwrap();
    let project = store
        .init_project(&dir_identity("/src/notes"), MACHINE)
        .unwrap()
        .project;
    let long = path_of(MAX_PROJECT_PATH_CHARS + 1);
    let conn = rusqlite::Connection::open(&file).unwrap();
    conn.execute("UPDATE project_paths SET path = ?1", [&long])
        .unwrap();

    store
        .move_project(project.id, MACHINE, &long, "/src/short")
        .unwrap();
    let paths = store.project_paths(MACHINE).unwrap();
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].path, "/src/short");
}

/// Keys and paths are only limited in length: any character is taken (ADR 0028).
#[test]
fn a_path_with_a_line_break_and_a_bidi_override_still_resolves() {
    let mut store = Store::open_in_memory().unwrap();
    let identity = ProjectIdentity {
        name: "odd".into(),
        ..git_identity("/src/a\n\u{202e}b", "/src/a\n\u{202e}b")
    };
    let created = store.resolve_project(&identity, MACHINE).unwrap();
    let found = store.resolve_existing_project(&identity, MACHINE).unwrap();
    assert_eq!(found.id, created.id);
}
