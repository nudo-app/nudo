//! Labels in the store (ADR 0029): created on first use per project, given to tasks by
//! name, carried over by name when a task moves, and read with the tasks.

use chrono::{TimeDelta, Utc};
use nudo_core::color::PALETTE;
use nudo_core::model::{
    Label, MAX_LABEL_CHARS, NewTask, Project, StatusFilter, Task, TaskFilter, TaskId, TaskPatch,
};
use nudo_core::{Entity, Error, Store, TextField};

mod common;
use common::{MACHINE, git_identity};

fn store_with_projects() -> (Store, Project, Project) {
    let mut store = Store::open_in_memory().unwrap();
    let alpha = store
        .resolve_project(&git_identity("forgejo/xleon/alpha", "/src/alpha"), MACHINE)
        .unwrap();
    let beta = store
        .resolve_project(&git_identity("forgejo/xleon/beta", "/src/beta"), MACHINE)
        .unwrap();
    (store, alpha, beta)
}

fn add(store: &mut Store, project: &Project, title: &str, labels: &[&str]) -> Task {
    store
        .add_task(&NewTask {
            project_id: project.id,
            title: title.into(),
            labels: labels.iter().map(ToString::to_string).collect(),
            ..Default::default()
        })
        .unwrap()
}

fn relabel(store: &mut Store, id: TaskId, add: &[&str], remove: &[&str]) -> Result<Task, Error> {
    let patch = TaskPatch {
        add_labels: add.iter().map(ToString::to_string).collect(),
        remove_labels: remove.iter().map(ToString::to_string).collect(),
        ..Default::default()
    };
    store.update_task(id, patch)
}

/// No label names.
const NONE: [&str; 0] = [];

fn names(labels: &[Label]) -> Vec<&str> {
    labels.iter().map(|l| l.name.as_str()).collect()
}

/// The labels of a project, as `(name, open tasks)`.
fn listed(store: &Store, project: &Project) -> Vec<(String, u64)> {
    store
        .list_labels(project.id)
        .unwrap()
        .into_iter()
        .map(|l| (l.label.name, l.open_tasks))
        .collect()
}

#[test]
fn labels_are_created_on_first_use_and_reused_ignoring_case() {
    let (mut store, alpha, _) = store_with_projects();
    let first = add(&mut store, &alpha, "first", &["Bug", " ui "]);
    assert_eq!(names(&first.labels), ["Bug", "ui"]);
    assert!(first.labels.iter().all(|l| l.project_id == alpha.id));
    assert!(first.labels.iter().all(|l| l.description.is_empty()));

    // The first spelling stays; the same name twice is one label.
    let second = add(&mut store, &alpha, "second", &["BUG", "bug", "UI"]);
    assert_eq!(names(&second.labels), ["Bug", "ui"]);
    assert_eq!(second.labels[0].id, first.labels[0].id);
    assert_eq!(
        listed(&store, &alpha),
        [("Bug".into(), 2), ("ui".into(), 2)]
    );
}

#[test]
fn the_same_name_in_two_projects_is_two_labels() {
    let (mut store, alpha, beta) = store_with_projects();
    let in_foo = add(&mut store, &alpha, "a", &["bug"]);
    let in_bar = add(&mut store, &beta, "b", &["bug"]);
    assert_ne!(in_foo.labels[0].id, in_bar.labels[0].id);
    assert_eq!(in_bar.labels[0].project_id, beta.id);
    // Each project hands out its own palette.
    assert_eq!(in_foo.labels[0].color, PALETTE[0]);
    assert_eq!(in_bar.labels[0].color, PALETTE[0]);
    assert_eq!(listed(&store, &alpha), [("bug".into(), 1)]);
}

