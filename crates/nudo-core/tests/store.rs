//! Store behavior on an in-memory database.

use chrono::{Days, NaiveDate, NaiveTime, TimeDelta, Utc};
use nudo_core::api::{AddLink, Anchor, CreateProject, Event, SetStages};
use nudo_core::model::{
    DueFilter, MAX_NOTES_CHARS, MAX_PROJECT_NAME_CHARS, MAX_TITLE_CHARS, MIN_ID_FRAGMENT_LEN,
    NewComment, NewTask, Project, ProjectId, ProjectKind, Role, StageDef, StageId, StatusFilter,
    Task, TaskFilter, TaskId, TaskPatch, short_id,
};
use nudo_core::project::ProjectIdentity;
use nudo_core::store::hash_token;
use nudo_core::{Error, Rejection, Store, TextField};
use uuid::Uuid;

mod common;
use common::{MACHINE, dir_identity, git_identity};

fn store_with_project() -> (Store, Project) {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    (store, project)
}

/// As [`store_with_project`], with the stages of a factory in the project.
fn store_with_factory() -> (Store, Project) {
    let (mut store, project) = store_with_project();
    let set = SetStages {
        stages: [StageDef::MANDATORY.to_vec(), StageDef::TEMPLATE.to_vec()].concat(),
        moves: std::collections::BTreeMap::new(),
    };
    let project = store.set_stages(project.id, &set).unwrap().project;
    (store, project)
}

fn add(store: &mut Store, project: &Project, title: &str, due: Option<NaiveDate>) -> TaskId {
    store
        .add_task(&NewTask {
            project_id: project.id,
            title: title.into(),
            due_date: due,
            ..Default::default()
        })
        .unwrap()
        .id
}

fn titles(tasks: &[nudo_core::model::Task]) -> Vec<&str> {
    tasks.iter().map(|t| t.title.as_str()).collect()
}

fn hit_titles(hits: &[nudo_core::model::SearchHit]) -> Vec<&str> {
    hits.iter().map(|h| h.task.title.as_str()).collect()
}

#[test]
fn resolve_project_is_idempotent() {
    let (mut store, project) = store_with_project();
    let again = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    assert_eq!(project.id, again.id);
    assert_eq!(store.list_projects(None).unwrap().len(), 1);
}

#[test]
fn same_key_at_another_path_or_machine_is_the_same_project() {
    let (mut store, project) = store_with_project();
    let moved = store
        .resolve_project(
            &git_identity("forgejo/xleon/foo", "/elsewhere/foo"),
            MACHINE,
        )
        .unwrap();
    let other_machine = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/home/x/foo"), "server")
        .unwrap();
    assert_eq!(moved.id, project.id);
    assert_eq!(other_machine.id, project.id);
}

fn with_aliases(mut identity: ProjectIdentity, aliases: &[&str]) -> ProjectIdentity {
    identity.aliases = aliases.iter().map(ToString::to_string).collect();
    identity
}

#[test]
fn clones_with_different_remotes_share_a_project_through_any_url_in_common() {
    let mut store = Store::open_in_memory().unwrap();
    let both = with_aliases(git_identity("forgejo/x/foo", "/a/foo"), &["host/srv/foo"]);
    let first = store.resolve_project(&both, MACHINE).unwrap();
    assert_eq!(first.key, "forgejo/x/foo");

    let by_alias = git_identity("host/srv/foo", "/b/foo");
    let by_key = git_identity("forgejo/x/foo", "/c/foo");
    assert_eq!(
        store.resolve_project(&by_alias, "other").unwrap().id,
        first.id
    );
    assert_eq!(
        store.resolve_project(&by_key, "third").unwrap().id,
        first.id
    );
    assert_eq!(store.project(first.id).unwrap().key, "forgejo/x/foo");
}

#[test]
fn a_repo_keyed_by_its_path_takes_its_remotes_as_keys_and_keeps_its_project() {
    let mut store = Store::open_in_memory().unwrap();
    let before = git_identity("/a/foo", "/a/foo");
    let project = store.resolve_project(&before, MACHINE).unwrap();

    let after = with_aliases(git_identity("forgejo/x/foo", "/a/foo"), &["host/srv/foo"]);
    let same = store.resolve_project(&after, MACHINE).unwrap();
    assert_eq!(same.id, project.id);
    assert_eq!(same.key, "forgejo/x/foo");
    let clone = git_identity("host/srv/foo", "/b/foo");
    assert_eq!(
        store.resolve_project(&clone, "other").unwrap().id,
        project.id
    );
}

#[test]
fn a_remote_of_another_project_neither_moves_a_repo_nor_merges_them() {
    let mut store = Store::open_in_memory().unwrap();
    let theirs = git_identity("forgejo/them/foo", "/a/theirs");
    let theirs = store.resolve_project(&theirs, MACHINE).unwrap();
    let mine = git_identity("forgejo/me/foo", "/a/mine");
    let mine = store.resolve_project(&mine, MACHINE).unwrap();

    let both = with_aliases(
        git_identity("forgejo/them/foo", "/a/mine"),
        &["forgejo/me/foo"],
    );
    assert_eq!(store.resolve_project(&both, MACHINE).unwrap().id, mine.id);

    let alone = git_identity("forgejo/them/foo", "/b/theirs");
    assert_eq!(
        store.resolve_project(&alone, "other").unwrap().id,
        theirs.id
    );
}

#[test]
fn deleting_a_project_frees_its_aliases() {
    let mut store = Store::open_in_memory().unwrap();
    let both = with_aliases(git_identity("forgejo/x/foo", "/a/foo"), &["host/srv/foo"]);
    let first = store.resolve_project(&both, MACHINE).unwrap();
    store.delete_project(first.id).unwrap();

    let clone = git_identity("host/srv/foo", "/b/foo");
    assert_ne!(store.resolve_project(&clone, "other").unwrap().id, first.id);
}

#[test]
fn moved_repo_without_remote_keeps_its_project_once_linked() {
    let mut store = Store::open_in_memory().unwrap();
    let old = store
        .resolve_project(
            &git_identity("/old/place/notes", "/old/place/notes"),
            MACHINE,
        )
        .unwrap();

    store
        .link_path(old.id, MACHINE, "/new/place/notes")
        .unwrap();
    let new = store
        .resolve_project(
            &git_identity("/new/place/notes", "/new/place/notes"),
            MACHINE,
        )
        .unwrap();

    assert_eq!(new.id, old.id);
    assert_eq!(new.key, "/new/place/notes");
}

#[test]
fn an_unknown_project_kind_is_refused() {
    let mut store = Store::open_in_memory().unwrap();
    let mut identity = dir_identity("/src/cloud");
    identity.kind = ProjectKind::Unknown;
    assert!(matches!(
        store.resolve_project(&identity, MACHINE),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        store.init_project(&identity, MACHINE),
        Err(Error::Invalid(_))
    ));
}

#[test]
fn linking_a_path_to_another_project_is_refused() {
    let mut store = Store::open_in_memory().unwrap();
    let a = store
        .init_project(&dir_identity("/src/a"), MACHINE)
        .unwrap()
        .project;
    let b = store
        .init_project(&dir_identity("/src/b"), MACHINE)
        .unwrap()
        .project;

    let result = store.link_path(b.id, MACHINE, "/src/a");
    assert!(matches!(result, Err(Error::PathTaken { .. })), "{result:?}");
    let resolved = store
        .resolve_project(&dir_identity("/src/a/sub"), MACHINE)
        .unwrap();
    assert_eq!(resolved.id, a.id);
}

#[test]
fn link_path_to_unknown_project_is_not_found() {
    let mut store = Store::open_in_memory().unwrap();
    assert!(matches!(
        store.link_path(ProjectId::now_v7(), MACHINE, "/src/ghost"),
        Err(Error::NotFound { .. })
    ));
    assert!(matches!(
        store.resolve_project(&dir_identity("/src/ghost"), MACHINE),
        Err(Error::NoProject(_))
    ));
}

#[test]
fn directory_that_gains_a_remote_keeps_its_project() {
    let mut store = Store::open_in_memory().unwrap();
    let before = store
        .init_project(&dir_identity("/src/bar"), MACHINE)
        .unwrap()
        .project;
    let after = store
        .resolve_project(&git_identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    assert_eq!(after.id, before.id);
    assert_eq!(after.key, "forgejo/xleon/bar");
    assert_eq!(after.kind, ProjectKind::Git);
}

#[test]
fn known_repo_in_a_dir_project_keeps_the_dir_mapping() {
    let mut store = Store::open_in_memory().unwrap();
    let dir_project = store
        .init_project(&dir_identity("/src/bar"), MACHINE)
        .unwrap()
        .project;
    let repo = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();

    let cloned = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/bar"), MACHINE)
        .unwrap();
    assert_eq!(cloned.id, repo.id);

    for path in ["/src/bar", "/src/bar/sub"] {
        let resolved = store.resolve_project(&dir_identity(path), MACHINE).unwrap();
        assert_eq!(resolved.id, dir_project.id, "{path}");
    }
}

#[test]
fn moving_a_directory_project_replaces_its_path_and_what_derives_from_it() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;

    let moved = store
        .move_project(project.id, MACHINE, "/docs/notes", "/areas/journal")
        .unwrap();
    assert_eq!(moved.id, project.id);
    assert_eq!(moved.key, "/areas/journal");
    assert_eq!(moved.name, "journal");
    assert_eq!(moved.kind, ProjectKind::Dir);

    let resolved = store
        .resolve_project(&dir_identity("/areas/journal/2026"), MACHINE)
        .unwrap();
    assert_eq!(resolved.id, project.id);
    assert!(matches!(
        store.resolve_project(&dir_identity("/docs/notes"), MACHINE),
        Err(Error::NoProject(_))
    ));
    let paths = store.project_paths(MACHINE).unwrap();
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].path, "/areas/journal");
    assert_eq!(store.project_paths("server").unwrap(), []);
}

#[test]
fn moving_a_project_keeps_a_name_or_key_not_derived_from_the_path() {
    let mut store = Store::open_in_memory().unwrap();
    let repo = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();

    let moved = store
        .move_project(repo.id, MACHINE, "/src/foo", "/work/bar")
        .unwrap();
    assert_eq!(moved.key, "forgejo/xleon/foo");
    assert_eq!(moved.name, "bar");

    // The name no longer matches this alias, so it isn't taken from it.
    store.link_path(repo.id, MACHINE, "/old/alias").unwrap();
    let moved = store
        .move_project(repo.id, MACHINE, "/old/alias", "/work/baz")
        .unwrap();
    assert_eq!(moved.name, "bar");
}

#[test]
fn moving_a_project_fails_without_changing_anything() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    let other = store
        .init_project(&dir_identity("/docs/other"), MACHINE)
        .unwrap()
        .project;

    let result = store.move_project(project.id, MACHINE, "/docs/notes", "/docs/other");
    assert!(
        matches!(&result, Err(Error::PathTaken { name, .. }) if name == "other"),
        "{result:?}"
    );
    let result = store.move_project(project.id, MACHINE, "/docs/ghost", "/x");
    assert!(matches!(result, Err(Error::NotFound { .. })), "{result:?}");
    let result = store.move_project(project.id, "server", "/docs/notes", "/x");
    assert!(matches!(result, Err(Error::NotFound { .. })), "{result:?}");
    let result = store.move_project(other.id, MACHINE, "/docs/notes", "/x");
    assert!(matches!(result, Err(Error::NotFound { .. })), "{result:?}");
    let result = store.move_project(project.id, MACHINE, "/docs/notes", "/docs/notes");
    assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");

    let resolved = store
        .resolve_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    assert_eq!(resolved, project);
}

#[test]
fn init_fails_if_the_key_belongs_to_a_project_from_another_machine() {
    let mut store = Store::open_in_memory().unwrap();
    store
        .init_project(&dir_identity("/areas/notes"), "server")
        .unwrap();

    let result = store.init_project(&dir_identity("/areas/notes"), MACHINE);
    assert!(
        matches!(&result, Err(Error::ProjectExists { name, .. }) if name == "notes"),
        "{result:?}"
    );
    assert_eq!(store.list_projects(None).unwrap().len(), 1);
}

#[test]
fn link_path_adds_a_path_but_not_one_of_another_project() {
    let mut store = Store::open_in_memory().unwrap();
    let notes = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    let other = store
        .init_project(&dir_identity("/docs/other"), MACHINE)
        .unwrap()
        .project;

    let result = store.link_path(other.id, MACHINE, "/docs/notes");
    assert!(
        matches!(&result, Err(Error::PathTaken { name, .. }) if name == "notes"),
        "{result:?}"
    );
    store.link_path(notes.id, MACHINE, "/docs/notes").unwrap();
    store.link_path(notes.id, "server", "/srv/notes").unwrap();
    let resolved = store
        .resolve_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    assert_eq!(resolved, notes);
}

#[test]
fn moving_a_project_fails_if_the_new_key_is_taken() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    // Known by that key, but with a path on another machine only.
    store
        .init_project(&dir_identity("/areas/notes"), "server")
        .unwrap();

    let result = store.move_project(project.id, MACHINE, "/docs/notes", "/areas/notes");
    assert!(matches!(result, Err(Error::PathTaken { .. })), "{result:?}");
    let resolved = store
        .resolve_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    assert_eq!(resolved, project);
}

