use chrono::{Duration, Utc};
use nudo_core::api::ResolveRequest;
use nudo_core::model::{NewTask, Project, ProjectKind, TaskPatch};
use nudo_core::project::ProjectIdentity;

use super::super::job;
use super::super::live::{ChangeKind, TaskChange};
use super::super::undo::{self, Undo};
use super::*;
use crate::client::Client;
use crate::client::tests::nudod;

fn entry(id: Uuid) -> Undo {
    Undo::Deleted { id }
}

#[test]
fn u_asks_to_undo_when_there_is_something_to_undo() {
    let mut f = fixture();
    f.app.push_undo(entry(f.late));
    select(&mut f.app, f.today);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('u'))),
        Some(Command::Undo)
    );

    // From the open task and from the sidebar too.
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus, Focus::Detail);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('u'))),
        Some(Command::Undo)
    );
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus, Focus::Sidebar);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('u'))),
        Some(Command::Undo)
    );
}

#[test]
fn u_with_nothing_to_undo_says_so() {
    let mut f = fixture();
    assert_eq!(f.app.handle_key(key(KeyCode::Char('u'))), None);
    let status = f.app.status.as_ref().unwrap();
    assert_eq!(status.text, "Nothing to undo");
    assert!(!status.error);
}

#[test]
fn only_the_latest_changes_are_remembered() {
    let mut f = fixture();
    let first = Uuid::now_v7();
    f.app.push_undo(entry(first));
    for _ in 0..undo::LIMIT {
        f.app.push_undo(entry(f.late));
    }
    assert_eq!(f.app.undo.len(), undo::LIMIT);
    assert!(!f.app.undo.contains(&entry(first)));
}

#[test]
fn undo_is_in_the_help() {
    assert!(
        crate::tui::keymap::help_rows().any(|(keys, what)| keys == "u" && what.contains("undo"))
    );
}

struct Server {
    client: Client,
    project: Project,
    other: Project,
}

fn server() -> Server {
    let client = nudod();
    let init = |path: &str| {
        client
            .init(&ResolveRequest {
                identity: ProjectIdentity {
                    aliases: Vec::new(),
                    key: path.into(),
                    name: path.into(),
                    kind: ProjectKind::Dir,
                    root: path.into(),
                },
                machine: "laptop".into(),
                create: true,
            })
            .unwrap()
            .project
    };
    let (project, other) = (init("/tmp/one"), init("/tmp/two"));
    Server {
        client,
        project,
        other,
    }
}

impl Server {
    fn add(&self, title: &str) -> nudo_core::model::Task {
        self.client
            .add_task(&NewTask {
                project_id: self.project.id,
                title: title.into(),
                ..Default::default()
            })
            .unwrap()
    }

    fn task(&self, id: Uuid) -> nudo_core::model::Task {
        self.client.task(&id.to_string()).unwrap()
    }
}

#[test]
fn undoing_done_keeps_the_old_completion_time() {
    let s = server();
    let task = s.add("finished long ago");
    let at = Utc::now() - Duration::days(3);
    let completion = nudo_core::model::Completion {
        completed_at: Some(at),
    };
    s.client.complete(task.id, Some(&completion)).unwrap();

    // Reopened, then undone: the same completion time is back.
    let before = s.task(task.id).completed_at;
    s.client.uncomplete(task.id).unwrap();
    let undo = Undo::Done {
        id: task.id,
        completed_at: before,
    };
    assert_eq!(undo.revert(&s.client).unwrap().completed_at, Some(at));

    // Done by mistake, then undone: open again.
    let undo = Undo::Done {
        id: task.id,
        completed_at: None,
    };
    assert_eq!(undo.revert(&s.client).unwrap().completed_at, None);
}

#[test]
fn undoing_a_delete_restores_the_task() {
    let s = server();
    let task = s.add("oops");
    s.client.delete_task(task.id).unwrap();
    assert!(s.client.task(&task.id.to_string()).is_err());

    let restored = entry(task.id).revert(&s.client).unwrap();
    assert_eq!(restored.id, task.id);
    assert!(s.client.task(&task.id.to_string()).is_ok());
}

#[test]
fn undoing_a_move_and_a_due_date() {
    let s = server();
    let task = s.add("travels");
    let patch = TaskPatch {
        project_id: Some(s.other.id),
        due_date: Some(Some(day("2026-10-30"))),
        ..Default::default()
    };
    s.client.edit_task(&task.id.to_string(), &patch).unwrap();

    let moved = Undo::Moved {
        id: task.id,
        project: s.project.id,
    };
    assert_eq!(moved.revert(&s.client).unwrap().project_id, s.project.id);
    let due = Undo::Due {
        id: task.id,
        due: None,
    };
    assert_eq!(due.revert(&s.client).unwrap().due_date, None);
    let due = Undo::Due {
        id: task.id,
        due: Some(day("2026-11-02")),
    };
    assert_eq!(
        due.revert(&s.client).unwrap().due_date,
        Some(day("2026-11-02"))
    );
}

/// A session over the server: the app as `load` fills it.
fn session(s: &Server) -> App {
    let mut app = App::new(None, day(TODAY), "test".into());
    crate::tui::load(&s.client, &mut app).unwrap();
    app
}