#[test]
fn label_names_are_trimmed_and_only_need_to_be_one_line() {
    let (mut store, alpha, _) = store_with_projects();
    let free = [
        "type/bug",
        "priority: high",
        "a, b",
        "scope::x",
        "ünïcödé 标签",
        "🐛",
    ];
    let task = add(&mut store, &alpha, "t", &free);
    assert_eq!(task.labels.len(), free.len());

    let new = |label: String| NewTask {
        project_id: alpha.id,
        title: "t".into(),
        labels: vec![label],
        ..Default::default()
    };
    for empty in ["", "   "] {
        let error = store.add_task(&new(empty.into())).unwrap_err();
        assert!(matches!(error, Error::Invalid(_)), "{error:?}");
    }
    let longest = "x".repeat(MAX_LABEL_CHARS);
    store.add_task(&new(longest)).unwrap();
    let error = store
        .add_task(&new("x".repeat(MAX_LABEL_CHARS + 1)))
        .unwrap_err();
    assert!(error.to_string().contains("at most 255"), "{error}");
    for (name, control) in [("a\nb", '\n'), ("a\tb", '\t'), ("\u{1b}[31m", '\u{1b}')] {
        let error = store.add_task(&new(name.into())).unwrap_err();
        assert!(
            matches!(
                error,
                Error::ControlCharacter { field: TextField::Label, found } if found == control
            ),
            "{error:?}"
        );
        let id = task.id;
        let error = relabel(&mut store, id, &[name], &[]).unwrap_err();
        assert!(matches!(error, Error::ControlCharacter { .. }), "{error:?}");
    }
    // A refused label leaves no task behind.
    let all = store.list_tasks(&TaskFilter::default()).unwrap();
    assert_eq!(all.len(), 2);
}