#[test]
fn moving_onto_a_path_of_another_project_is_refused_whatever_the_keys() {
    let mut store = Store::open_in_memory().unwrap();
    // Unlike directory projects, these keys are not paths, so only the path check refuses.
    let foo = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    store
        .resolve_project(&git_identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    let paths = store.project_paths(MACHINE).unwrap();

    let result = store.move_project(foo.id, MACHINE, "/src/foo", "/src/bar");
    assert!(
        matches!(&result, Err(Error::PathTaken { name, .. }) if name == "bar"),
        "{result:?}"
    );
    assert_eq!(store.project_paths(MACHINE).unwrap(), paths);
}

#[test]
fn a_project_can_move_onto_a_path_it_already_has() {
    let mut store = Store::open_in_memory().unwrap();
    let foo = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    store.link_path(foo.id, MACHINE, "/old/alias").unwrap();

    store
        .move_project(foo.id, MACHINE, "/src/foo", "/old/alias")
        .unwrap();
    let paths = store.project_paths(MACHINE).unwrap();
    assert_eq!(
        paths
            .iter()
            .map(|p| (p.project_id, p.path.as_str()))
            .collect::<Vec<_>>(),
        [(foo.id, "/old/alias")]
    );
}

#[test]
fn a_repo_may_move_inside_a_directory_project() {
    let mut store = Store::open_in_memory().unwrap();
    store.init_project(&dir_identity("/docs"), MACHINE).unwrap();
    let repo = store
        .resolve_project(&git_identity("/src/foo", "/src/foo"), MACHINE)
        .unwrap();

    let moved = store
        .move_project(repo.id, MACHINE, "/src/foo", "/docs/foo")
        .unwrap();
    assert_eq!(moved.key, "/docs/foo");
    let resolved = store
        .resolve_project(&git_identity("/docs/foo", "/docs/foo"), MACHINE)
        .unwrap();
    assert_eq!(resolved.id, repo.id);
}

#[test]
fn resolving_an_existing_project_never_creates_one() {
    let mut store = Store::open_in_memory().unwrap();
    let identity = git_identity("/src/foo", "/src/foo");

    let result = store.resolve_existing_project(&identity, MACHINE);
    assert!(matches!(result, Err(Error::NoProject(_))), "{result:?}");
    let with_key = |store: &Store| {
        store
            .list_projects(None)
            .unwrap()
            .into_iter()
            .map(|summary| summary.project)
            .find(|project| project.key == "/src/foo")
    };
    assert!(with_key(&store).is_none());

    let created = store.resolve_project(&identity, MACHINE).unwrap();
    let found = store.resolve_existing_project(&identity, MACHINE).unwrap();
    assert_eq!(found.id, created.id);
    assert_eq!(with_key(&store), Some(created));
}

#[test]
fn known_repo_at_another_repos_path_repoints_it() {
    let mut store = Store::open_in_memory().unwrap();
    store
        .resolve_project(&git_identity("/x/notes", "/x/notes"), MACHINE)
        .unwrap();
    let repo = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/x/notes"), MACHINE)
        .unwrap();
    let resolved = store
        .resolve_project(&dir_identity("/x/notes/sub"), MACHINE)
        .unwrap();
    assert_eq!(resolved.id, repo.id);
}

#[test]
fn plain_directories_need_init() {
    let mut store = Store::open_in_memory().unwrap();
    let err = store
        .resolve_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap_err();
    assert!(matches!(err, Error::NoProject(_)));

    let outcome = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    assert_eq!(outcome.nested_paths, Vec::<String>::new());
    let again = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    assert_eq!(again.project.id, outcome.project.id);
    assert_eq!(
        store
            .resolve_project(&dir_identity("/docs/notes"), MACHINE)
            .unwrap()
            .id,
        outcome.project.id
    );
}

#[test]
fn init_on_a_git_repo_is_resolve() {
    let mut store = Store::open_in_memory().unwrap();
    let identity = git_identity("forgejo/xleon/foo", "/src/foo");
    let outcome = store.init_project(&identity, MACHINE).unwrap();
    assert_eq!(outcome.project.kind, ProjectKind::Git);
    assert_eq!(outcome.nested_paths, Vec::<String>::new());
    assert_eq!(
        store.init_project(&identity, MACHINE).unwrap().project.id,
        outcome.project.id
    );
    assert_eq!(
        store.resolve_project(&identity, MACHINE).unwrap().id,
        outcome.project.id
    );
    assert_eq!(store.list_projects(None).unwrap().len(), 1);
}

#[test]
fn subdirectories_belong_to_the_nearest_project_above() {
    let mut store = Store::open_in_memory().unwrap();
    let notes = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;

    let deep = store
        .resolve_project(&dir_identity("/docs/notes/2026/oct"), MACHINE)
        .unwrap();
    assert_eq!(deep.id, notes.id);
    // Siblings with a common prefix are not inside it.
    let sibling = store
        .resolve_project(&dir_identity("/docs/notes-old"), MACHINE)
        .unwrap_err();
    assert_eq!(sibling.code(), "no_project");
    // Paths are per machine.
    let other_machine = store
        .resolve_project(&dir_identity("/docs/notes/2026"), "server")
        .unwrap_err();
    assert_eq!(other_machine.code(), "no_project");
}

#[test]
fn init_inside_a_project_makes_a_separate_one() {
    let mut store = Store::open_in_memory().unwrap();
    let notes = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    let kept = store
        .add_task(&NewTask {
            project_id: notes.id,
            title: "kept".into(),
            ..Default::default()
        })
        .unwrap();

    let inner = store
        .init_project(&dir_identity("/docs/notes/2026"), MACHINE)
        .unwrap();
    assert_ne!(inner.project.id, notes.id);
    assert_eq!(inner.parent.map(|p| p.id), Some(notes.id));

    // The nearest project wins, on both sides of the new one.
    let below = store
        .resolve_project(&dir_identity("/docs/notes/2026/oct"), MACHINE)
        .unwrap();
    assert_eq!(below.id, inner.project.id);
    let beside = store
        .resolve_project(&dir_identity("/docs/notes/2025"), MACHINE)
        .unwrap();
    assert_eq!(beside.id, notes.id);

    // Tasks stay in the project they were added to.
    assert_eq!(store.task(kept.id).unwrap().project_id, notes.id);

    // Doing it again changes nothing.
    let again = store
        .init_project(&dir_identity("/docs/notes/2026"), MACHINE)
        .unwrap();
    assert_eq!(again.project.id, inner.project.id);
    assert_eq!(again.parent.map(|p| p.id), Some(notes.id));
    let top = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    assert_eq!(top.parent, None);
}

#[test]
fn a_project_with_a_path_inside_another_of_its_own_has_no_parent() {
    let mut store = Store::open_in_memory().unwrap();
    let docs = store
        .init_project(&dir_identity("/docs"), MACHINE)
        .unwrap()
        .project;
    store.link_path(docs.id, MACHINE, "/docs/sub").unwrap();

    let outcome = store
        .init_project(&dir_identity("/docs/sub"), MACHINE)
        .unwrap();
    assert_eq!(outcome.project.id, docs.id);
    assert_eq!(outcome.parent, None);

    let top = store.init_project(&dir_identity("/docs"), MACHINE).unwrap();
    assert_eq!(top.nested_paths, Vec::<String>::new());
}

#[test]
fn a_git_repo_cannot_contain_projects() {
    let mut store = Store::open_in_memory().unwrap();
    store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();

    let err = store
        .init_project(&dir_identity("/src/foo/docs"), MACHINE)
        .unwrap_err();
    match err {
        Error::NestedProject { ancestor, name, .. } => {
            assert_eq!(ancestor, "/src/foo");
            assert_eq!(name, "foo");
        }
        other => panic!("unexpected error: {other}"),
    }

    let notes = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    let result = store.move_project(notes.id, MACHINE, "/docs/notes", "/src/foo/deep/notes");
    assert!(
        matches!(result, Err(Error::NestedProject { .. })),
        "{result:?}"
    );

    let result = store.link_path(notes.id, MACHINE, "/src/foo/notes");
    assert!(
        matches!(result, Err(Error::NestedProject { .. })),
        "{result:?}"
    );

    // A failed move leaves the project where it was.
    let found = store
        .resolve_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    assert_eq!(found.id, notes.id);
}

#[test]
fn a_directory_that_becomes_a_repo_stops_holding_projects() {
    let mut store = Store::open_in_memory().unwrap();
    let docs = store
        .init_project(&dir_identity("/docs"), MACHINE)
        .unwrap()
        .project;

    // Without a remote, the repo is keyed by the same path as the directory.
    let repo = store
        .resolve_project(&git_identity("/docs", "/docs"), MACHINE)
        .unwrap();
    assert_eq!(repo.id, docs.id);
    assert_eq!(repo.kind, ProjectKind::Git);

    let result = store.init_project(&dir_identity("/docs/notes"), MACHINE);
    assert!(
        matches!(result, Err(Error::NestedProject { .. })),
        "{result:?}"
    );
}

#[test]
fn a_repo_that_is_gone_turns_back_into_a_directory() {
    let mut store = Store::open_in_memory().unwrap();
    store.init_project(&dir_identity("/docs"), MACHINE).unwrap();
    store
        .resolve_project(&git_identity("/docs", "/docs"), MACHINE)
        .unwrap();

    let docs = store.init_project(&dir_identity("/docs"), MACHINE).unwrap();
    assert_eq!(docs.project.kind, ProjectKind::Dir);
    store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();

    // With a remote, the repo is still known by that remote.
    store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    let foo = store
        .init_project(&dir_identity("/src/foo"), MACHINE)
        .unwrap();
    assert_eq!(foo.project.kind, ProjectKind::Git);
}

/// The directory projects left inside a repo at `root`, with a directory project at each of `dirs`.
fn nested_in_repo(root: &str, dirs: &[&str]) -> Vec<String> {
    let mut store = Store::open_in_memory().unwrap();
    for dir in dirs {
        store.init_project(&dir_identity(dir), MACHINE).unwrap();
    }
    let key = format!("forgejo/xleon/{}", root.len());
    let repo = store
        .init_project(&git_identity(&key, root), MACHINE)
        .unwrap();
    repo.nested_paths
}

#[test]
fn nested_paths_are_found_below_a_windows_path_and_a_unix_one() {
    assert_eq!(
        nested_in_repo(r"C:\repos\a", &[r"C:\repos\a\b", r"C:\repos\ab"]),
        [r"C:\repos\a\b"]
    );
    assert_eq!(nested_in_repo("/x", &["/x/y", "/xy"]), ["/x/y"]);
    // A Unix directory whose name ends in a backslash: its children sit below `/w\/`.
    assert_eq!(nested_in_repo(r"/w\", &[r"/w\/n"]), [r"/w\/n"]);
}

#[test]
fn init_in_a_repo_lists_the_directory_projects_left_inside() {
    let mut store = Store::open_in_memory().unwrap();
    store.init_project(&dir_identity("/docs"), MACHINE).unwrap();
    store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    store
        .resolve_project(&git_identity("forgejo/xleon/site", "/docs/site"), MACHINE)
        .unwrap();

    let repo = store
        .init_project(&git_identity("forgejo/xleon/docs", "/docs"), MACHINE)
        .unwrap();
    assert_eq!(repo.project.kind, ProjectKind::Git);
    assert_eq!(repo.nested_paths, ["/docs/notes"]);
}

#[test]
fn a_directory_project_can_still_hold_a_git_repo() {
    let mut store = Store::open_in_memory().unwrap();
    let docs = store
        .init_project(&dir_identity("/docs"), MACHINE)
        .unwrap()
        .project;
    let site = store
        .resolve_project(&git_identity("forgejo/xleon/site", "/docs/site"), MACHINE)
        .unwrap();
    assert_ne!(site.id, docs.id);
}

#[test]
fn another_machine_keeps_resolving_to_the_outer_project() {
    let mut store = Store::open_in_memory().unwrap();
    let notes = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    store.link_path(notes.id, "other", "/docs/notes").unwrap();
    store
        .init_project(&dir_identity("/docs/notes/2026"), MACHINE)
        .unwrap();

    let there = store
        .resolve_project(&dir_identity("/docs/notes/2026"), "other")
        .unwrap();
    assert_eq!(there.id, notes.id);
}

#[test]
fn a_directory_project_can_move_inside_another() {
    let mut store = Store::open_in_memory().unwrap();
    let notes = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    let other = store
        .init_project(&dir_identity("/docs/other"), MACHINE)
        .unwrap()
        .project;

    store
        .move_project(notes.id, MACHINE, "/docs/notes", "/docs/other/notes")
        .unwrap();

    let inner = store
        .resolve_project(&dir_identity("/docs/other/notes/2026"), MACHINE)
        .unwrap();
    assert_eq!(inner.id, notes.id);
    let outer = store
        .resolve_project(&dir_identity("/docs/other/misc"), MACHINE)
        .unwrap();
    assert_eq!(outer.id, other.id);
}

#[test]
fn init_above_existing_projects_reports_them() {
    let mut store = Store::open_in_memory().unwrap();
    let notes = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    store
        .resolve_project(&git_identity("forgejo/xleon/site", "/docs/site"), MACHINE)
        .unwrap();

    let docs = store.init_project(&dir_identity("/docs"), MACHINE).unwrap();
    assert_eq!(docs.nested_paths, ["/docs/notes", "/docs/site"]);

    // The nearest project wins: notes keeps its own subdirectories.
    let inner = store
        .resolve_project(&dir_identity("/docs/notes/2026"), MACHINE)
        .unwrap();
    assert_eq!(inner.id, notes.id);
    let outer = store
        .resolve_project(&dir_identity("/docs/misc"), MACHINE)
        .unwrap();
    assert_eq!(outer.id, docs.project.id);
}

#[test]
fn git_repos_inside_a_directory_project_are_their_own_project() {
    let mut store = Store::open_in_memory().unwrap();
    let docs = store
        .init_project(&dir_identity("/docs"), MACHINE)
        .unwrap()
        .project;
    let repo = store
        .resolve_project(&git_identity("forgejo/xleon/site", "/docs/site"), MACHINE)
        .unwrap();
    assert_ne!(repo.id, docs.id);
}

#[test]
fn inbox_is_created_once_and_listed_first() {
    let (mut store, _) = store_with_project();
    let inbox = store.inbox().unwrap();
    assert_eq!(inbox.kind, ProjectKind::Inbox);
    assert_eq!(store.inbox().unwrap().id, inbox.id);
    assert_eq!(store.list_projects(None).unwrap()[0].project.id, inbox.id);
}

#[test]
fn a_repo_keyed_or_aliased_inbox_is_refused() {
    let (mut store, _) = store_with_project();
    let inbox = store.inbox().unwrap();

    let keyed = git_identity("inbox", "/src/inbox");
    assert!(matches!(
        store.resolve_project(&keyed, MACHINE),
        Err(Error::Invalid(_))
    ));
    let mut aliased = git_identity("forgejo/xleon/other", "/src/other");
    aliased.aliases.push("inbox".into());
    assert!(matches!(
        store.resolve_project(&aliased, MACHINE),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        store.init_project(&keyed, MACHINE),
        Err(Error::Invalid(_))
    ));

    assert_eq!(store.inbox().unwrap().id, inbox.id);
    assert_eq!(store.project(inbox.id).unwrap().kind, ProjectKind::Inbox);
}

#[test]
fn init_with_the_inbox_key_is_refused_before_the_inbox_exists() {
    let mut store = Store::open_in_memory().unwrap();
    let mut identity = dir_identity("/docs/inbox");
    identity.key = "inbox".into();

    assert!(matches!(
        store.init_project(&identity, MACHINE),
        Err(Error::Invalid(_))
    ));

    assert_eq!(store.inbox().unwrap().kind, ProjectKind::Inbox);
}

#[test]
fn the_inbox_cannot_be_linked_or_moved() {
    let (mut store, _) = store_with_project();
    let inbox = store.inbox().unwrap();

    assert!(matches!(
        store.link_path(inbox.id, MACHINE, "/src/here"),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        store.move_project(inbox.id, MACHINE, "/src/here", "/src/there"),
        Err(Error::Invalid(_))
    ));
    let paths = store.project_paths(MACHINE).unwrap();
    assert!(paths.iter().all(|p| p.project_id != inbox.id));
}

#[test]
fn a_project_cannot_move_to_the_inbox_key() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;

    let result = store.move_project(project.id, MACHINE, "/docs/notes", "inbox");

    assert!(matches!(result, Err(Error::Invalid(_))));
    assert_eq!(store.project(project.id).unwrap().key, "/docs/notes");
    assert_eq!(store.inbox().unwrap().kind, ProjectKind::Inbox);
}

#[test]
fn add_and_list_in_manual_order() {
    let (mut store, project) = store_with_project();
    add(&mut store, &project, "first", None);
    add(&mut store, &project, "second", None);

    let filter = TaskFilter {
        project_id: Some(project.id),
        ..Default::default()
    };
    let tasks = store.list_tasks(&filter).unwrap();
    assert_eq!(titles(&tasks), ["first", "second"]);
    assert!(tasks[0].position < tasks[1].position);
}

#[test]
fn list_without_project_groups_by_project_then_position() {
    let (mut store, foo) = store_with_project();
    let bar = store
        .resolve_project(&git_identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    add(&mut store, &foo, "a1", None);
    add(&mut store, &bar, "b1", None);
    add(&mut store, &foo, "a2", None);
    add(&mut store, &bar, "b2", None);

    // Projects are ordered by id, not by creation.
    let expected = if foo.id.to_string() < bar.id.to_string() {
        ["a1", "a2", "b1", "b2"]
    } else {
        ["b1", "b2", "a1", "a2"]
    };
    let tasks = store.list_tasks(&TaskFilter::default()).unwrap();
    assert_eq!(titles(&tasks), expected);
}

#[test]
fn empty_titles_are_rejected() {
    let (mut store, project) = store_with_project();
    let err = store
        .add_task(&NewTask {
            project_id: project.id,
            title: "   ".into(),
            ..Default::default()
        })
        .unwrap_err();
    assert!(matches!(err, Error::Rejected(_)));

    let id = add(&mut store, &project, "kept", None);
    let err = store
        .update_task(
            id,
            TaskPatch {
                title: Some("   ".into()),
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(matches!(err, Error::Rejected(_)));
    assert_eq!(store.task(id).unwrap().title, "kept");
}

#[test]
fn titles_over_the_limit_are_rejected() {
    let (mut store, project) = store_with_project();
    let new_task = |title: String| NewTask {
        project_id: project.id,
        title,
        ..Default::default()
    };
    // Characters, not bytes; the spaces around a title do not count.
    let longest = "ñ".repeat(MAX_TITLE_CHARS);
    let id = store
        .add_task(&new_task(format!("  {longest}  ")))
        .unwrap()
        .id;
    assert_eq!(store.task(id).unwrap().title, longest);

    let too_long = "ñ".repeat(MAX_TITLE_CHARS + 1);
    let err = store.add_task(&new_task(too_long.clone())).unwrap_err();
    assert!(matches!(err, Error::Rejected(_)));

    let title = |title: String| TaskPatch {
        title: Some(title),
        ..Default::default()
    };
    let err = store.update_task(id, title(too_long)).unwrap_err();
    assert!(matches!(err, Error::Rejected(_)));
    assert_eq!(store.task(id).unwrap().title, longest);
}

#[test]
fn notes_over_the_limit_are_rejected() {
    let (mut store, project) = store_with_project();
    // Characters, not bytes.
    let longest = "ñ".repeat(MAX_NOTES_CHARS);
    let too_long = "ñ".repeat(MAX_NOTES_CHARS + 1);
    let new_task = |notes: &str| NewTask {
        project_id: project.id,
        title: "long notes".into(),
        notes_md: notes.into(),
        ..Default::default()
    };
    let id = store.add_task(&new_task(&longest)).unwrap().id;
    assert_eq!(store.task(id).unwrap().notes_md, longest);
    let err = store.add_task(&new_task(&too_long)).unwrap_err();
    assert!(matches!(err, Error::Invalid(_)), "{err:?}");

    let notes = |notes: &str| TaskPatch {
        notes_md: Some(notes.into()),
        ..Default::default()
    };
    let err = store.update_task(id, notes(&too_long)).unwrap_err();
    assert!(matches!(err, Error::Invalid(_)), "{err:?}");
    assert_eq!(store.task(id).unwrap().notes_md, longest);
    let shorter = "ñ".repeat(MAX_NOTES_CHARS - 1);
    assert_eq!(
        store.update_task(id, notes(&shorter)).unwrap().notes_md,
        shorter
    );
}

#[test]
fn titles_are_trimmed() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "  padded  ", None);
    assert_eq!(store.task(id).unwrap().title, "padded");

    let task = store
        .update_task(
            id,
            TaskPatch {
                title: Some("  renamed  ".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(task.title, "renamed");
}

#[test]
fn due_filters_use_the_client_today() {
    let (mut store, project) = store_with_project();
    let today = NaiveDate::from_ymd_opt(2026, 10, 19).unwrap();
    add(
        &mut store,
        &project,
        "late",
        today.checked_sub_days(Days::new(2)),
    );
    add(&mut store, &project, "now", Some(today));
    add(
        &mut store,
        &project,
        "later",
        today.checked_add_days(Days::new(3)),
    );
    add(&mut store, &project, "someday", None);

    let list = |due| {
        let filter = TaskFilter {
            due: Some(due),
            today: Some(today),
            ..Default::default()
        };
        titles(&store.list_tasks(&filter).unwrap()).join(",")
    };
    assert_eq!(list(DueFilter::Overdue), "late");
    assert_eq!(list(DueFilter::Today), "now");
    assert_eq!(list(DueFilter::Upcoming), "later");
    assert_eq!(list(DueFilter::NoDate), "someday");
}

#[test]
fn due_filter_without_today_is_an_error() {
    let (store, _) = store_with_project();
    let filter = TaskFilter {
        due: Some(DueFilter::Today),
        ..Default::default()
    };
    assert_eq!(store.list_tasks(&filter).unwrap_err().code(), "invalid");
}

#[test]
fn complete_and_uncomplete() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);

    let done = store.complete_task(id).unwrap();
    assert!(done.is_completed());
    // Completing twice keeps the original completion time.
    assert_eq!(
        store.complete_task(id).unwrap().completed_at,
        done.completed_at
    );

    let open = TaskFilter::default();
    let completed = TaskFilter {
        status: StatusFilter::Completed,
        ..Default::default()
    };
    assert_eq!(store.list_tasks(&open).unwrap(), []);
    assert_eq!(store.list_tasks(&completed).unwrap().len(), 1);

    assert!(!store.uncomplete_task(id).unwrap().is_completed());
    assert_eq!(store.list_tasks(&open).unwrap().len(), 1);
}

#[test]
fn complete_at_a_past_time() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);
    let at = "2026-10-18T21:30:00Z"
        .parse::<chrono::DateTime<Utc>>()
        .unwrap();

    assert_eq!(
        store.complete_task_at(id, at).unwrap().completed_at,
        Some(at)
    );
    // An explicit time replaces an earlier completion.
    let earlier = at - TimeDelta::days(3);
    assert_eq!(
        store.complete_task_at(id, earlier).unwrap().completed_at,
        Some(earlier)
    );

    let future = Utc::now() + TimeDelta::hours(1);
    assert!(matches!(
        store.complete_task_at(id, future),
        Err(Error::Invalid(_))
    ));
    assert_eq!(store.task(id).unwrap().completed_at, Some(earlier));
}

#[test]
fn complete_slightly_ahead_is_clamped_to_now() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);
    let before = Utc::now();

    // A client clock a few seconds ahead of the server's is not an error.
    let at = before + TimeDelta::seconds(30);
    let completed_at = store
        .complete_task_at(id, at)
        .unwrap()
        .completed_at
        .unwrap();
    assert!(completed_at >= before && completed_at <= Utc::now());
}