/// Runs a command as the TUI does; no command here opens an editor.
fn run(s: &Server, app: &mut App, command: Command) {
    crate::tui::apply(&s.client, app, command, |_, _| {
        panic!("no editor in these tests")
    });
}

fn status(app: &App) -> (&str, bool) {
    let status = app.status.as_ref().expect("a message in the footer");
    (&status.text, status.error)
}

#[test]
fn changes_record_what_reverts_them() {
    let s = server();
    let task = s.add("recorded");
    let mut app = session(&s);

    run(&s, &mut app, Command::SetDone(task.id, true));
    assert_eq!(
        app.undo,
        [Undo::Done {
            id: task.id,
            completed_at: None
        }]
    );
    assert_eq!(status(&app), ("Done: recorded, u to undo", false));

    run(&s, &mut app, Command::SetDone(task.id, false));
    let Some(Undo::Done {
        completed_at: Some(_),
        ..
    }) = app.undo.last()
    else {
        panic!("{:?}", app.undo);
    };
    assert_eq!(status(&app), ("Reopened: recorded, u to undo", false));

    // From here on, what each change adds after the entries before it.
    let before = app.undo.len();
    run(&s, &mut app, Command::SetDue(task.id, "2026-10-30".into()));
    assert_eq!(
        app.undo[before..],
        [Undo::Due {
            id: task.id,
            due: None
        }]
    );
    assert_eq!(status(&app), ("Due 2026-10-30, u to undo", false));
    // The same date again changes nothing, so there is nothing to undo.
    run(&s, &mut app, Command::SetDue(task.id, "2026-10-30".into()));
    assert_eq!(app.undo.len(), before + 1);
    run(&s, &mut app, Command::SetDue(task.id, String::new()));
    assert_eq!(
        app.undo.last(),
        Some(&Undo::Due {
            id: task.id,
            due: Some(day("2026-10-30"))
        })
    );
    assert_eq!(status(&app), ("Due date cleared, u to undo", false));

    // The keys `t` and `+` record the same entry, and none when the date stays.
    let before = app.undo.len();
    run(
        &s,
        &mut app,
        Command::SetDueDate(task.id, day("2026-10-20")),
    );
    assert_eq!(
        app.undo[before..],
        [Undo::Due {
            id: task.id,
            due: None
        }]
    );
    assert_eq!(status(&app), ("Due 2026-10-20, u to undo", false));
    run(
        &s,
        &mut app,
        Command::SetDueDate(task.id, day("2026-10-20")),
    );
    assert_eq!(app.undo.len(), before + 1);

    let before = app.undo.len();
    run(&s, &mut app, Command::Move(task.id, s.project.id));
    assert_eq!(
        app.undo.len(),
        before,
        "moving to its own project is no change"
    );
    run(&s, &mut app, Command::Move(task.id, s.other.id));
    assert_eq!(
        app.undo[before..],
        [Undo::Moved {
            id: task.id,
            project: s.project.id
        }]
    );

    let before = app.undo.len();
    run(&s, &mut app, Command::Delete(task.id));
    assert_eq!(app.undo[before..], [Undo::Deleted { id: task.id }]);
    assert_eq!(status(&app), ("Deleted, u to undo", false));
}

#[test]
fn a_failed_change_records_nothing() {
    let s = server();
    let task = s.add("gone");
    let mut app = session(&s);
    s.client.delete_task(task.id).unwrap();

    run(&s, &mut app, Command::SetDone(task.id, true));
    assert!(app.undo.is_empty());
    assert!(status(&app).1);
}

#[test]
fn several_undos_walk_back_through_the_changes() {
    let s = server();
    let task = s.add("walks back");
    let mut app = session(&s);
    run(&s, &mut app, Command::SetDone(task.id, true));
    run(&s, &mut app, Command::SetDue(task.id, "2026-10-30".into()));
    run(&s, &mut app, Command::Move(task.id, s.other.id));
    assert_eq!(app.undo.len(), 3);

    run(&s, &mut app, Command::Undo);
    assert_eq!(status(&app), ("Undone: move, u to undo more", false));
    assert_eq!(app.undo.len(), 2);
    assert_eq!(s.task(task.id).project_id, s.project.id);

    run(&s, &mut app, Command::Undo);
    assert_eq!(status(&app), ("Undone: due date, u to undo more", false));
    assert_eq!(s.task(task.id).due_date, None);

    run(&s, &mut app, Command::Undo);
    assert_eq!(status(&app), ("Undone: done", false));
    assert!(app.undo.is_empty());
    assert!(!s.task(task.id).is_completed());

    run(&s, &mut app, Command::Undo);
    assert_eq!(status(&app), ("Nothing to undo", false));
}

#[test]
fn undoing_a_delete_selects_the_task_again() {
    let s = server();
    let task = s.add("comes back");
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    run(&s, &mut app, Command::Delete(task.id));
    assert!(app.task(task.id).is_none());

    run(&s, &mut app, Command::Undo);
    assert_eq!(status(&app), ("Undone: delete", false));
    assert_eq!(app.selected_task().map(|t| t.id), Some(task.id));
}

