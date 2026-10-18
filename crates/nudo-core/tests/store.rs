//! Store behavior on an in-memory database.

use std::path::PathBuf;

use chrono::{Days, NaiveDate};
use nudo_core::model::{
    DueFilter, NewTask, Project, ProjectKind, StatusFilter, TaskFilter, TaskPatch,
};
use nudo_core::project::ProjectIdentity;
use nudo_core::{Error, Store};

const MACHINE: &str = "laptop";

fn identity(key: &str, root: &str) -> ProjectIdentity {
    ProjectIdentity {
        key: key.into(),
        name: root.rsplit('/').next().unwrap().into(),
        kind: ProjectKind::Git,
        root: PathBuf::from(root),
    }
}

fn store_with_project() -> (Store, Project) {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .ensure_project(&identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    (store, project)
}

fn add(store: &mut Store, project: &Project, title: &str, due: Option<NaiveDate>) -> uuid::Uuid {
    store
        .add_task(NewTask {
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

#[test]
fn ensure_project_is_idempotent() {
    let (mut store, project) = store_with_project();
    let again = store
        .ensure_project(&identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    assert_eq!(project.id, again.id);
    assert_eq!(store.list_projects().unwrap().len(), 1);
}

#[test]
fn same_key_at_another_path_or_machine_is_the_same_project() {
    let (mut store, project) = store_with_project();
    let moved = store
        .ensure_project(&identity("forgejo/xleon/foo", "/elsewhere/foo"), MACHINE)
        .unwrap();
    let other_machine = store
        .ensure_project(&identity("forgejo/xleon/foo", "/home/x/foo"), "server")
        .unwrap();
    assert_eq!(moved.id, project.id);
    assert_eq!(other_machine.id, project.id);
}

#[test]
fn moved_repo_without_remote_keeps_its_project_once_linked() {
    let mut store = Store::open_in_memory().unwrap();
    let old = store
        .ensure_project(&identity("/old/place/notes", "/old/place/notes"), MACHINE)
        .unwrap();

    store
        .link_path(old.id, MACHINE, "/new/place/notes")
        .unwrap();
    let new = store
        .ensure_project(&identity("/new/place/notes", "/new/place/notes"), MACHINE)
        .unwrap();

    assert_eq!(new.id, old.id);
    assert_eq!(new.key, "/new/place/notes");
}

#[test]
fn directory_that_gains_a_remote_keeps_its_project() {
    let mut store = Store::open_in_memory().unwrap();
    let before = store
        .ensure_project(&identity("/src/bar", "/src/bar"), MACHINE)
        .unwrap();
    let after = store
        .ensure_project(&identity("forgejo/xleon/bar", "/src/bar"), MACHINE)
        .unwrap();
    assert_eq!(after.id, before.id);
    assert_eq!(after.key, "forgejo/xleon/bar");
}

#[test]
fn inbox_is_created_once_and_listed_first() {
    let (mut store, _) = store_with_project();
    let inbox = store.inbox().unwrap();
    assert_eq!(inbox.kind, ProjectKind::Inbox);
    assert_eq!(store.inbox().unwrap().id, inbox.id);
    assert_eq!(store.list_projects().unwrap()[0].project.id, inbox.id);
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
fn empty_titles_are_rejected() {
    let (mut store, project) = store_with_project();
    let err = store
        .add_task(NewTask {
            project_id: project.id,
            title: "   ".into(),
            ..Default::default()
        })
        .unwrap_err();
    assert!(matches!(err, Error::Invalid(_)));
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
    assert!(store.list_tasks(&filter).is_err());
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
    assert!(store.list_tasks(&open).unwrap().is_empty());
    assert_eq!(store.list_tasks(&completed).unwrap().len(), 1);

    assert!(!store.uncomplete_task(id).unwrap().is_completed());
    assert_eq!(store.list_tasks(&open).unwrap().len(), 1);
}

#[test]
fn subtasks_are_one_level_and_same_project() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let child = store
        .add_task(NewTask {
            project_id: project.id,
            parent_id: Some(parent),
            title: "child".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(child.parent_id, Some(parent));

    let grandchild = store.add_task(NewTask {
        project_id: project.id,
        parent_id: Some(child.id),
        title: "grandchild".into(),
        ..Default::default()
    });
    assert!(matches!(grandchild, Err(Error::Invalid(_))));

    let inbox = store.inbox().unwrap();
    let elsewhere = store.add_task(NewTask {
        project_id: inbox.id,
        parent_id: Some(parent),
        title: "elsewhere".into(),
        ..Default::default()
    });
    assert!(matches!(elsewhere, Err(Error::Invalid(_))));
}

#[test]
fn delete_is_soft_and_cascades_to_subtasks() {
    let (mut store, project) = store_with_project();
    let parent = add(&mut store, &project, "parent", None);
    let child = store
        .add_task(NewTask {
            project_id: project.id,
            parent_id: Some(parent),
            title: "child".into(),
            ..Default::default()
        })
        .unwrap();

    store.delete_task(parent).unwrap();
    assert!(store.list_tasks(&TaskFilter::default()).unwrap().is_empty());
    assert!(store.task(child.id).unwrap().deleted_at.is_some());
    assert!(matches!(
        store.complete_task(parent),
        Err(Error::NotFound(_))
    ));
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

#[test]
fn find_task_by_id_fragment() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "task", None);
    let full = id.to_string();

    assert_eq!(store.find_task(&full[full.len() - 6..]).unwrap().id, id);
    assert_eq!(store.find_task(&full[..13]).unwrap().id, id);
    assert!(matches!(
        store.find_task("ffffffff"),
        Err(Error::NotFound(_))
    ));
    assert!(matches!(store.find_task("xyz"), Err(Error::Invalid(_))));
}

#[test]
fn search_ignores_case_and_accents_and_skips_deleted() {
    let (mut store, project) = store_with_project();
    let id = add(&mut store, &project, "Revisar migración", None);
    add(&mut store, &project, "Something else", None);

    assert_eq!(
        titles(&store.search("migracion").unwrap()),
        ["Revisar migración"]
    );
    assert_eq!(
        titles(&store.search("REVISAR").unwrap()),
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
    assert!(store.search("migracion").unwrap().is_empty());

    store.delete_task(id).unwrap();
    assert!(store.search("renamed").unwrap().is_empty());
}

#[test]
fn open_task_counts_per_project() {
    let (mut store, project) = store_with_project();
    let a = add(&mut store, &project, "a", None);
    add(&mut store, &project, "b", None);
    let c = add(&mut store, &project, "c", None);
    store.complete_task(a).unwrap();
    store.delete_task(c).unwrap();

    let summary = &store.list_projects().unwrap()[0];
    assert_eq!(summary.open_tasks, 1);
}