#[test]
fn completed_since_leaves_out_older_completions() {
    let (mut store, project) = store_with_project();
    add(&mut store, &project, "open", None);
    let done = add(&mut store, &project, "done", None);
    store.complete_task(done).unwrap();

    let list = |since| {
        let filter = TaskFilter {
            status: StatusFilter::All,
            completed_since: Some(since),
            ..Default::default()
        };
        titles(&store.list_tasks(&filter).unwrap()).join(",")
    };
    let now = Utc::now();
    assert_eq!(list(now - TimeDelta::hours(1)), "open,done");
    assert_eq!(list(now + TimeDelta::hours(1)), "open");
}

#[test]
fn due_and_completion_window_filters_combine() {
    let (mut store, project) = store_with_project();
    let today = NaiveDate::from_ymd_opt(2026, 10, 19).unwrap();
    let yesterday = today.checked_sub_days(Days::new(1));
    let now = Utc::now();
    add(&mut store, &project, "open", yesterday);
    add(&mut store, &project, "not due", Some(today));
    for (title, ago) in [("too old", 5), ("in window", 2), ("too recent", 0)] {
        let id = add(&mut store, &project, title, yesterday);
        let at = now - TimeDelta::days(ago) - TimeDelta::minutes(1);
        store.complete_task_at(id, at).unwrap();
    }

    let filter = TaskFilter {
        status: StatusFilter::All,
        due: Some(DueFilter::Overdue),
        today: Some(today),
        completed_since: Some(now - TimeDelta::days(3)),
        completed_before: Some(now - TimeDelta::days(1)),
        ..Default::default()
    };
    let tasks = store.list_tasks(&filter).unwrap();
    let mut found = titles(&tasks);
    found.sort_unstable();
    assert_eq!(found, ["in window", "open"]);
}

#[test]
fn completed_tasks_page_back_in_time_and_count_per_project() {
    let (mut store, project) = store_with_project();
    let other = store
        .resolve_project(&git_identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    add(&mut store, &project, "open", None);
    for title in ["first", "second", "third"] {
        let id = add(&mut store, &project, title, None);
        store.complete_task(id).unwrap();
    }
    let elsewhere = add(&mut store, &other, "elsewhere", None);
    store.complete_task(elsewhere).unwrap();

    let completed = |limit, before| TaskFilter {
        status: StatusFilter::Completed,
        project_id: Some(project.id),
        limit,
        completed_before: before,
        ..Default::default()
    };
    // Most recent first; a limit keeps the newest.
    let page = store.list_tasks(&completed(Some(2), None)).unwrap();
    assert_eq!(titles(&page), ["third", "second"]);
    // Before an instant: only what was completed earlier.
    let before = page[1].completed_at;
    let older = store.list_tasks(&completed(None, before)).unwrap();
    assert_eq!(titles(&older), ["first"]);

    let count = store
        .count_tasks(&TaskFilter {
            status: StatusFilter::Completed,
            limit: Some(1),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(count.total, 4, "the limit does not apply to counts");
    assert_eq!(count.by_project[&project.id], 3);
    assert_eq!(count.by_project[&other.id], 1);
}

#[test]
fn subtasks_nest_and_stay_in_their_project() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let child = store
        .add_task(&NewTask {
            project_id: project.id,
            parent_id: Some(parent),
            title: "child".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(child.parent_id, Some(parent));

    let mut above = child.id;
    for title in ["third", "fourth", "fifth"] {
        above = add_subtask(&mut store, &project, above, title);
    }
    let fifth = store.task(above).unwrap();
    assert_eq!(fifth.title, "fifth");

    let inbox = store.inbox().unwrap();
    let elsewhere = store.add_task(&NewTask {
        project_id: inbox.id,
        parent_id: Some(parent),
        title: "elsewhere".into(),
        ..Default::default()
    });
    assert!(matches!(elsewhere, Err(Error::Rejected(_))));
}

fn add_subtask(store: &mut Store, project: &Project, parent: TaskId, title: &str) -> TaskId {
    store
        .add_task(&NewTask {
            project_id: project.id,
            parent_id: Some(parent),
            title: title.into(),
            ..Default::default()
        })
        .unwrap()
        .id
}

#[test]
fn restoring_brings_back_the_task_and_the_subtasks_of_that_delete() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "restorable parent", None);
    let earlier = add_subtask(&mut store, &project, parent, "restorable earlier");
    let child = add_subtask(&mut store, &project, parent, "restorable child");
    store.delete_task(earlier).unwrap();
    store.delete_task(parent).unwrap();
    let filter = TaskFilter::default();
    assert_eq!(store.search("restorable", &filter).unwrap(), []);

    let restored = store.restore_task(parent).unwrap();

    assert_eq!(restored.id, parent);
    assert!(restored.deleted_at.is_none());
    assert!(store.task(child).unwrap().deleted_at.is_none());
    assert!(store.task(earlier).unwrap().deleted_at.is_some());
    let hits = store.search("restorable", &filter).unwrap();
    let found = hit_titles(&hits);
    assert!(found.contains(&"restorable parent"), "{found:?}");
    assert!(found.contains(&"restorable child"), "{found:?}");
    assert!(!found.contains(&"restorable earlier"), "{found:?}");
    assert_eq!(store.list_tasks(&filter).unwrap().len(), 2);
}

#[test]
fn restoring_a_live_or_unknown_task_is_an_error() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "alive", None);
    assert!(matches!(store.restore_task(id), Err(Error::Invalid(_))));
    assert!(matches!(
        store.restore_task(TaskId::from_uuid(uuid::Uuid::from_u128(1))),
        Err(Error::NotFound { .. })
    ));
}

#[test]
fn restoring_a_subtask_needs_its_parent() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let child = add_subtask(&mut store, &project, parent, "child");
    store.delete_task(child).unwrap();
    store.delete_task(parent).unwrap();

    assert!(matches!(store.restore_task(child), Err(Error::Invalid(_))));
    store.restore_task(parent).unwrap();
    store.restore_task(child).unwrap();
    assert!(store.task(child).unwrap().deleted_at.is_none());
}

#[test]
fn restoring_after_the_project_is_gone_is_an_error() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);
    store.delete_task(id).unwrap();
    store.delete_project(project.id).unwrap();

    assert_eq!(store.restore_task(id).unwrap_err().code(), "not_found");
}

#[test]
fn deleted_task_cannot_be_a_parent() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    store.delete_task(parent).unwrap();
    let before = store.list_tasks(&TaskFilter::default()).unwrap().len();

    let child = store.add_task(&NewTask {
        project_id: project.id,
        parent_id: Some(parent),
        title: "orphan".into(),
        ..Default::default()
    });
    assert!(matches!(child, Err(Error::NotFound { .. })));
    let after = store.list_tasks(&TaskFilter::default()).unwrap().len();
    assert_eq!(before, after);
}

fn reparent(store: &mut Store, id: TaskId, parent: Option<TaskId>) -> nudo_core::Result<Task> {
    store.update_task(
        id,
        TaskPatch {
            parent_id: Some(parent),
            ..Default::default()
        },
    )
}

#[test]
fn a_task_becomes_a_subtask_and_back() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let first = add_subtask(&mut store, &project, parent, "first");
    let task = add(&mut store, &project, "task", None);
    let task = store.task(task).unwrap();
    add(&mut store, &project, "last", None);

    let moved = reparent(&mut store, task.id, Some(parent)).unwrap();
    assert_eq!(moved.parent_id, Some(parent));
    assert_eq!((moved.id, moved.created_at), (task.id, task.created_at));
    assert!(moved.position > store.task(first).unwrap().position);
    let under = TaskFilter {
        parent_id: Some(parent),
        ..Default::default()
    };
    assert_eq!(
        titles(&store.list_tasks(&under).unwrap()),
        ["first", "task"]
    );

    let back = reparent(&mut store, task.id, None).unwrap();
    assert_eq!(back.parent_id, None);
    assert_eq!((back.id, back.created_at), (task.id, task.created_at));
    let top: Vec<_> = store
        .list_tasks(&TaskFilter::default())
        .unwrap()
        .into_iter()
        .filter(|t| t.parent_id.is_none())
        .collect();
    assert_eq!(titles(&top), ["parent", "last", "task"]);
}

#[test]
fn a_subtask_moves_between_parents() {
    let (mut store, project) = store_with_project();
    let a = add(&mut store, &project, "a", None);
    let b = add(&mut store, &project, "b", None);
    let child = add_subtask(&mut store, &project, a, "child");
    add_subtask(&mut store, &project, b, "b1");

    let moved = reparent(&mut store, child, Some(b)).unwrap();
    assert_eq!(moved.parent_id, Some(b));
    let of = |parent| TaskFilter {
        parent_id: Some(parent),
        ..Default::default()
    };
    assert_eq!(titles(&store.list_tasks(&of(b)).unwrap()), ["b1", "child"]);
    assert_eq!(store.list_tasks(&of(a)).unwrap(), []);
}

#[test]
fn reparenting_follows_the_subtask_rules() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let child = add_subtask(&mut store, &project, parent, "child");
    let task = add(&mut store, &project, "task", None);
    let inbox = store.inbox().unwrap();
    let elsewhere = store
        .add_task(&NewTask {
            project_id: inbox.id,
            title: "elsewhere".into(),
            ..Default::default()
        })
        .unwrap()
        .id;
    let gone = add(&mut store, &project, "gone", None);
    store.delete_task(gone).unwrap();
    let invalid = |r: nudo_core::Result<Task>, what: &str| match r {
        Err(Error::Invalid(msg)) => assert!(msg.contains(what), "{msg}"),
        Err(Error::Rejected(rejection)) => {
            assert!(rejection.to_string().contains(what), "{rejection}");
        }
        other => panic!("expected Invalid({what}), got {other:?}"),
    };

    invalid(reparent(&mut store, task, Some(elsewhere)), "same project");
    invalid(
        reparent(&mut store, parent, Some(child)),
        "its own subtasks",
    );
    invalid(reparent(&mut store, task, Some(task)), "its own parent");
    let both = TaskPatch {
        project_id: Some(inbox.id),
        parent_id: Some(Some(parent)),
        ..Default::default()
    };
    invalid(store.update_task(task, both), "separately");
    assert!(matches!(
        reparent(&mut store, task, Some(gone)),
        Err(Error::NotFound { .. })
    ));
    let unknown = TaskId::from_uuid(uuid::Uuid::from_u128(1));
    assert!(matches!(
        reparent(&mut store, task, Some(unknown)),
        Err(Error::NotFound { .. })
    ));
    assert_eq!(store.task(task).unwrap().parent_id, None);

    // The same parent, or the top level for a top-level task, changes nothing.
    let before = store.task(child).unwrap();
    let same = reparent(&mut store, child, Some(parent)).unwrap();
    assert_eq!(same.position, before.position);
    let top = store.task(task).unwrap();
    assert_eq!(
        reparent(&mut store, task, None).unwrap().position,
        top.position
    );
    // With the same project, a parent change is not a project change.
    let same_project = TaskPatch {
        project_id: Some(project.id),
        parent_id: Some(Some(parent)),
        ..Default::default()
    };
    assert_eq!(
        store.update_task(task, same_project).unwrap().parent_id,
        Some(parent)
    );
}