#[test]
fn new_labels_take_the_palette_in_order_and_start_over_when_it_runs_out() {
    let (mut store, alpha, _) = store_with_projects();
    let names: Vec<String> = (0..PALETTE.len() + 2).map(|i| format!("l{i:02}")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let task = add(&mut store, &alpha, "t", &refs);
    let colors: Vec<_> = task.labels.iter().map(|l| l.color).collect();
    assert_eq!(colors[..PALETTE.len()], PALETTE);
    assert_eq!(colors[PALETTE.len()..], [PALETTE[0], PALETTE[1]]);
}

#[test]
fn adding_and_removing_labels_is_idempotent() {
    let (mut store, alpha, _) = store_with_projects();
    let task = add(&mut store, &alpha, "t", &["bug"]);
    add(&mut store, &alpha, "other", &["ui"]);

    let task = relabel(&mut store, task.id, &["bug", "ui"], &[]).unwrap();
    assert_eq!(names(&task.labels), ["bug", "ui"]);
    let task = relabel(&mut store, task.id, &["Bug"], &[]).unwrap();
    assert_eq!(names(&task.labels), ["bug", "ui"]);
    let task = relabel(&mut store, task.id, &[], &["UI"]).unwrap();
    assert_eq!(names(&task.labels), ["bug"]);
    // `ui` exists in the project, so removing it again changes nothing.
    let task = relabel(&mut store, task.id, &[], &["ui"]).unwrap();
    assert_eq!(names(&task.labels), ["bug"]);
    // A label with no tasks left is kept, with its color.
    relabel(&mut store, task.id, &[], &["bug"]).unwrap();
    assert_eq!(
        listed(&store, &alpha),
        [("bug".into(), 0), ("ui".into(), 1)]
    );
}

#[test]
fn removing_a_label_the_project_lacks_is_not_found_and_changes_nothing() {
    let (mut store, alpha, _) = store_with_projects();
    let task = add(&mut store, &alpha, "t", &["bug"]);
    let error = relabel(&mut store, task.id, &["new"], &["typo"]).unwrap_err();
    assert!(
        matches!(&error, Error::NotFound { entity: Entity::Label, reference } if reference == "typo"),
        "{error:?}"
    );
    assert_eq!(error.code(), "not_found");
    // Nothing of the patch was applied, not even the label it would have created.
    assert_eq!(names(&store.task(task.id).unwrap().labels), ["bug"]);
    assert_eq!(listed(&store, &alpha), [("bug".into(), 1)]);

    let error = relabel(&mut store, task.id, &["ui"], &["UI"]).unwrap_err();
    assert!(matches!(error, Error::Rejected(_)), "{error:?}");
    assert_eq!(listed(&store, &alpha), [("bug".into(), 1)]);
}

#[test]
fn a_label_change_alone_bumps_updated_at() {
    let (mut store, alpha, _) = store_with_projects();
    let task = add(&mut store, &alpha, "t", &[]);
    std::thread::sleep(std::time::Duration::from_millis(2));
    let changed = relabel(&mut store, task.id, &["bug"], &[]).unwrap();
    assert!(changed.updated_at > task.updated_at);
    assert_eq!(changed.title, task.title);
}

#[test]
fn a_moved_task_and_its_subtasks_keep_their_labels_by_name() {
    let (mut store, alpha, beta) = store_with_projects();
    // `beta` already has `Bug`, with its own color; `ui` and `wip` don't exist there yet.
    add(&mut store, &beta, "there", &["x", "Bug"]);
    let bar_bug = store.list_labels(beta.id).unwrap()[0].label.clone();
    assert_eq!(bar_bug.name, "Bug");

    let parent = add(&mut store, &alpha, "parent", &["bug", "ui"]);
    let child = store
        .add_task(&NewTask {
            project_id: alpha.id,
            parent_id: Some(parent.id),
            title: "child".into(),
            labels: vec!["wip".into()],
            ..Default::default()
        })
        .unwrap();
    let ui_color = parent.labels[1].color;
    let wip_color = child.labels[0].color;

    let patch = TaskPatch {
        project_id: Some(beta.id),
        ..Default::default()
    };
    let moved = store.update_task(parent.id, patch).unwrap();
    assert_eq!(names(&moved.labels), ["Bug", "ui"]);
    assert!(moved.labels.iter().all(|l| l.project_id == beta.id));
    assert_eq!(moved.labels[0].id, bar_bug.id);
    assert_eq!(moved.labels[1].color, ui_color);

    let child = store.task(child.id).unwrap();
    assert_eq!(child.project_id, beta.id);
    assert_eq!(names(&child.labels), ["wip"]);
    assert_eq!(child.labels[0].project_id, beta.id);
    assert_eq!(child.labels[0].color, wip_color);

    // The old project keeps its labels, with no tasks.
    let left = [("bug".into(), 0), ("ui".into(), 0), ("wip".into(), 0)];
    assert_eq!(listed(&store, &alpha), left);
    assert_eq!(
        listed(&store, &beta),
        [
            ("Bug".into(), 2),
            ("ui".into(), 1),
            ("wip".into(), 1),
            ("x".into(), 1)
        ]
    );
}

#[test]
fn a_move_with_label_changes_applies_them_in_the_new_project() {
    let (mut store, alpha, beta) = store_with_projects();
    add(&mut store, &beta, "there", &["later"]);
    let task = add(&mut store, &alpha, "t", &["bug", "ui"]);
    let patch = TaskPatch {
        project_id: Some(beta.id),
        add_labels: vec!["new".into()],
        remove_labels: vec!["ui".into(), "LATER".into()],
        ..Default::default()
    };
    let moved = store.update_task(task.id, patch).unwrap();
    assert_eq!(names(&moved.labels), ["bug", "new"]);
    assert!(moved.labels.iter().all(|l| l.project_id == beta.id));

    // A project and a parent still can't change at once, labels or not.
    let other = add(&mut store, &alpha, "other", &[]);
    let patch = TaskPatch {
        project_id: Some(beta.id),
        parent_id: Some(Some(moved.id)),
        add_labels: vec!["x".into()],
        ..Default::default()
    };
    assert!(matches!(
        store.update_task(other.id, patch),
        Err(Error::Invalid(_))
    ));
    assert_eq!(names(&store.task(other.id).unwrap().labels), NONE);
}

#[test]
fn a_task_that_becomes_a_subtask_keeps_its_labels() {
    let (mut store, alpha, _) = store_with_projects();
    let parent = add(&mut store, &alpha, "parent", &[]);
    let task = add(&mut store, &alpha, "t", &["bug"]);
    let patch = TaskPatch {
        parent_id: Some(Some(parent.id)),
        add_labels: vec!["ui".into()],
        ..Default::default()
    };
    let task = store.update_task(task.id, patch).unwrap();
    assert_eq!(task.parent_id, Some(parent.id));
    assert_eq!(names(&task.labels), ["bug", "ui"]);
}

#[test]
fn every_way_of_reading_tasks_brings_their_labels() {
    let (mut store, alpha, _) = store_with_projects();
    let task = add(&mut store, &alpha, "deploy the thing", &["ops", "Bug"]);
    add(&mut store, &alpha, "deploy nothing", &[]);
    let expected = ["Bug", "ops"];

    assert_eq!(names(&store.task(task.id).unwrap().labels), expected);
    assert_eq!(names(&store.live_task(task.id).unwrap().labels), expected);
    assert_eq!(
        names(&store.find_task(&task.short_id()).unwrap().labels),
        expected
    );
    let listed = store.list_tasks(&TaskFilter::default()).unwrap();
    assert_eq!(names(&listed[0].labels), expected);
    assert_eq!(names(&listed[1].labels), NONE);
    let hits = store.search("deploy", &TaskFilter::default()).unwrap();
    assert_eq!(hits.len(), 2);
    let hit = hits.iter().find(|h| h.task.id == task.id).unwrap();
    assert_eq!(names(&hit.task.labels), expected);
    let by_id = store
        .search(&task.short_id(), &TaskFilter::default())
        .unwrap();
    assert_eq!(names(&by_id[0].task.labels), expected);
    let completed = store.complete_task(task.id).unwrap();
    assert_eq!(names(&completed.labels), expected);
}

#[test]
fn label_listings_count_only_open_tasks() {
    let (mut store, alpha, _) = store_with_projects();
    let open = add(&mut store, &alpha, "open", &["bug", "ui"]);
    let done = add(&mut store, &alpha, "done", &["bug"]);
    let gone = add(&mut store, &alpha, "gone", &["bug"]);
    store.complete_task(done.id).unwrap();
    store.delete_task(gone.id).unwrap();
    assert_eq!(
        listed(&store, &alpha),
        [("bug".into(), 1), ("ui".into(), 1)]
    );
    let completed = TaskFilter {
        status: StatusFilter::Completed,
        ..Default::default()
    };
    let tasks = store.list_tasks(&completed).unwrap();
    assert_eq!(names(&tasks[0].labels), ["bug"]);
    store.uncomplete_task(done.id).unwrap();
    store.restore_task(gone.id).unwrap();
    assert_eq!(
        listed(&store, &alpha),
        [("bug".into(), 3), ("ui".into(), 1)]
    );
    assert_eq!(names(&store.task(open.id).unwrap().labels), ["bug", "ui"]);

    let error = store.list_labels(nudo_core::model::ProjectId::now_v7());
    assert!(matches!(error, Err(Error::NotFound { .. })));
}

#[test]
fn purging_and_deleting_a_project_take_their_labels_along() {
    let (mut store, alpha, beta) = store_with_projects();
    let purged = add(&mut store, &alpha, "purged", &["bug"]);
    add(&mut store, &alpha, "kept", &["bug"]);
    add(&mut store, &beta, "elsewhere", &["bug"]);
    store.delete_task(purged.id).unwrap();
    let cutoff = Utc::now() + TimeDelta::seconds(1);
    assert_eq!(store.purge_deleted_tasks(cutoff).unwrap(), 1);
    assert_eq!(listed(&store, &alpha), [("bug".into(), 1)]);

    store.delete_project(alpha.id).unwrap();
    assert!(matches!(
        store.list_labels(alpha.id),
        Err(Error::NotFound { .. })
    ));
    assert_eq!(listed(&store, &beta), [("bug".into(), 1)]);
    // The same key gets a new, empty project, with no labels.
    let again = store
        .resolve_project(&git_identity("forgejo/xleon/alpha", "/src/alpha"), MACHINE)
        .unwrap();
    assert_eq!(listed(&store, &again), []);
}