#[test]
fn a_failed_undo_is_reported_and_keeps_the_entry() {
    let s = server();
    let task = s.add("deleted elsewhere");
    let mut app = session(&s);
    run(&s, &mut app, Command::SetDone(task.id, true));
    run(&s, &mut app, Command::SetDue(task.id, "2026-10-30".into()));
    s.client.delete_task(task.id).unwrap();

    run(&s, &mut app, Command::Undo);
    assert!(status(&app).1);
    assert_eq!(app.undo.len(), 2, "the failed entry stays for another try");
    assert_eq!(app.handle_key(key(KeyCode::Char('u'))), Some(Command::Undo));
}

#[test]
fn a_failed_undo_goes_back_under_the_entries_pushed_meanwhile() {
    let mut f = fixture();
    let (a, b, c) = (entry(Uuid::now_v7()), entry(Uuid::now_v7()), entry(f.late));
    f.app.push_undo(a.clone());
    f.app.push_undo(b.clone());

    let pending = job::begin(&mut f.app, &Command::Undo);
    let command = Command::Undo;
    let job = job::prepare(&mut f.app, command, |_, _| unreachable!()).unwrap();
    assert!(matches!(job, job::Job::Undo { .. }));
    assert_eq!(f.app.undo, std::slice::from_ref(&a));
    f.app.push_undo(c.clone());

    let failed = Err(crate::error::Error::Invalid("gone".into()));
    assert!(job::finish(&mut f.app, pending, failed, true).is_none());
    assert_eq!(f.app.undo, [a, b, c]);
}

#[test]
fn restoring_an_undo_at_the_limit_forgets_the_oldest() {
    let mut f = fixture();
    let first = entry(Uuid::now_v7());
    f.app.push_undo(first.clone());
    for _ in 1..undo::LIMIT {
        f.app.push_undo(entry(f.late));
    }
    f.app.restore_undo(entry(f.today), 1);
    assert_eq!(f.app.undo.len(), undo::LIMIT);
    assert!(!f.app.undo.contains(&first));
    assert_eq!(f.app.undo[0], entry(f.today));
}

#[test]
fn reverting_fails_when_the_task_or_project_is_gone() {
    let s = server();
    let task = s.add("vanishes");
    s.client.delete_task(task.id).unwrap();
    let done = Undo::Done {
        id: task.id,
        completed_at: None,
    };
    assert!(done.revert(&s.client).is_err());
    let due = Undo::Due {
        id: task.id,
        due: None,
    };
    assert!(due.revert(&s.client).is_err());

    // Deleted from another client with its project: nothing to restore.
    s.client.delete_project(s.project.id).unwrap();
    assert!(entry(task.id).revert(&s.client).is_err());
    let moved = Undo::Moved {
        id: Uuid::now_v7(),
        project: s.other.id,
    };
    assert!(moved.revert(&s.client).is_err());
}

/// What the server announces about a task this TUI just wrote must not light it up.
fn announced_is_ignored(app: &mut App, id: Uuid, project: Uuid, kind: ChangeKind) {
    app.queue_change(TaskChange {
        id,
        project_id: project,
        kind,
    });
    app.apply_changes(std::time::Instant::now());
    assert!(!app.is_highlighted(id));
    let footer = app.status.as_ref().map(|s| s.text.as_str());
    assert!(
        !footer.is_some_and(|t| t.contains("changed in")),
        "{footer:?}"
    );
}

#[test]
fn every_write_of_the_tui_counts_as_its_own() {
    use nudo_core::api::Anchor;
    let s = server();
    let first = s.add("first");
    let second = s.add("second");
    let mut app = session(&s);
    let project = s.project.id;

    for command in [
        Command::SetDone(first.id, true),
        Command::SetDone(first.id, false),
        Command::SetTitle(first.id, "renamed".into()),
        Command::SetDueDate(first.id, day("2026-11-02")),
        Command::SetDue(first.id, "".into()),
        Command::SetNotes(first.id, "notes".into()),
        Command::Move(first.id, s.other.id),
        Command::Reorder(second.id, Anchor::Before(first.id)),
    ] {
        let id = match &command {
            Command::Reorder(id, _) => *id,
            _ => first.id,
        };
        run(&s, &mut app, command);
        announced_is_ignored(&mut app, id, project, ChangeKind::Updated);
    }

    // Adding, even twice in a row.
    app.open_view(View::Project(project));
    for title in ["one", "two"] {
        run(
            &s,
            &mut app,
            Command::Add {
                project: Some(project),
                parent: None,
                title: title.into(),
                due_today: false,
                due: None,
            },
        );
        let added = app.selected_task().unwrap().id;
        announced_is_ignored(&mut app, added, project, ChangeKind::Created);
    }

    // Deleting and bringing it back, which the server announces as a creation.
    run(&s, &mut app, Command::Delete(second.id));
    announced_is_ignored(&mut app, second.id, project, ChangeKind::Deleted);
    run(&s, &mut app, Command::Undo);
    announced_is_ignored(&mut app, second.id, project, ChangeKind::Created);
}