#[test]
fn a_task_whose_subtasks_are_deleted_can_become_a_subtask() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let task = add(&mut store, &project, "task", None);
    let child = add_subtask(&mut store, &project, task, "child");
    store.delete_task(child).unwrap();

    assert_eq!(
        reparent(&mut store, task, Some(parent)).unwrap().parent_id,
        Some(parent)
    );
}

#[test]
fn restoring_a_subtask_whose_parent_became_a_subtask_brings_it_back() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let task = add(&mut store, &project, "task", None);
    let child = add_subtask(&mut store, &project, task, "child");
    store.delete_task(child).unwrap();
    reparent(&mut store, task, Some(parent)).unwrap();

    assert!(store.restore_task(child).unwrap().deleted_at.is_none());
}

#[test]
fn parent_filter_lists_only_that_tasks_subtasks() {
    let (mut store, project) = store_with_project();
    let a = add(&mut store, &project, "a", None);
    let b = add(&mut store, &project, "b", None);
    add(&mut store, &project, "top level", None);
    let mut sub = |parent, title: &str| {
        store
            .add_task(&NewTask {
                project_id: project.id,
                parent_id: Some(parent),
                title: title.into(),
                ..Default::default()
            })
            .unwrap()
            .id
    };
    let a1 = sub(a, "a1");
    sub(a, "a2");
    sub(b, "b1");
    store.complete_task(a1).unwrap();

    let of_a = |status| TaskFilter {
        parent_id: Some(a),
        status,
        ..Default::default()
    };
    let all = store.list_tasks(&of_a(StatusFilter::All)).unwrap();
    assert_eq!(titles(&all), ["a1", "a2"]);
    let open = store.list_tasks(&of_a(StatusFilter::Open)).unwrap();
    assert_eq!(titles(&open), ["a2"]);

    let count = store.count_tasks(&of_a(StatusFilter::All)).unwrap();
    assert_eq!(count.total, 2);
    assert_eq!(count.by_project[&project.id], 2);
}

#[test]
fn delete_is_soft_and_cascades_to_subtasks() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let child = store
        .add_task(&NewTask {
            project_id: project.id,
            parent_id: Some(parent),
            title: "child".into(),
            ..Default::default()
        })
        .unwrap();

    store.delete_task(parent).unwrap();
    assert_eq!(store.list_tasks(&TaskFilter::default()).unwrap(), []);
    assert!(store.task(child.id).unwrap().deleted_at.is_some());
    assert!(matches!(
        store.live_task(child.id),
        Err(Error::NotFound { .. })
    ));
    assert!(matches!(
        store.complete_task(parent),
        Err(Error::NotFound { .. })
    ));
}

#[test]
fn deleted_tasks_cannot_be_changed() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);
    let completed_at = store.complete_task(id).unwrap().completed_at;
    store.delete_task(id).unwrap();

    let patch = TaskPatch {
        title: Some("renamed".into()),
        ..Default::default()
    };
    assert!(matches!(
        store.update_task(id, patch),
        Err(Error::NotFound { .. })
    ));
    assert!(matches!(
        store.uncomplete_task(id),
        Err(Error::NotFound { .. })
    ));
    let past = Utc::now() - TimeDelta::days(1);
    assert!(matches!(
        store.complete_task_at(id, past),
        Err(Error::NotFound { .. })
    ));

    let task = store.task(id).unwrap();
    assert_eq!(task.title, "task");
    assert_eq!(task.completed_at, completed_at);
}

#[test]
fn update_changes_only_the_given_fields() {
    let (mut store, project) = store_with_project();
    let due = NaiveDate::from_ymd_opt(2026, 10, 20);
    let id = add(&mut store, &project, "old title", due);

    let task = store
        .update_task(
            id,
            TaskPatch {
                notes_md: Some("some *notes*".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(task.title, "old title");
    assert_eq!(task.due_date, due);
    assert_eq!(task.notes_md, "some *notes*");

    let task = store
        .update_task(
            id,
            TaskPatch {
                title: Some("new title".into()),
                due_date: Some(None),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(task.title, "new title");
    assert_eq!(task.due_date, None);
}

fn at_ten() -> Option<NaiveTime> {
    NaiveTime::from_hms_opt(10, 0, 0)
}

#[test]
fn a_due_time_needs_a_due_date() {
    let (mut store, project) = store_with_project();
    let new = NewTask {
        project_id: project.id,
        title: "timed".into(),
        due_time: at_ten(),
        ..Default::default()
    };
    assert!(matches!(store.add_task(&new), Err(Error::Invalid(_))));

    let id = add(&mut store, &project, "task", None);
    let patch = TaskPatch {
        due_time: Some(at_ten()),
        ..Default::default()
    };
    assert!(matches!(
        store.update_task(id, patch),
        Err(Error::Invalid(_))
    ));
    // The date and the time can come in the same patch.
    let task = store
        .update_task(
            id,
            TaskPatch {
                due_date: Some(NaiveDate::from_ymd_opt(2026, 11, 20)),
                due_time: Some(at_ten()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(task.due_time, at_ten());
    // And a date that goes away in the same patch as a time is an error.
    let patch = TaskPatch {
        due_date: Some(None),
        due_time: Some(at_ten()),
        ..Default::default()
    };
    assert!(matches!(
        store.update_task(id, patch),
        Err(Error::Invalid(_))
    ));
}

#[test]
fn a_due_time_has_minute_precision() {
    let (mut store, project) = store_with_project();
    let new = NewTask {
        project_id: project.id,
        title: "timed".into(),
        due_date: NaiveDate::from_ymd_opt(2026, 11, 20),
        due_time: NaiveTime::from_hms_opt(10, 0, 30),
        ..Default::default()
    };
    assert!(matches!(store.add_task(&new), Err(Error::Invalid(_))));
    let new = NewTask {
        due_time: NaiveTime::from_hms_milli_opt(10, 0, 0, 5),
        ..new
    };
    assert!(matches!(store.add_task(&new), Err(Error::Invalid(_))));
}

#[test]
fn a_due_time_is_kept_by_a_patch_that_only_moves_the_date() {
    let (mut store, project) = store_with_project();
    let new = NewTask {
        project_id: project.id,
        title: "timed".into(),
        due_date: NaiveDate::from_ymd_opt(2026, 11, 20),
        due_time: NaiveTime::from_hms_opt(18, 30, 0),
        ..Default::default()
    };
    let id = store.add_task(&new).unwrap().id;
    assert_eq!(store.task(id).unwrap().due_time, new.due_time);

    let moved = store
        .update_task(
            id,
            TaskPatch {
                due_date: Some(NaiveDate::from_ymd_opt(2026, 11, 21)),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(moved.due_date, NaiveDate::from_ymd_opt(2026, 11, 21));
    assert_eq!(moved.due_time, new.due_time);

    // A patch without either keeps both.
    let kept = store
        .update_task(
            id,
            TaskPatch {
                title: Some("renamed".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(kept.due_time, new.due_time);

    // `null` clears only the time.
    let all_day = store
        .update_task(
            id,
            TaskPatch {
                due_time: Some(None),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(all_day.due_time, None);
    assert_eq!(all_day.due_date, NaiveDate::from_ymd_opt(2026, 11, 21));
}

#[test]
fn clearing_the_due_date_clears_the_time() {
    let (mut store, project) = store_with_project();
    let new = NewTask {
        project_id: project.id,
        title: "timed".into(),
        due_date: NaiveDate::from_ymd_opt(2026, 11, 20),
        due_time: at_ten(),
        ..Default::default()
    };
    let id = store.add_task(&new).unwrap().id;
    let task = store
        .update_task(
            id,
            TaskPatch {
                due_date: Some(None),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!((task.due_date, task.due_time), (None, None));
    assert_eq!(store.task(id).unwrap().due_time, None);
}

#[test]
fn a_patch_that_changes_nothing_writes_nothing() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);
    let before = store.change_counter();
    let task = store.task(id).unwrap();

    let same = store
        .update_task(
            id,
            TaskPatch {
                title: Some("task".into()),
                notes_md: Some(String::new()),
                due_date: Some(None),
                ..Default::default()
            },
        )
        .unwrap();

    assert_eq!(same.updated_at, task.updated_at);
    assert_eq!(store.change_counter(), before, "nothing was written");
}

#[test]
fn a_patch_that_leaves_the_text_alone_does_not_reindex_it() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);

    // A new title is written to the search index, which shows in the number of changes.
    let before = store.change_counter();
    store
        .update_task(
            id,
            TaskPatch {
                title: Some("renamed".into()),
                ..Default::default()
            },
        )
        .unwrap();
    let reindexed = store.change_counter() - before;
    assert!(reindexed > 1, "a new title is indexed again ({reindexed})");

    // A new date alone is not: the title and the notes are not in the `SET`, so the
    // trigger of the search index does not fire.
    let before = store.change_counter();
    let task = store
        .update_task(
            id,
            TaskPatch {
                due_date: Some(NaiveDate::from_ymd_opt(2026, 10, 20)),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(task.due_date, NaiveDate::from_ymd_opt(2026, 10, 20));
    assert_eq!(
        store.change_counter() - before,
        1,
        "the task is written and the search index is left alone"
    );
}

#[test]
fn a_label_the_task_already_has_changes_nothing() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);
    store
        .update_task(
            id,
            TaskPatch {
                add_labels: vec!["bug".into()],
                ..Default::default()
            },
        )
        .unwrap();
    let before = store.change_counter();
    let task = store.task(id).unwrap();

    let same = store
        .update_task(
            id,
            TaskPatch {
                add_labels: vec!["bug".into()],
                ..Default::default()
            },
        )
        .unwrap();

    assert_eq!(same.updated_at, task.updated_at);
    assert_eq!(same.labels.len(), 1);
    assert_eq!(store.change_counter(), before, "nothing was written");
}

#[test]
fn a_patch_that_removes_a_label_the_task_lacks_fails_as_it_did() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);

    // The project has no label of that name, so the patch fails.
    assert!(matches!(
        store.update_task(
            id,
            TaskPatch {
                remove_labels: vec!["nowhere".into()],
                ..Default::default()
            },
        ),
        Err(Error::NotFound { .. })
    ));

    // The project has the label, but the task doesn't: nothing changes, and nothing is
    // written.
    store
        .update_task(
            id,
            TaskPatch {
                add_labels: vec!["bug".into()],
                ..Default::default()
            },
        )
        .unwrap();
    store
        .update_task(
            id,
            TaskPatch {
                remove_labels: vec!["bug".into()],
                ..Default::default()
            },
        )
        .unwrap();
    let before = store.change_counter();
    let task = store.task(id).unwrap();
    let same = store
        .update_task(
            id,
            TaskPatch {
                remove_labels: vec!["bug".into()],
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(same.updated_at, task.updated_at);
    assert_eq!(store.change_counter(), before, "nothing was written");
}

#[test]
fn find_task_by_id_fragment() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);
    let full = id.to_string();

    assert_eq!(store.find_task(&short_id(&id)).unwrap().id, id);
    assert_eq!(store.find_task(&full[..13]).unwrap().id, id);
    let shortest = &full[full.len() - MIN_ID_FRAGMENT_LEN..];
    assert_eq!(store.find_task(shortest).unwrap().id, id);
    let too_short = &full[full.len() - (MIN_ID_FRAGMENT_LEN - 1)..];
    let Err(Error::Rejected(rejection)) = store.find_task(too_short) else {
        panic!("a short fragment is invalid");
    };
    assert!(
        matches!(rejection, Rejection::IdTooShort { .. }),
        "{rejection}"
    );
    assert!(matches!(
        store.find_task("ffffffff"),
        Err(Error::NotFound { .. })
    ));
    assert!(matches!(store.find_task("xyz"), Err(Error::Rejected(_))));
}

#[test]
fn search_ignores_case_and_accents_and_skips_deleted() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "Revisar migración", None);
    add(&mut store, &project, "Something else", None);

    assert_eq!(
        hit_titles(&store.search("migracion", &TaskFilter::default()).unwrap()),
        ["Revisar migración"]
    );
    assert_eq!(
        hit_titles(&store.search("REVISAR", &TaskFilter::default()).unwrap()),
        ["Revisar migración"]
    );

    store
        .update_task(
            id,
            TaskPatch {
                title: Some("Renamed".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        store.search("migracion", &TaskFilter::default()).unwrap(),
        []
    );

    store.delete_task(id).unwrap();
    assert_eq!(store.search("renamed", &TaskFilter::default()).unwrap(), []);
}

#[test]
fn search_matches_word_prefixes_and_survives_odd_input() {
    let (mut store, project) = store_with_project();
    add(&mut store, &project, "Review the Dockerfile", None);
    add(&mut store, &project, "Learn C++ templates", None);
    add(&mut store, &project, "Revisar migración", None);

    assert_eq!(
        hit_titles(&store.search("docker", &TaskFilter::default()).unwrap()),
        ["Review the Dockerfile"]
    );
    assert_eq!(
        hit_titles(&store.search("migra rev", &TaskFilter::default()).unwrap()),
        ["Revisar migración"]
    );
    assert_eq!(
        store
            .search("migracion docker", &TaskFilter::default())
            .unwrap(),
        []
    );
    for odd in ["C++", "-x", "\"", "a OR", "NEAR(", "*", "   "] {
        assert!(
            store.search(odd, &TaskFilter::default()).is_ok(),
            "search failed on {odd:?}"
        );
    }
    assert_eq!(
        hit_titles(&store.search("c++", &TaskFilter::default()).unwrap()),
        ["Learn C++ templates"]
    );
}

#[test]
fn search_finds_a_task_by_full_id() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "Target", None);
    add(&mut store, &project, "Other", None);

    let hits = store
        .search(&id.to_string(), &TaskFilter::default())
        .unwrap();
    assert_eq!(hit_titles(&hits), ["Target"]);
    assert_eq!(hits[0].snippet, None);
}

#[test]
fn search_finds_a_task_by_short_id_and_its_prefix() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "Target", None);
    let short = short_id(&id);

    for query in [
        short.clone(),
        short[..MIN_ID_FRAGMENT_LEN].to_string(),
        short.to_uppercase(),
        format!("  {short}  "),
    ] {
        assert_eq!(
            hit_titles(&store.search(&query, &TaskFilter::default()).unwrap()),
            ["Target"],
            "query {query:?}"
        );
    }
}

#[test]
fn search_ranks_id_matches_above_text_matches() {
    let (mut store, project) = store_with_project();
    let target = add(&mut store, &project, "Target", None);
    let short = short_id(&target);
    add(&mut store, &project, &format!("See {short}"), None);
    // Matches both by ID and by title: listed once, as an ID match.
    store
        .update_task(
            target,
            TaskPatch {
                title: Some(format!("Target {short}")),
                ..Default::default()
            },
        )
        .unwrap();

    assert_eq!(
        hit_titles(&store.search(&short, &TaskFilter::default()).unwrap()),
        [format!("Target {short}"), format!("See {short}")]
    );
}

#[test]
fn search_by_id_follows_filters_and_skips_deleted() {
    let (mut store, project) = store_with_project();
    let other = store
        .resolve_project(&git_identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    let done = add(&mut store, &project, "Done", None);
    store.complete_task(done).unwrap();
    let elsewhere = add(&mut store, &other, "Elsewhere", None);
    let deleted = add(&mut store, &project, "Deleted", None);
    store.delete_task(deleted).unwrap();

    let search = |id: TaskId, filter: TaskFilter| {
        hit_titles(&store.search(&short_id(&id), &filter).unwrap())
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    assert_eq!(search(done, TaskFilter::default()), Vec::<String>::new());
    assert_eq!(
        search(
            done,
            TaskFilter {
                status: StatusFilter::All,
                ..Default::default()
            }
        ),
        ["Done"]
    );
    assert_eq!(search(elsewhere, TaskFilter::default()), ["Elsewhere"]);
    assert_eq!(
        search(
            elsewhere,
            TaskFilter {
                project_id: Some(project.id),
                ..Default::default()
            }
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        search(
            deleted,
            TaskFilter {
                status: StatusFilter::All,
                ..Default::default()
            }
        ),
        Vec::<String>::new()
    );
}

#[test]
fn search_by_id_respects_the_limit() {
    let (mut store, project) = store_with_project();
    let target = add(&mut store, &project, "Target", None);
    let short = short_id(&target);
    add(&mut store, &project, &format!("See {short}"), None);

    let filter = TaskFilter {
        limit: Some(1),
        ..Default::default()
    };
    assert_eq!(
        hit_titles(&store.search(&short, &filter).unwrap()),
        ["Target"]
    );
}

#[test]
fn search_does_not_match_ids_with_short_or_non_hex_queries() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "Target", None);
    add(&mut store, &project, "zzzz notes", None);
    let short = short_id(&id);

    assert_eq!(
        store
            .search(&short[..MIN_ID_FRAGMENT_LEN - 1], &TaskFilter::default())
            .unwrap(),
        []
    );
    assert_eq!(
        hit_titles(&store.search("zzzz", &TaskFilter::default()).unwrap()),
        ["zzzz notes"]
    );
}

#[test]
fn id_lookups_take_nothing_longer_than_an_id() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "Target", None);
    // Every lookup needs a row for its `LIKE` to be evaluated.
    let note = NewComment {
        body_md: "note".to_owned(),
        ..Default::default()
    };
    store.add_comment(id, &note).unwrap();
    let link = AddLink {
        url: "https://github.com/xleon/foo/issues/1".to_owned(),
        ..Default::default()
    };
    store.link_task(id, &link).unwrap();
    store
        .add_session("laptop", &hash_token("laptop"), false)
        .unwrap();

    let long = "a".repeat(60_000);
    assert_eq!(store.search(&long, &TaskFilter::default()).unwrap(), []);
    let errors = [
        store.find_task(&long).unwrap_err(),
        store.find_comment(&long).unwrap_err(),
        store.find_session(&long).unwrap_err(),
        store.detach_link(id, &long).unwrap_err(),
    ];
    for error in errors {
        assert!(
            matches!(error, Error::Rejected(Rejection::InvalidId { .. })),
            "{error}"
        );
    }
    assert_eq!(store.find_task(&id.to_string()).unwrap().id, id);
}

#[test]
fn search_splits_words_at_nul() {
    let (mut store, project) = store_with_project();
    add(&mut store, &project, "a then b", None);

    let found = store.search("a\0b", &TaskFilter::default()).unwrap();
    assert_eq!(hit_titles(&found), ["a then b"]);
    assert_eq!(store.search("\0", &TaskFilter::default()).unwrap(), []);
}

#[test]
fn search_follows_status_filter() {
    let (mut store, project) = store_with_project();
    add(&mut store, &project, "Open docker task", None);
    let done = add(&mut store, &project, "Done docker task", None);
    store.complete_task(done).unwrap();

    let search = |status| {
        let filter = TaskFilter {
            status,
            ..Default::default()
        };
        let mut found = hit_titles(&store.search("docker", &filter).unwrap())
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        found.sort();
        found
    };
    assert_eq!(search(StatusFilter::default()), ["Open docker task"]);
    assert_eq!(search(StatusFilter::Completed), ["Done docker task"]);
    assert_eq!(
        search(StatusFilter::All),
        ["Done docker task", "Open docker task"]
    );
}

#[test]
fn search_can_be_restricted_to_a_project() {
    let (mut store, project) = store_with_project();
    let other = store
        .init_project(&dir_identity("/src/other"), MACHINE)
        .unwrap()
        .project;
    add(&mut store, &project, "Docker here", None);
    add(&mut store, &other, "Docker there", None);

    let filter = TaskFilter {
        project_id: Some(other.id),
        ..Default::default()
    };
    assert_eq!(
        hit_titles(&store.search("docker", &filter).unwrap()),
        ["Docker there"]
    );
    assert_eq!(
        store
            .search("docker", &TaskFilter::default())
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn search_honours_limit_keeping_best_matches() {
    let (mut store, project) = store_with_project();
    add(
        &mut store,
        &project,
        "Docker networking and more words in the title",
        None,
    );
    add(&mut store, &project, "Docker", None);

    let filter = TaskFilter {
        limit: Some(1),
        ..Default::default()
    };
    assert_eq!(
        hit_titles(&store.search("docker", &filter).unwrap()),
        ["Docker"]
    );
}

#[test]
fn search_ranks_title_matches_above_notes_matches() {
    let (mut store, project) = store_with_project();
    // bm25 alone puts notes that say little but "docker" above a longer title.
    let in_notes = add(&mut store, &project, "Set up the server", None);
    store
        .update_task(
            in_notes,
            TaskPatch {
                notes_md: Some("docker".into()),
                ..Default::default()
            },
        )
        .unwrap();
    add(
        &mut store,
        &project,
        "Write the docker compose file for the staging environment",
        None,
    );

    assert_eq!(
        hit_titles(&store.search("docker", &TaskFilter::default()).unwrap()),
        [
            "Write the docker compose file for the staging environment",
            "Set up the server"
        ]
    );
}

#[test]
fn search_keeps_title_matches_first_whatever_the_length_of_the_notes() {
    let (mut store, project) = store_with_project();
    let in_title = add(&mut store, &project, "Docker title", None);
    let in_notes = add(&mut store, &project, "Set up the server", None);
    add(&mut store, &project, "Unrelated", None);
    for (id, notes) in [
        (in_title, "lorem ipsum ".repeat(500)),
        (in_notes, "docker".to_string()),
    ] {
        store
            .update_task(
                id,
                TaskPatch {
                    notes_md: Some(notes),
                    ..Default::default()
                },
            )
            .unwrap();
    }

    assert_eq!(
        hit_titles(&store.search("docker", &TaskFilter::default()).unwrap()),
        ["Docker title", "Set up the server"]
    );
}

#[test]
fn search_shows_a_snippet_only_when_the_notes_match() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "Deploy", None);
    store
        .update_task(
            id,
            TaskPatch {
                notes_md: Some("First build the\n\nDocker image, then push it.".into()),
                ..Default::default()
            },
        )
        .unwrap();

    let hits = store.search("docker", &TaskFilter::default()).unwrap();
    assert_eq!(
        hits[0].snippet.as_deref(),
        Some("First build the **Docker** image, then push it.")
    );
    let hits = store.search("deploy", &TaskFilter::default()).unwrap();
    assert_eq!(hits[0].snippet, None);
}

fn snippet_for(notes: &str) -> Option<String> {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "Deploy", None);
    store
        .update_task(
            id,
            TaskPatch {
                notes_md: Some(notes.into()),
                ..Default::default()
            },
        )
        .unwrap();
    let mut hits = store.search("docker", &TaskFilter::default()).unwrap();
    hits.pop().and_then(|hit| hit.snippet)
}

#[test]
fn search_snippet_marks_only_the_matches_as_bold() {
    for (notes, snippet) in [
        ("**docker** rules", "**docker** rules"),
        ("*docker* rules", "**docker** rules"),
        ("***docker*** rules", "**docker** rules"),
        ("uses a ** b then docker", "uses a b then **docker**"),
        ("**Goal:** ship docker", "Goal: ship **docker**"),
        ("2*3 is docker", "2*3 is **docker**"),
    ] {
        assert_eq!(snippet_for(notes).as_deref(), Some(snippet), "{notes}");
    }
}

#[test]
fn search_snippet_separates_matches_that_only_asterisks_kept_apart() {
    let (mut store, project) = store_with_project();
    for notes in ["docker*compose", "docker**compose"] {
        let id = add(&mut store, &project, "Deploy", None);
        store
            .update_task(
                id,
                TaskPatch {
                    notes_md: Some(notes.into()),
                    ..Default::default()
                },
            )
            .unwrap();
        let hits = store
            .search("docker compose", &TaskFilter::default())
            .unwrap();
        assert_eq!(
            hits.last().unwrap().snippet.as_deref(),
            Some("**docker** **compose**"),
            "{notes}"
        );
        store.delete_task(id).unwrap();
    }
}

#[test]
fn search_ignores_marker_characters_where_nothing_matched() {
    let (mut store, project) = store_with_project();
    let in_notes = add(&mut store, &project, "Odd \u{FDD0} title", None);
    store
        .update_task(
            in_notes,
            TaskPatch {
                notes_md: Some("docker".into()),
                ..Default::default()
            },
        )
        .unwrap();
    let in_title = add(&mut store, &project, "Docker", None);
    store
        .update_task(
            in_title,
            TaskPatch {
                notes_md: Some("odd \u{FDD0} notes ".repeat(50)),
                ..Default::default()
            },
        )
        .unwrap();

    let hits = store.search("docker", &TaskFilter::default()).unwrap();
    assert_eq!(hit_titles(&hits), ["Docker", "Odd \u{FDD0} title"]);
    assert_eq!(hits[0].snippet, None);
}

#[test]
fn search_uses_the_weights_among_title_matches() {
    let (mut store, project) = store_with_project();
    // Both match in the title, but one matches both words there.
    let split = add(&mut store, &project, "docker", None);
    store
        .update_task(
            split,
            TaskPatch {
                notes_md: Some("compose".into()),
                ..Default::default()
            },
        )
        .unwrap();
    add(
        &mut store,
        &project,
        "write the docker compose file for the staging environment",
        None,
    );
    add(&mut store, &project, "unrelated", None);

    assert_eq!(
        hit_titles(
            &store
                .search("docker compose", &TaskFilter::default())
                .unwrap()
        ),
        [
            "write the docker compose file for the staging environment",
            "docker"
        ]
    );
}

#[test]
fn limit_beyond_sqlite_range_returns_everything() {
    let (mut store, project) = store_with_project();
    add(&mut store, &project, "a", None);
    add(&mut store, &project, "b", None);

    let filter = TaskFilter {
        limit: Some(u64::MAX),
        ..Default::default()
    };
    assert_eq!(titles(&store.list_tasks(&filter).unwrap()), ["a", "b"]);
}

#[test]
fn open_task_counts_per_project() {
    let (mut store, project) = store_with_project();
    let a = add(&mut store, &project, "a", None);
    add(&mut store, &project, "b", None);
    let c = add(&mut store, &project, "c", None);
    store.complete_task(a).unwrap();
    store.delete_task(c).unwrap();

    let summary = &store.list_projects(None).unwrap()[0];
    assert_eq!(summary.open_tasks, 1);
}

#[test]
fn overdue_counts_per_project() {
    let (mut store, project) = store_with_project();
    let other = store
        .resolve_project(&git_identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 10, 19).unwrap();
    let before = today.pred_opt().unwrap();
    let after = today.succ_opt().unwrap();
    let late = add(&mut store, &project, "late", Some(before));
    add(&mut store, &project, "today", Some(today));
    add(&mut store, &project, "later", Some(after));
    add(&mut store, &project, "no date", None);
    let done = add(&mut store, &project, "done", Some(before));
    store.complete_task(done).unwrap();
    let gone = add(&mut store, &project, "gone", Some(before));
    store.delete_task(gone).unwrap();
    store
        .add_task(&NewTask {
            project_id: project.id,
            title: "late subtask".into(),
            due_date: Some(before),
            parent_id: Some(late),
            ..Default::default()
        })
        .unwrap();
    add(&mut store, &other, "elsewhere", Some(before));

    let counts = |today| {
        let mut all = store.list_projects(today).unwrap();
        all.sort_by_key(|s| s.project.id != project.id);
        all.iter()
            .map(|s| (s.open_tasks, s.overdue_tasks))
            .collect::<Vec<_>>()
    };
    assert_eq!(counts(Some(today)), [(5, 2), (1, 1)]);
    assert_eq!(counts(None), [(5, 0), (1, 0)]);
}

#[test]
fn projects_are_listed_most_used_first() {
    // Timestamps come from the clock: a short pause keeps each step's distinct.
    let tick = || std::thread::sleep(std::time::Duration::from_millis(5));
    let mut store = Store::open_in_memory().unwrap();
    let mut project = |root: &str| {
        let outcome = store.init_project(&dir_identity(root), MACHINE).unwrap();
        outcome.project
    };
    let (old, new, done_old, done_new) = (
        project("/src/old"),
        project("/src/new"),
        project("/src/done-old"),
        project("/src/done-new"),
    );
    let (beta, alpha, zeta) = (
        project("/src/Beta"),
        project("/src/alpha"),
        project("/src/zeta"),
    );
    let inbox = store.inbox().unwrap();

    let old_task = add(&mut store, &old, "old", None);
    tick();
    add(&mut store, &new, "new", None);
    tick();
    let now = Utc::now();
    let task = add(&mut store, &done_old, "done long ago", None);
    store.complete_task_at(task, now - Days::new(2)).unwrap();
    let task = add(&mut store, &done_new, "done recently", None);
    store.complete_task_at(task, now - Days::new(1)).unwrap();
    // A deleted task is no activity: zeta is as empty as alpha and Beta.
    let task = add(&mut store, &zeta, "gone", None);
    store.delete_task(task).unwrap();

    let order = |store: &Store| -> Vec<ProjectId> {
        store
            .list_projects(None)
            .unwrap()
            .iter()
            .map(|s| s.project.id)
            .collect()
    };
    let expected = |first: &Project, second: &Project| {
        [
            &inbox, first, second, &done_new, &done_old, &alpha, &beta, &zeta,
        ]
        .iter()
        .map(|p| p.id)
        .collect::<Vec<_>>()
    };
    assert_eq!(order(&store), expected(&new, &old));

    // Editing a task is activity: its project moves up.
    tick();
    store
        .update_task(
            old_task,
            TaskPatch {
                title: Some("old, edited".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(order(&store), expected(&old, &new));
}

fn move_to(project: &Project) -> TaskPatch {
    TaskPatch {
        project_id: Some(project.id),
        ..Default::default()
    }
}

#[test]
fn a_task_moves_to_the_end_of_another_project_with_its_subtasks() {
    let (mut store, from) = store_with_project();
    let to = store.inbox().unwrap();
    let existing = add(&mut store, &to, "already there", None);
    let parent = add(&mut store, &from, "parent", None);
    let child = store
        .add_task(&NewTask {
            project_id: from.id,
            parent_id: Some(parent),
            title: "child".into(),
            ..Default::default()
        })
        .unwrap();
    let gone = store
        .add_task(&NewTask {
            project_id: from.id,
            parent_id: Some(parent),
            title: "deleted child".into(),
            ..Default::default()
        })
        .unwrap();
    store.delete_task(gone.id).unwrap();

    let moved = store.update_task(parent, move_to(&to)).unwrap();

    assert_eq!(moved.project_id, to.id);
    assert!(moved.position > store.task(existing).unwrap().position);
    assert_eq!(store.task(child.id).unwrap().project_id, to.id);
    assert_eq!(store.task(child.id).unwrap().parent_id, Some(parent));
    assert_eq!(store.task(gone.id).unwrap().project_id, to.id);
}

#[test]
fn moving_a_task_to_its_own_project_changes_nothing() {
    let (mut store, project) = store_with_project();
    let first = add(&mut store, &project, "first", None);
    add(&mut store, &project, "second", None);
    let position = store.task(first).unwrap().position;

    let same = store.update_task(first, move_to(&project)).unwrap();

    assert_eq!(same.project_id, project.id);
    assert_eq!(same.position, position);
}

#[test]
fn a_subtask_cannot_leave_its_parent() {
    let (mut store, from) = store_with_project();
    let to = store.inbox().unwrap();
    let parent = add(&mut store, &from, "parent", None);
    let child = store
        .add_task(&NewTask {
            project_id: from.id,
            parent_id: Some(parent),
            title: "child".into(),
            ..Default::default()
        })
        .unwrap();

    let err = store.update_task(child.id, move_to(&to)).unwrap_err();

    assert!(matches!(err, Error::Invalid(_)));
    assert_eq!(store.task(child.id).unwrap().project_id, from.id);
}

#[test]
fn a_task_cannot_move_to_a_project_that_does_not_exist() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "stays", None);
    let patch = TaskPatch {
        project_id: Some(ProjectId::now_v7()),
        title: Some("renamed".into()),
        ..Default::default()
    };

    assert!(matches!(
        store.update_task(id, patch),
        Err(Error::NotFound { .. })
    ));
    assert_eq!(store.task(id).unwrap().title, "stays");
}

#[test]
fn deleting_a_project_removes_its_tasks_and_paths_and_nothing_else() {
    let (mut store, project) = store_with_project();
    let other = store
        .resolve_project(&git_identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    let parent = add(&mut store, &project, "findme parent", None);
    let child = store
        .add_task(&NewTask {
            project_id: project.id,
            parent_id: Some(parent),
            title: "findme child".into(),
            ..Default::default()
        })
        .unwrap()
        .id;
    let done = add(&mut store, &project, "findme done", None);
    store.complete_task(done).unwrap();
    let gone = add(&mut store, &project, "findme soft-deleted", None);
    store.delete_task(gone).unwrap();
    let kept = add(&mut store, &other, "findme kept", None);

    store.delete_project(project.id).unwrap();

    assert!(matches!(
        store.project(project.id),
        Err(Error::NotFound { .. })
    ));
    for id in [parent, child, done, gone] {
        assert!(matches!(store.task(id), Err(Error::NotFound { .. })));
    }
    let all = TaskFilter {
        status: StatusFilter::All,
        ..Default::default()
    };
    let hits = store.search("findme", &all).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].task.id, kept);
    let paths = store.project_paths(MACHINE).unwrap();
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].project_id, other.id);
    let projects = store.list_projects(None).unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].project.id, other.id);
}

#[test]
fn a_deleted_project_leaves_its_key_free() {
    let (mut store, project) = store_with_project();
    add(&mut store, &project, "old task", None);

    store.delete_project(project.id).unwrap();

    let again = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    assert_ne!(again.id, project.id);
    assert_eq!(store.list_tasks(&TaskFilter::default()).unwrap(), []);
}

#[test]
fn the_inbox_cannot_be_deleted() {
    let mut store = Store::open_in_memory().unwrap();
    let inbox = store.inbox().unwrap();
    add(&mut store, &inbox, "kept", None);

    assert!(matches!(
        store.delete_project(inbox.id),
        Err(Error::Invalid(_))
    ));
    assert_eq!(store.list_tasks(&TaskFilter::default()).unwrap().len(), 1);
}

#[test]
fn deleting_an_unknown_project_is_not_found() {
    let (mut store, _) = store_with_project();
    assert!(matches!(
        store.delete_project(ProjectId::now_v7()),
        Err(Error::NotFound { .. })
    ));
}

fn open_titles(store: &Store) -> Vec<String> {
    store
        .list_tasks(&TaskFilter::default())
        .unwrap()
        .into_iter()
        .map(|t| t.title)
        .collect()
}

#[test]
fn reorder_places_a_task_between_two_others_and_at_each_end() {
    let (mut store, project) = store_with_project();
    let a = add(&mut store, &project, "a", None);
    let b = add(&mut store, &project, "b", None);
    let c = add(&mut store, &project, "c", None);

    let moved = store.reorder_task(c, Anchor::Before(b)).unwrap();
    assert!(moved.position > store.task(a).unwrap().position);
    assert!(moved.position < store.task(b).unwrap().position);
    assert_eq!(open_titles(&store), ["a", "c", "b"]);

    store.reorder_task(b, Anchor::Before(a)).unwrap();
    assert_eq!(open_titles(&store), ["b", "a", "c"]);
    store.reorder_task(b, Anchor::After(c)).unwrap();
    assert_eq!(open_titles(&store), ["a", "c", "b"]);
    store.reorder_task(a, Anchor::After(b)).unwrap();
    assert_eq!(open_titles(&store), ["c", "b", "a"]);
    // Next to the neighbour it already sits beside changes nothing visible.
    store.reorder_task(b, Anchor::After(c)).unwrap();
    assert_eq!(open_titles(&store), ["c", "b", "a"]);
}

#[test]
fn reorder_goes_directly_next_to_the_neighbour_past_hidden_siblings() {
    let (mut store, project) = store_with_project();
    let a = add(&mut store, &project, "a", None);
    let done = add(&mut store, &project, "done", None);
    let c = add(&mut store, &project, "c", None);
    store.complete_task(done).unwrap();

    store.reorder_task(c, Anchor::After(a)).unwrap();
    assert!(store.task(c).unwrap().position < store.task(done).unwrap().position);
    assert_eq!(open_titles(&store), ["a", "c"]);
}

#[test]
fn reorder_leaves_subtasks_alone() {
    let (mut store, project) = store_with_project();
    let a = add(&mut store, &project, "a", None);
    let b = add(&mut store, &project, "b", None);
    let sub = |store: &mut Store, parent, title: &str| {
        store
            .add_task(&NewTask {
                project_id: project.id,
                parent_id: Some(parent),
                title: title.into(),
                ..Default::default()
            })
            .unwrap()
            .id
    };
    let a1 = sub(&mut store, a, "a1");
    let a2 = sub(&mut store, a, "a2");
    let before = (store.task(a1).unwrap(), store.task(a2).unwrap());

    let children = |store: &Store| -> Vec<String> {
        store
            .list_tasks(&TaskFilter::default())
            .unwrap()
            .into_iter()
            .filter(|t| t.parent_id == Some(a))
            .map(|t| t.title)
            .collect()
    };
    let top = |store: &Store| -> Vec<String> {
        store
            .list_tasks(&TaskFilter::default())
            .unwrap()
            .into_iter()
            .filter(|t| t.parent_id.is_none())
            .map(|t| t.title)
            .collect()
    };
    store.reorder_task(a, Anchor::After(b)).unwrap();
    assert_eq!(top(&store), ["b", "a"]);
    assert_eq!(children(&store), ["a1", "a2"]);
    assert_eq!(store.task(a1).unwrap().position, before.0.position);
    assert_eq!(store.task(a2).unwrap().position, before.1.position);
    assert_eq!(store.task(a1).unwrap().updated_at, before.0.updated_at);

    // Subtasks reorder among themselves.
    store.reorder_task(a2, Anchor::Before(a1)).unwrap();
    assert_eq!(top(&store), ["b", "a"]);
    assert_eq!(children(&store), ["a2", "a1"]);
}

#[test]
fn reorder_renumbers_the_siblings_when_the_gap_runs_out() {
    let (mut store, project) = store_with_project();
    let first = add(&mut store, &project, "first", None);
    let last = add(&mut store, &project, "last", None);
    let mut expected = vec!["first".to_string(), "last".to_string()];
    // Each new task goes right after `first`, halving the gap to `last` every time.
    for n in 0..60 {
        let title = format!("t{n}");
        let id = add(&mut store, &project, &title, None);
        store.reorder_task(id, Anchor::After(first)).unwrap();
        expected.insert(1, title);
        assert_eq!(open_titles(&store), expected, "after {n} moves");
    }
    let tasks = store.list_tasks(&TaskFilter::default()).unwrap();
    assert!(tasks.windows(2).all(|w| w[1].position > w[0].position));
    assert!(store.task(last).unwrap().position < 100.0);
}

fn positions(store: &Store, ids: &[TaskId]) -> Vec<f64> {
    ids.iter()
        .map(|id| store.task(*id).unwrap().position)
        .collect()
}

// Positions are compared with `==` on purpose: f64 `+` and `/` are correctly rounded, so
// a midpoint of these values is exact and the same on every target.
#[test]
fn reorder_between_siblings_takes_the_midpoint_and_renumbers_nothing() {
    let (mut store, project) = store_with_project();
    let a = add(&mut store, &project, "a", None);
    let b = add(&mut store, &project, "b", None);
    let c = add(&mut store, &project, "c", None);
    assert_eq!(positions(&store, &[a, b, c]), [1.0, 2.0, 3.0]);

    // Between two siblings: their midpoint.
    assert_eq!(
        store.reorder_task(c, Anchor::Before(b)).unwrap().position,
        1.5
    );
    assert_eq!(positions(&store, &[a, b]), [1.0, 2.0]);
    // After the last: one past it.
    assert_eq!(
        store.reorder_task(a, Anchor::After(b)).unwrap().position,
        3.0
    );
    assert_eq!(positions(&store, &[c, b]), [1.5, 2.0]);
    // Before the first: one before it.
    assert_eq!(
        store.reorder_task(b, Anchor::Before(c)).unwrap().position,
        0.5
    );
    assert_eq!(positions(&store, &[c, a]), [1.5, 3.0]);
    assert_eq!(open_titles(&store), ["b", "c", "a"]);
}

#[test]
fn reorder_renumbers_only_once_the_gap_is_below_the_minimum() {
    let (mut store, project) = store_with_project();
    let first = add(&mut store, &project, "first", None);
    add(&mut store, &project, "last", None);
    // Each new task goes right after `first`, so move n halves a gap of 2^-n: the moved task
    // lands at 1 + 2^-(n + 1). 2^-19 is still above the store's minimum gap of 1e-6, but
    // 2^-20 is below it, so move 20 renumbers the siblings 1, 2, 3… in list order.
    for n in 0..=20 {
        let id = add(&mut store, &project, &format!("t{n}"), None);
        let others = |store: &Store| -> Vec<(TaskId, f64)> {
            store
                .list_tasks(&TaskFilter::default())
                .unwrap()
                .into_iter()
                .filter(|t| t.id != id)
                .map(|t| (t.id, t.position))
                .collect()
        };
        let before = others(&store);
        let moved = store.reorder_task(id, Anchor::After(first)).unwrap();
        if n < 20 {
            assert_eq!(moved.position, 1.0 + 0.5f64.powi(n + 1), "move {n}");
            assert_eq!(others(&store), before, "move {n} renumbered the others");
        } else {
            assert_eq!(moved.position, 2.0);
            let tasks = store.list_tasks(&TaskFilter::default()).unwrap();
            let expected: Vec<f64> = (1..=u32::try_from(tasks.len()).unwrap())
                .map(f64::from)
                .collect();
            let positions: Vec<f64> = tasks.iter().map(|t| t.position).collect();
            assert_eq!(positions, expected);
        }
    }
}

#[test]
fn reorder_only_touches_the_updated_at_of_the_moved_task() {
    let (mut store, project) = store_with_project();
    let a = add(&mut store, &project, "a", None);
    let b = add(&mut store, &project, "b", None);
    let before = store.task(a).unwrap().updated_at;
    let moved = store.reorder_task(b, Anchor::Before(a)).unwrap();
    assert!(moved.updated_at > before);
    assert_eq!(store.task(a).unwrap().updated_at, before);
}

#[test]
fn reorder_rejects_what_is_not_a_sibling() {
    let (mut store, project) = store_with_project();
    let other = store
        .resolve_project(&git_identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    let a = add(&mut store, &project, "a", None);
    let b = add(&mut store, &project, "b", None);
    let elsewhere = add(&mut store, &other, "elsewhere", None);
    let child = store
        .add_task(&NewTask {
            project_id: project.id,
            parent_id: Some(a),
            title: "child".into(),
            ..Default::default()
        })
        .unwrap()
        .id;
    let gone = add(&mut store, &project, "gone", None);
    store.delete_task(gone).unwrap();

    for anchor in [
        Anchor::After(elsewhere),
        Anchor::Before(child),
        Anchor::After(a),
    ] {
        assert!(matches!(
            store.reorder_task(a, anchor),
            Err(Error::Invalid(_))
        ));
    }
    assert!(matches!(
        store.reorder_task(child, Anchor::After(b)),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        store.reorder_task(a, Anchor::After(gone)),
        Err(Error::NotFound { .. })
    ));
    assert!(matches!(
        store.reorder_task(gone, Anchor::After(a)),
        Err(Error::NotFound { .. })
    ));
}

fn new_project(id: ProjectId, name: &str) -> CreateProject {
    CreateProject {
        id,
        name: name.into(),
    }
}

#[test]
fn a_project_is_created_from_a_name_and_once_per_id() {
    let mut store = Store::open_in_memory().unwrap();
    let user = store.ensure_admin().unwrap();
    let id = ProjectId::now_v7();

    let (list, created) = store
        .create_project_for(user, &new_project(id, "  Groceries  "))
        .unwrap();
    assert!(created);
    assert_eq!((list.id, list.name.as_str()), (id, "Groceries"));
    assert_eq!(list.kind, ProjectKind::Dir);
    assert_eq!(list.key, format!("project:{id}"));
    assert_eq!(store.check_access(user, id).unwrap(), Role::Owner);
    let paths = store.project_paths(MACHINE).unwrap();
    assert!(paths.iter().all(|path| path.project_id != id));

    // Repeating it changes nothing, whatever the name says.
    for name in ["Other", "  "] {
        let (again, created) = store
            .create_project_for(user, &new_project(id, name))
            .unwrap();
        assert!(!created);
        assert_eq!(again, list);
    }

    // Names can be repeated.
    let (other, created) = store
        .create_project_for(user, &new_project(ProjectId::now_v7(), "Groceries"))
        .unwrap();
    assert!(created);
    assert_ne!(other.id, id);
}

#[test]
fn the_id_of_a_deleted_project_with_events_in_the_log_is_not_given_out_again() {
    let mut store = Store::open_in_memory().unwrap();
    let user = store.ensure_admin().unwrap();
    let id = ProjectId::now_v7();
    store
        .create_project_for(user, &new_project(id, "Groceries"))
        .unwrap();
    store.delete_project(id).unwrap();
    store.log_events(&[Event::ProjectDeleted { id }]).unwrap();

    // Not for who owned it either, and not for anyone else.
    for who in [user, Uuid::now_v7()] {
        let again = store.create_project_for(who, &new_project(id, "Again"));
        assert!(matches!(again, Err(Error::NotFound { .. })), "{again:?}");
    }
    assert!(store.project(id).is_err());
}

#[test]
fn the_id_of_a_deleted_project_with_notes_written_in_it_is_not_given_out_again() {
    let mut store = Store::open_in_memory().unwrap();
    let user = store.ensure_admin().unwrap();
    let id = ProjectId::now_v7();
    store
        .create_project_for(user, &new_project(id, "Groceries"))
        .unwrap();
    let inbox = store.inbox().unwrap();
    let task = store
        .add_task(&NewTask {
            project_id: id,
            title: "milk".into(),
            notes_md: "before".into(),
            ..NewTask::default()
        })
        .unwrap();
    for patch in [
        TaskPatch {
            notes_md: Some("after".into()),
            ..TaskPatch::default()
        },
        TaskPatch {
            project_id: Some(inbox.id),
            ..TaskPatch::default()
        },
    ] {
        store.update_task(task.id, patch).unwrap();
    }
    // Nothing is in the log, as once it is pruned.
    store.delete_project(id).unwrap();

    let again = store.create_project_for(user, &new_project(id, "Again"));
    assert!(matches!(again, Err(Error::NotFound { .. })), "{again:?}");
}

#[test]
fn a_project_is_not_created_with_what_cannot_be_used() {
    let mut store = Store::open_in_memory().unwrap();
    let user = store.ensure_admin().unwrap();
    let taken = ProjectId::now_v7();
    store
        .create_project_for(user, &new_project(taken, "Mine"))
        .unwrap();
    let projects = store.list_projects(None).unwrap().len();

    let stranger = store.create_project_for(Uuid::now_v7(), &new_project(taken, "Theirs"));
    assert!(
        matches!(stranger, Err(Error::NotFound { .. })),
        "{stranger:?}"
    );

    let v4: ProjectId = "9f1c2b3a-4d5e-4f60-8a7b-1c2d3e4f5a6b".parse().unwrap();
    let err = store.create_project_for(user, &new_project(v4, "Old id"));
    assert!(
        matches!(err, Err(Error::Rejected(Rejection::InvalidId { .. }))),
        "{err:?}"
    );

    let too_long = "a".repeat(MAX_PROJECT_NAME_CHARS + 1);
    for name in ["", "   ", too_long.as_str()] {
        let err = store.create_project_for(user, &new_project(ProjectId::now_v7(), name));
        assert!(matches!(err, Err(Error::Invalid(_))), "{name:?}");
    }
    let err = store.create_project_for(user, &new_project(ProjectId::now_v7(), "two\nlines"));
    assert!(
        matches!(err, Err(Error::ControlCharacter { .. })),
        "{err:?}"
    );
    assert_eq!(store.list_projects(None).unwrap().len(), projects);
}

#[test]
fn renaming_a_project_changes_only_its_name_and_lasts() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;

    let renamed = store.rename_project(project.id, "  Journal  ").unwrap();
    assert_eq!(renamed.id, project.id);
    assert_eq!(renamed.key, project.key);
    assert_eq!(renamed.name, "Journal");
    assert!(renamed.updated_at > project.updated_at);

    let resolved = store
        .resolve_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    assert_eq!(resolved.name, "Journal");

    // Moving keeps a name that no longer comes from the path.
    let moved = store
        .move_project(project.id, MACHINE, "/docs/notes", "/areas/notes")
        .unwrap();
    assert_eq!(moved.name, "Journal");
}

#[test]
fn a_repo_that_gains_a_remote_keeps_its_new_name() {
    let mut store = Store::open_in_memory().unwrap();
    let local = ProjectIdentity {
        aliases: Vec::new(),
        key: "/code/app".into(),
        name: "app".into(),
        kind: ProjectKind::Git,
        root: "/code/app".into(),
    };
    let project = store.resolve_project(&local, MACHINE).unwrap();
    store.rename_project(project.id, "My app").unwrap();

    let remote = ProjectIdentity {
        aliases: Vec::new(),
        key: "example.com/me/app".into(),
        ..local
    };
    let resolved = store.resolve_project(&remote, MACHINE).unwrap();
    assert_eq!(resolved.id, project.id);
    assert_eq!(resolved.key, "example.com/me/app");
    assert_eq!(resolved.name, "My app");
}

#[test]
fn two_projects_can_share_a_name() {
    let mut store = Store::open_in_memory().unwrap();
    let one = store
        .init_project(&dir_identity("/a/one"), MACHINE)
        .unwrap()
        .project;
    let two = store
        .init_project(&dir_identity("/a/two"), MACHINE)
        .unwrap()
        .project;
    store.rename_project(one.id, "same").unwrap();
    assert_eq!(store.rename_project(two.id, "same").unwrap().name, "same");
}

#[test]
fn renaming_refuses_the_inbox_and_bad_names() {
    let mut store = Store::open_in_memory().unwrap();
    let inbox = store.inbox().unwrap();
    assert!(matches!(
        store.rename_project(inbox.id, "Other"),
        Err(Error::Invalid(_))
    ));

    let project = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    let longest = "a".repeat(MAX_PROJECT_NAME_CHARS);
    assert_eq!(
        store.rename_project(project.id, &longest).unwrap().name,
        longest
    );
    for name in [
        "",
        "   ",
        &"a".repeat(MAX_PROJECT_NAME_CHARS + 1),
        // Project names do not share the longer limit of task titles.
        &"a".repeat(MAX_TITLE_CHARS),
    ] {
        assert!(
            matches!(
                store.rename_project(project.id, name),
                Err(Error::Invalid(_))
            ),
            "{name:?}"
        );
    }
    for name in ["two\nlines", "a\tb", "a\u{1b}[2Jb", "evil\u{202e}txt.exe"] {
        assert!(
            matches!(
                store.rename_project(project.id, name),
                Err(Error::ControlCharacter {
                    field: TextField::ProjectName,
                    ..
                })
            ),
            "{name:?}"
        );
    }
    assert_eq!(store.project(project.id).unwrap().name, longest);

    assert!(matches!(
        store.rename_project(ProjectId::now_v7(), "x"),
        Err(Error::NotFound { .. })
    ));
}

#[test]
fn a_long_directory_name_is_cut_on_resolve_and_init() {
    let mut store = Store::open_in_memory().unwrap();
    // 200 characters, with a two-byte `ñ` as the 180th.
    let long = format!("{}ñ{}", "a".repeat(179), "b".repeat(20));
    let cut: String = long.chars().take(MAX_PROJECT_NAME_CHARS).collect();
    assert!(cut.ends_with('ñ'));

    let repo = git_identity("forgejo/xleon/long", &format!("/src/{long}"));
    let project = store.resolve_project(&repo, MACHINE).unwrap();
    assert_eq!(project.name, cut);
    let dir = dir_identity(&format!("/docs/{long}"));
    let project = store.init_project(&dir, MACHINE).unwrap().project;
    assert_eq!(project.name, cut);

    // The cut leaves no space at the end.
    let spaced = format!("{} {}", "a".repeat(179), "b".repeat(20));
    let project = store
        .init_project(&dir_identity(&format!("/notes/{spaced}")), MACHINE)
        .unwrap()
        .project;
    assert_eq!(project.name, "a".repeat(179));

    // A control character within the kept part is still refused.
    let evil = format!("a\u{1b}{}", "a".repeat(200));
    let result = store.init_project(&dir_identity(&format!("/tmp/{evil}")), MACHINE);
    assert_eq!(refused(result, TextField::ProjectName), '\u{1b}');
}

#[test]
fn moving_to_a_long_directory_name_cuts_the_name() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;
    let long = "a".repeat(200);
    let moved = store
        .move_project(project.id, MACHINE, "/docs/notes", &format!("/docs/{long}"))
        .unwrap();
    assert_eq!(moved.name.chars().count(), MAX_PROJECT_NAME_CHARS);
    assert_eq!(moved.key, format!("/docs/{long}"));
}

#[test]
fn a_cut_name_keeps_following_its_directory_on_a_move() {
    let mut store = Store::open_in_memory().unwrap();
    let long = "a".repeat(200);
    let from = format!("/docs/{long}");
    let project = store
        .init_project(&dir_identity(&from), MACHINE)
        .unwrap()
        .project;
    assert_eq!(project.name.chars().count(), MAX_PROJECT_NAME_CHARS);
    let moved = store
        .move_project(project.id, MACHINE, &from, "/docs/short")
        .unwrap();
    assert_eq!(moved.name, "short");
}

// ---- Control characters ----

/// The character a `ControlCharacter` error is about; panics if it is not one for `field`.
fn refused(result: Result<impl std::fmt::Debug, Error>, field: TextField) -> char {
    match result {
        Err(Error::ControlCharacter { field: f, found }) if f == field => found,
        other => panic!("expected a control character in the {field:?}, got {other:?}"),
    }
}

#[test]
fn titles_refuse_control_characters_and_bidi_controls() {
    let (mut store, project) = store_with_project();
    let new = |title: &str| NewTask {
        project_id: project.id,
        title: title.into(),
        ..Default::default()
    };
    for (title, found) in [
        ("x\u{1b}]0;pwned\u{7}y", '\u{1b}'),
        ("ring\u{7}", '\u{7}'),
        ("del\u{7f}ete", '\u{7f}'),
        ("next\u{85}line", '\u{85}'),
        ("two\nlines", '\n'),
        ("a\tb", '\t'),
        ("a\rb", '\r'),
        ("evil\u{202e}txt.exe", '\u{202e}'),
        ("isolated \u{2066}text", '\u{2066}'),
    ] {
        assert_eq!(
            refused(store.add_task(&new(title)), TextField::Title),
            found,
            "{title:?}"
        );
    }
    assert_eq!(store.list_tasks(&TaskFilter::default()).unwrap(), []);

    // Wide, emoji and right-to-left text, the bidi marks, and line breaks around the
    // title, which are trimmed, all go in.
    for title in [
        "项目 計画",
        "ship it 🚀",
        "עברית \u{200f}mark\u{200e}",
        "\ttrimmed\n",
    ] {
        store.add_task(&new(title)).unwrap();
    }
    let tasks = store.list_tasks(&TaskFilter::default()).unwrap();
    assert_eq!(
        titles(&tasks),
        [
            "项目 計画",
            "ship it 🚀",
            "עברית \u{200f}mark\u{200e}",
            "trimmed"
        ]
    );

    let id = tasks[0].id;
    let patch = TaskPatch {
        title: Some("renamed \u{1b}[31m".into()),
        ..Default::default()
    };
    assert_eq!(
        refused(store.update_task(id, patch), TextField::Title),
        '\u{1b}'
    );
    assert_eq!(store.task(id).unwrap().title, "项目 計画");
}

#[test]
fn notes_keep_line_breaks_and_tabs_and_refuse_other_control_characters() {
    let (mut store, project) = store_with_project();
    let new = |notes: &str| NewTask {
        project_id: project.id,
        title: "t".into(),
        notes_md: notes.into(),
        ..Default::default()
    };
    let task = store.add_task(&new("- one\n\t- two\n")).unwrap();
    assert_eq!(task.notes_md, "- one\n\t- two\n");
    // Bidi controls stay allowed in notes, for right-to-left writing.
    let rtl = store.add_task(&new("\u{2067}עברית\u{2069}")).unwrap();
    assert_eq!(rtl.notes_md, "\u{2067}עברית\u{2069}");

    for (notes, found) in [
        ("a \u{1b}[2J b", '\u{1b}'),
        ("bell\u{7}", '\u{7}'),
        ("\u{0}", '\0'),
        ("c1 \u{9b}", '\u{9b}'),
    ] {
        assert_eq!(
            refused(store.add_task(&new(notes)), TextField::Notes),
            found,
            "{notes:?}"
        );
        let patch = TaskPatch {
            notes_md: Some(notes.into()),
            ..Default::default()
        };
        assert_eq!(
            refused(store.update_task(task.id, patch), TextField::Notes),
            found,
            "{notes:?}"
        );
    }
    assert_eq!(store.task(task.id).unwrap().notes_md, "- one\n\t- two\n");
}

#[test]
fn notes_store_crlf_and_a_lone_cr_as_line_breaks() {
    let (mut store, project) = store_with_project();
    let task = store
        .add_task(&NewTask {
            project_id: project.id,
            title: "copied".into(),
            notes_md: "from an issue\r\nwith CRLF\rand a lone CR\r\n".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(task.notes_md, "from an issue\nwith CRLF\nand a lone CR\n");

    let patch = TaskPatch {
        notes_md: Some("one\r\ntwo".into()),
        ..Default::default()
    };
    assert_eq!(
        store.update_task(task.id, patch).unwrap().notes_md,
        "one\ntwo"
    );
}

#[test]
fn a_project_whose_name_has_control_characters_is_not_created() {
    let mut store = Store::open_in_memory().unwrap();
    let repo = git_identity("forgejo/xleon/evil", "/src/ev\u{1b}]0;x\u{7}il");
    assert_eq!(
        refused(
            store.resolve_project(&repo, MACHINE),
            TextField::ProjectName
        ),
        '\u{1b}'
    );
    let dir = dir_identity("/docs/no\u{202e}tes");
    assert_eq!(
        refused(store.init_project(&dir, MACHINE), TextField::ProjectName),
        '\u{202e}'
    );
    assert_eq!(store.list_projects(None).unwrap(), []);
    assert_eq!(store.project_paths(MACHINE).unwrap(), []);
}

#[test]
fn a_project_does_not_take_a_name_with_control_characters_from_its_new_directory() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap()
        .project;

    let result = store.move_project(project.id, MACHINE, "/docs/notes", "/docs/no\u{1b}tes");
    assert_eq!(refused(result, TextField::ProjectName), '\u{1b}');
    let unchanged = store.project(project.id).unwrap();
    assert_eq!(
        (unchanged.key.as_str(), unchanged.name.as_str()),
        ("/docs/notes", "notes")
    );
    assert_eq!(store.project_paths(MACHINE).unwrap()[0].path, "/docs/notes");

    // A renamed project keeps its name, so the directory's does not matter.
    store.rename_project(project.id, "Journal").unwrap();
    let moved = store
        .move_project(project.id, MACHINE, "/docs/notes", "/docs/no\u{1b}tes")
        .unwrap();
    assert_eq!(moved.name, "Journal");
}

// ---- Purge of deleted tasks ----

/// Lets the clock move on, so two timestamps taken around it differ.
fn tick() {
    std::thread::sleep(std::time::Duration::from_millis(5));
}

fn file_store(dir: &std::path::Path) -> (Store, Project) {
    let mut store = Store::open(dir.join("nudo.db")).unwrap();
    let project = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    (store, project)
}

#[test]
fn purge_removes_only_tasks_deleted_before_the_cutoff() {
    let (mut store, project) = store_with_project();
    let old = add(&mut store, &project, "old", None);
    let recent = add(&mut store, &project, "recent", None);
    let open = add(&mut store, &project, "open", None);
    let done = add(&mut store, &project, "done", None);
    store.complete_task(done).unwrap();
    store.delete_task(old).unwrap();
    tick();
    let cutoff = Utc::now();
    tick();
    store.delete_task(recent).unwrap();

    assert_eq!(store.purge_deleted_tasks(cutoff).unwrap(), 1);
    assert!(matches!(store.task(old), Err(Error::NotFound { .. })));
    assert!(store.task(recent).unwrap().deleted_at.is_some());
    assert!(store.task(open).unwrap().deleted_at.is_none());
    assert!(store.task(done).unwrap().completed_at.is_some());
    // Nothing else was deleted before the cutoff.
    assert_eq!(store.purge_deleted_tasks(cutoff).unwrap(), 0);
}

#[test]
fn purge_removes_a_deleted_parent_with_its_subtasks() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let first = add_subtask(&mut store, &project, parent, "first");
    let second = add_subtask(&mut store, &project, parent, "second");
    store.delete_task(parent).unwrap();

    let purged = store
        .purge_deleted_tasks(Utc::now() + TimeDelta::seconds(1))
        .unwrap();
    assert_eq!(purged, 3);
    for id in [parent, first, second] {
        assert!(matches!(store.task(id), Err(Error::NotFound { .. })));
    }
}

#[test]
fn purge_removes_a_deleted_subtask_and_keeps_its_live_parent() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let child = add_subtask(&mut store, &project, parent, "child");
    store.delete_task(child).unwrap();

    let purged = store
        .purge_deleted_tasks(Utc::now() + TimeDelta::seconds(1))
        .unwrap();
    assert_eq!(purged, 1);
    assert!(matches!(store.task(child), Err(Error::NotFound { .. })));
    assert!(store.task(parent).unwrap().deleted_at.is_none());
}

#[test]
fn purged_tasks_leave_the_search_index() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (mut store, project) = file_store(tmp.path());
    let gone = add(&mut store, &project, "purgeable chore", None);
    store.delete_task(gone).unwrap();
    store
        .purge_deleted_tasks(Utc::now() + TimeDelta::seconds(1))
        .unwrap();

    let all = TaskFilter {
        status: StatusFilter::All,
        ..Default::default()
    };
    assert_eq!(store.search("purgeable", &all).unwrap(), []);
    let again = add(&mut store, &project, "purgeable chore", None);
    let hits = store.search("purgeable", &all).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].task.id, again);
    // A snapshot checks the search index and rebuilds it if it is unsound.
    let snapshot = store.snapshot(&tmp.path().join("backups")).unwrap();
    assert!(!snapshot.search_index_rebuilt);
}

#[test]
fn vacuum_after_a_purge_shrinks_the_file() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (mut store, project) = file_store(tmp.path());
    let path = tmp.path().join("nudo.db");
    for i in 0..200 {
        let id = store
            .add_task(&NewTask {
                project_id: project.id,
                title: format!("task {i}"),
                notes_md: "x".repeat(4000),
                ..Default::default()
            })
            .unwrap()
            .id;
        store.delete_task(id).unwrap();
    }
    store.vacuum().unwrap();
    let before = std::fs::metadata(&path).unwrap().len();

    let purged = store
        .purge_deleted_tasks(Utc::now() + TimeDelta::seconds(1))
        .unwrap();
    assert_eq!(purged, 200);
    store.vacuum().unwrap();
    let after = std::fs::metadata(&path).unwrap().len();
    assert!(after < before, "{after} >= {before}");
}

#[test]
fn vacuum_works_on_an_in_memory_store() {
    let (store, _) = store_with_project();
    store.vacuum().unwrap();
}

fn new_with_id(project: &Project, id: Uuid, title: &str) -> NewTask {
    NewTask {
        id: Some(TaskId::from_uuid(id)),
        project_id: project.id,
        title: title.into(),
        ..Default::default()
    }
}

#[test]
fn a_task_is_created_with_the_id_the_client_chose() {
    let (mut store, project) = store_with_project();
    let id = Uuid::now_v7();
    let added = store
        .create_task(&new_with_id(&project, id, "mine"))
        .unwrap();
    assert!(added.created);
    assert_eq!(added.task.id.as_uuid(), id);
}

#[test]
fn repeating_a_chosen_id_returns_the_original_without_a_second_row() {
    let (mut store, project) = store_with_project();
    let id = Uuid::now_v7();
    store
        .create_task(&new_with_id(&project, id, "first"))
        .unwrap();
    let again = store
        .create_task(&new_with_id(&project, id, "another title"))
        .unwrap();
    assert!(!again.created);
    assert_eq!(again.task.title, "first");
    assert_eq!(store.list_tasks(&TaskFilter::default()).unwrap().len(), 1);
}

#[test]
fn repeating_the_id_of_a_deleted_task_returns_it_with_its_deleted_at() {
    let (mut store, project) = store_with_project();
    let id = Uuid::now_v7();
    store
        .create_task(&new_with_id(&project, id, "gone"))
        .unwrap();
    store.delete_task(TaskId::from_uuid(id)).unwrap();
    let again = store
        .create_task(&new_with_id(&project, id, "gone"))
        .unwrap();
    assert!(!again.created);
    assert!(again.task.deleted_at.is_some());
}

#[test]
fn a_repeated_id_is_looked_up_before_anything_is_validated() {
    let (mut store, project) = store_with_project();
    let id = Uuid::now_v7();
    store.create_task(&new_with_id(&project, id, "ok")).unwrap();
    let mut invalid = new_with_id(&project, id, "");
    invalid.project_id = ProjectId::now_v7();
    let again = store.create_task(&invalid).unwrap();
    assert!(!again.created);
    assert_eq!(again.task.title, "ok");
}

#[test]
fn an_id_that_is_not_a_uuid_v7_is_invalid() {
    let (mut store, project) = store_with_project();
    for id in [
        Uuid::from_u128(0x6f1c_2a3b_4d5e_4f60_8a7b_9c0d_1e2f_3a4b),
        Uuid::nil(),
    ] {
        let err = store
            .create_task(&new_with_id(&project, id, "t"))
            .unwrap_err();
        assert!(
            matches!(err, Error::Rejected(Rejection::InvalidId { .. })),
            "{err:?}"
        );
    }
    assert_eq!(store.list_tasks(&TaskFilter::default()).unwrap().len(), 0);
}

#[test]
fn a_remote_that_changes_at_the_same_path_leaves_the_old_key_as_an_alias() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .resolve_project(&git_identity("forgejo/xleon/old", "/src/foo"), MACHINE)
        .unwrap();

    let renamed = store
        .resolve_project(&git_identity("github.com/xleon/new", "/src/foo"), MACHINE)
        .unwrap();
    assert_eq!(renamed.id, project.id);
    assert_eq!(renamed.key, "github.com/xleon/new");
    // A clone that still has the old remote, on another machine, finds the same project.
    let clone = store
        .resolve_project(&git_identity("forgejo/xleon/old", "/home/x/old"), "server")
        .unwrap();
    assert_eq!(clone.id, project.id);
    assert_eq!(store.list_projects(None).unwrap().len(), 1);
}

#[test]
fn an_old_and_a_new_client_find_one_project_for_a_known_forge_remote() {
    const NEW: &str = "dev.azure.com/acme/app/mobile";
    const OLD: &str = "ssh.dev.azure.com/v3/acme/app/mobile";

    // An old client creates the project; a new one finds it through the old key, without
    // rekeying it.
    let mut store = Store::open_in_memory().unwrap();
    let old = store
        .resolve_project(&git_identity(OLD, "/src/mobile"), MACHINE)
        .unwrap();
    let new = store
        .resolve_project(
            &with_aliases(git_identity(NEW, "/home/x/mobile"), &[OLD]),
            "server",
        )
        .unwrap();
    assert_eq!(new.id, old.id);
    assert_eq!(new.key, OLD);
    assert_eq!(store.list_projects(None).unwrap().len(), 1);

    // A new client creates it; an old one finds it through the old key it stored.
    let mut store = Store::open_in_memory().unwrap();
    let new = store
        .resolve_project(
            &with_aliases(git_identity(NEW, "/src/mobile"), &[OLD]),
            MACHINE,
        )
        .unwrap();
    assert_eq!(new.key, NEW);
    let old = store
        .resolve_project(&git_identity(OLD, "/home/x/mobile"), "server")
        .unwrap();
    assert_eq!(old.id, new.id);
    assert_eq!(store.list_projects(None).unwrap().len(), 1);
}

#[test]
fn a_path_key_is_not_kept_when_the_repo_gains_a_remote() {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .resolve_project(&git_identity("/src/foo", "/src/foo"), MACHINE)
        .unwrap();
    store
        .resolve_project(&git_identity("forgejo/x/foo", "/src/foo"), MACHINE)
        .unwrap();
    // The old path is free for another repo: nothing remembers it.
    let other = store
        .resolve_project(&git_identity("/src/foo", "/src/foo"), "server")
        .unwrap();
    assert_ne!(other.id, project.id);
}

fn rekeyed_setup() -> (Store, Project) {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .resolve_project(&git_identity("forgejo/xleon/old", "/src/old"), MACHINE)
        .unwrap();
    (store, project)
}

#[test]
fn rekey_takes_the_new_key_keeps_the_old_one_and_follows_the_name() {
    let (mut store, project) = rekeyed_setup();
    assert_eq!(project.name, "old");
    let new = git_identity("github.com/xleon/new", "/src/new");

    let rekeyed = store
        .rekey_project(project.id, &new, MACHINE, Some("/src/old"))
        .unwrap();
    assert_eq!(rekeyed.id, project.id);
    assert_eq!(rekeyed.key, "github.com/xleon/new");
    assert_eq!(rekeyed.name, "new");
    let paths = store.project_paths(MACHINE).unwrap();
    assert_eq!(
        paths
            .iter()
            .map(|p| (p.project_id, p.path.as_str()))
            .collect::<Vec<_>>(),
        [(project.id, "/src/new")]
    );
    // The new directory, and a clone with the old remote, both find it.
    assert_eq!(
        store.resolve_project(&new, "server").unwrap().id,
        project.id
    );
    let old = git_identity("forgejo/xleon/old", "/home/x/old");
    assert_eq!(
        store.resolve_project(&old, "server").unwrap().id,
        project.id
    );
    assert_eq!(store.list_projects(None).unwrap().len(), 1);
}

#[test]
fn rekey_without_from_keeps_every_path_and_a_name_not_derived_from_the_key() {
    let (mut store, project) = rekeyed_setup();
    store.rename_project(project.id, "Mine").unwrap();
    let new = with_aliases(
        git_identity("github.com/xleon/new", "/src/new"),
        &["host/srv/new"],
    );

    let rekeyed = store
        .rekey_project(project.id, &new, MACHINE, None)
        .unwrap();
    assert_eq!(rekeyed.name, "Mine");
    let paths: Vec<String> = store
        .project_paths(MACHINE)
        .unwrap()
        .into_iter()
        .map(|p| p.path)
        .collect();
    assert_eq!(paths, ["/src/new", "/src/old"]);
    let by_alias = git_identity("host/srv/new", "/elsewhere/new");
    assert_eq!(
        store.resolve_project(&by_alias, "server").unwrap().id,
        project.id
    );
}

#[test]
fn rekey_is_refused_when_a_key_or_the_path_belongs_to_another_project() {
    let (mut store, project) = rekeyed_setup();
    let other = store
        .resolve_project(&git_identity("github.com/xleon/new", "/src/other"), MACHINE)
        .unwrap();
    let before = store.list_projects(None).unwrap();

    let taken = git_identity("github.com/xleon/new", "/src/new");
    let result = store.rekey_project(project.id, &taken, MACHINE, None);
    assert!(
        matches!(&result, Err(Error::ProjectExists { name, .. }) if *name == other.name),
        "{result:?}"
    );

    // An alias that another project has counts too.
    let aliased = with_aliases(
        git_identity("github.com/xleon/fresh", "/src/new"),
        &["github.com/xleon/new"],
    );
    let result = store.rekey_project(project.id, &aliased, MACHINE, None);
    assert!(
        matches!(result, Err(Error::ProjectExists { .. })),
        "{result:?}"
    );

    let there = git_identity("github.com/xleon/fresh", "/src/other");
    let result = store.rekey_project(project.id, &there, MACHINE, None);
    assert!(matches!(result, Err(Error::PathTaken { .. })), "{result:?}");
    assert_eq!(store.project(project.id).unwrap().key, "forgejo/xleon/old");
    assert_eq!(store.list_projects(None).unwrap().len(), before.len());
}

#[test]
fn rekey_refuses_a_path_that_is_not_the_projects_and_changes_nothing() {
    let (mut store, project) = rekeyed_setup();
    let new = git_identity("github.com/xleon/new", "/src/new");

    let result = store.rekey_project(project.id, &new, MACHINE, Some("/src/ghost"));
    assert!(matches!(result, Err(Error::NotFound { .. })), "{result:?}");
    assert_eq!(store.project(project.id).unwrap().key, "forgejo/xleon/old");
    assert_eq!(store.project_paths(MACHINE).unwrap().len(), 1);
}

#[test]
fn rekey_refuses_the_inbox_directory_projects_and_non_repos() {
    let (mut store, project) = rekeyed_setup();
    let new = git_identity("github.com/xleon/new", "/src/new");
    let inbox = store.inbox().unwrap();
    assert!(matches!(
        store.rekey_project(inbox.id, &new, MACHINE, None),
        Err(Error::Invalid(_))
    ));
    let docs = store
        .init_project(&dir_identity("/docs/notes"), MACHINE)
        .unwrap();
    assert!(matches!(
        store.rekey_project(docs.project.id, &new, MACHINE, None),
        Err(Error::Invalid(_))
    ));
    let not_a_repo = dir_identity("/docs/other");
    assert!(matches!(
        store.rekey_project(project.id, &not_a_repo, MACHINE, None),
        Err(Error::Invalid(_))
    ));
    let to_inbox = git_identity("inbox", "/src/new");
    assert!(matches!(
        store.rekey_project(project.id, &to_inbox, MACHINE, None),
        Err(Error::Invalid(_))
    ));
}

#[test]
fn rekey_to_a_key_the_project_already_has_is_refused() {
    let (mut store, project) = rekeyed_setup();
    let same = git_identity("forgejo/xleon/old", "/other/old");

    let result = store.rekey_project(project.id, &same, MACHINE, None);
    assert!(
        matches!(result, Err(Error::ProjectExists { .. })),
        "{result:?}"
    );
    assert_eq!(store.project_paths(MACHINE).unwrap().len(), 1);
}

fn in_stage(store: &mut Store, id: TaskId, stage: StageId) {
    store
        .update_task(
            id,
            TaskPatch {
                stage: Some(Some(stage)),
                ..Default::default()
            },
        )
        .unwrap();
}

#[test]
fn completing_keeps_the_stage_in_completed_from_and_reopening_clears_it() {
    let (mut store, project) = store_with_factory();
    let id = add(&mut store, &project, "t", None);
    assert_eq!(store.task(id).unwrap().completed_from, None);

    in_stage(&mut store, id, StageId::ON_REVIEW);
    let done = store.complete_task(id).unwrap();
    assert_eq!(done.stage, None);
    assert_eq!(done.completed_from, Some(StageId::ON_REVIEW));
    // Completing again keeps it, though the stage is already gone.
    let again = store.complete_task(id).unwrap();
    assert_eq!(again.completed_from, Some(StageId::ON_REVIEW));
    // So does replacing the completion time.
    let moved = store
        .complete_task_at(id, Utc::now() - TimeDelta::hours(1))
        .unwrap();
    assert_eq!(moved.completed_from, Some(StageId::ON_REVIEW));

    let reopened = store.uncomplete_task(id).unwrap();
    assert_eq!(reopened.completed_from, None);
    assert_eq!(reopened.stage, None);
}

#[test]
fn complete_task_at_keeps_the_stage_of_an_open_task_and_a_task_without_one_has_none() {
    let (mut store, project) = store_with_factory();
    let staged = add(&mut store, &project, "a", None);
    in_stage(&mut store, staged, StageId::IN_PROGRESS);
    let done = store
        .complete_task_at(staged, Utc::now() - TimeDelta::hours(1))
        .unwrap();
    assert_eq!(done.completed_from, Some(StageId::IN_PROGRESS));

    let plain = add(&mut store, &project, "b", None);
    assert_eq!(store.complete_task(plain).unwrap().completed_from, None);
}

#[test]
fn search_still_returns_the_snippet_with_completed_from_in_the_task() {
    let (mut store, project) = store_with_factory();
    let id = add(&mut store, &project, "Deploy", None);
    store
        .update_task(
            id,
            TaskPatch {
                notes_md: Some("Push the Docker image.".into()),
                ..Default::default()
            },
        )
        .unwrap();
    in_stage(&mut store, id, StageId::ON_REVIEW);
    store.complete_task(id).unwrap();
    let all = TaskFilter {
        status: StatusFilter::All,
        ..Default::default()
    };
    let hits = store.search("docker", &all).unwrap();
    assert_eq!(
        hits[0].snippet.as_deref(),
        Some("Push the **Docker** image.")
    );
    assert_eq!(hits[0].task.completed_from, Some(StageId::ON_REVIEW));
    let hits = store.search("deploy", &all).unwrap();
    assert_eq!(hits[0].snippet, None);
}
