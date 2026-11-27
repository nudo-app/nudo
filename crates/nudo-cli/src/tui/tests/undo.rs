use chrono::{DateTime, Duration, Utc};
use nudo_core::api::ResolveRequest;
use nudo_core::model::{Completion, NewTask, Project, ProjectKind, Task, TaskPatch};
use nudo_core::project::ProjectIdentity;

use super::*;
use crate::client::Client;
use crate::client::tests::nudod;
use crate::tui::runtime::effect::reverted;
use crate::tui::runtime::write;
use crate::tui::shared::effect::Effect;
use crate::tui::shared::undo::{self, Undo};

fn entry(id: TaskId) -> Undo {
    Undo::Deleted { id }
}

/// `u` takes the latest entry off the stack and asks to revert it.
fn asks_to_undo(f: &mut Fixture) {
    let older = entry(TaskId::now_v7());
    f.app.push_undo(older.clone());
    f.app.push_undo(entry(f.late));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('u'))),
        Some(Effect::Undo {
            entry: entry(f.late),
            last: false
        })
    );
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('u'))),
        Some(Effect::Undo {
            entry: older,
            last: true
        })
    );
    assert_eq!(f.app.session().undo(), []);
}

#[test]
fn u_asks_to_undo_when_there_is_something_to_undo() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    asks_to_undo(&mut f);

    // From the open task and from the sidebar too.
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    asks_to_undo(&mut f);
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    asks_to_undo(&mut f);
}

#[test]
fn u_with_nothing_to_undo_says_so() {
    let mut f = fixture();
    assert_eq!(f.app.handle_key(key(KeyCode::Char('u'))), None);
    let status = f.app.chrome().status().unwrap();
    assert_eq!(status.text, "Nothing to undo");
    assert!(!status.error);
}

#[test]
fn only_the_latest_changes_are_remembered() {
    let mut f = fixture();
    let first = TaskId::now_v7();
    f.app.push_undo(entry(first));
    for _ in 0..undo::LIMIT {
        f.app.push_undo(entry(f.late));
    }
    assert_eq!(f.app.session().undo().len(), undo::LIMIT);
    assert!(!f.app.session().undo().contains(&entry(first)));
}

#[test]
fn undo_is_in_the_help() {
    assert!(
        crate::tui::shared::keymap::help_rows()
            .any(|(keys, what)| keys == "u" && what.contains("undo"))
    );
}

/// An in-process `nudod` with two projects.
pub(super) struct Server {
    pub(super) client: Client,
    pub(super) project: Project,
    pub(super) other: Project,
}

pub(super) fn server() -> Server {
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
    pub(super) fn add(&self, title: &str) -> nudo_core::model::Task {
        self.client
            .add_task(&NewTask {
                project_id: self.project.id,
                title: title.into(),
                ..Default::default()
            })
            .unwrap()
    }

    pub(super) fn task(&self, id: TaskId) -> nudo_core::model::Task {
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
    assert_eq!(reverted(&s.client, &undo).unwrap().completed_at, Some(at));

    // Done by mistake, then undone: open again.
    let undo = Undo::Done {
        id: task.id,
        completed_at: None,
    };
    assert_eq!(reverted(&s.client, &undo).unwrap().completed_at, None);
}

#[test]
fn undoing_a_delete_restores_the_task() {
    let s = server();
    let task = s.add("oops");
    s.client.delete_task(task.id).unwrap();
    assert_eq!(
        s.client.task(&task.id.to_string()).unwrap_err().code(),
        "not_found"
    );

    let restored = reverted(&s.client, &entry(task.id)).unwrap();
    assert_eq!(restored.id, task.id);
    assert!(s.client.task(&task.id.to_string()).is_ok());
}

#[test]
fn undoing_a_change_of_parent() {
    let s = server();
    let parent = s.add("parent");
    let task = s.add("child");
    let patch = TaskPatch {
        parent_id: Some(Some(parent.id)),
        ..Default::default()
    };
    s.client.edit_task(&task.id.to_string(), &patch).unwrap();

    let out = Undo::Reparented {
        id: task.id,
        parent: None,
    };
    assert_eq!(reverted(&s.client, &out).unwrap().parent_id, None);
    let back = Undo::Reparented {
        id: task.id,
        parent: Some(parent.id),
    };
    assert_eq!(
        reverted(&s.client, &back).unwrap().parent_id,
        Some(parent.id)
    );
}

/// The store's own refusal of a task with a completed subtask, as the real server words
/// it, is the one that gets translated.
#[test]
fn a_task_with_a_completed_subtask_cannot_be_reparented_and_says_so_translated() {
    use crate::tui::runtime::effect::translated_reparent_error;
    let s = server();
    let parent = s.add("parent");
    let task = s.add("has a subtask");
    let sub = s
        .client
        .add_task(&NewTask {
            project_id: s.project.id,
            parent_id: Some(task.id),
            title: "done long ago".into(),
            ..Default::default()
        })
        .unwrap();
    s.client.complete(sub.id, None).unwrap();
    let patch = TaskPatch {
        parent_id: Some(Some(parent.id)),
        ..Default::default()
    };
    let error = s
        .client
        .edit_task(&task.id.to_string(), &patch)
        .unwrap_err();
    assert_eq!(
        translated_reparent_error(error, Some(parent.id)).to_string(),
        "That task has subtasks, so it cannot become one"
    );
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
    assert_eq!(
        reverted(&s.client, &moved).unwrap().project_id,
        s.project.id
    );
    let due = Undo::Due {
        id: task.id,
        due: None,
        time: None,
    };
    assert_eq!(reverted(&s.client, &due).unwrap().due_date, None);
    let due = Undo::Due {
        id: task.id,
        due: Some(day("2026-11-02")),
        time: None,
    };
    assert_eq!(
        reverted(&s.client, &due).unwrap().due_date,
        Some(day("2026-11-02"))
    );
}

/// A session over the server: the app as `load` fills it.
pub(super) fn session(s: &Server) -> App {
    let mut app = App::new(None, day(TODAY), "test".into());
    crate::tui::load(&s.client, &mut app).unwrap();
    app
}

/// Runs the effect that `make` builds from the app, as the TUI does; no effect here opens
/// an editor.
pub(super) fn run(s: &Server, app: &mut App, make: impl FnOnce(&App) -> Effect) {
    let effect = make(app);
    crate::tui::apply(&s.client, app, effect, |_, _| {
        panic!("no editor in these tests")
    });
}

/// Presses `u`, and runs the undo it asks for, if any.
pub(super) fn press_u(s: &Server, app: &mut App) {
    if let Some(effect) = app.handle_key(key(KeyCode::Char('u'))) {
        run(s, app, |_| effect);
    }
}

pub(super) fn status(app: &App) -> (&str, bool) {
    let status = app.chrome().status().expect("a message in the footer");
    (&status.text, status.error)
}

#[test]
fn changes_record_what_reverts_them() {
    let s = server();
    let task = s.add("recorded");
    let mut app = session(&s);

    run(&s, &mut app, |app| Effect::set_done(app, task.id, true));
    assert_eq!(
        app.session().undo(),
        [Undo::Done {
            id: task.id,
            completed_at: None
        }]
    );
    assert_eq!(status(&app), ("Done: recorded, u to undo", false));

    run(&s, &mut app, |app| Effect::set_done(app, task.id, false));
    let Some(Undo::Done {
        completed_at: Some(_),
        ..
    }) = app.session().undo().last()
    else {
        panic!("{:?}", app.session().undo());
    };
    assert_eq!(status(&app), ("Reopened: recorded, u to undo", false));

    // From here on, what each change adds after the entries before it.
    let before = app.session().undo().len();
    run(&s, &mut app, |app| {
        Effect::set_due(app, task.id, Some(day("2026-10-30")))
    });
    assert_eq!(
        app.session().undo()[before..],
        [Undo::Due {
            id: task.id,
            due: None,
            time: None,
        }]
    );
    assert_eq!(status(&app), ("Due 2026-10-30, u to undo", false));
    // The same date again changes nothing, so there is nothing to undo.
    run(&s, &mut app, |app| {
        Effect::set_due(app, task.id, Some(day("2026-10-30")))
    });
    assert_eq!(app.session().undo().len(), before + 1);
    run(&s, &mut app, |app| Effect::set_due(app, task.id, None));
    assert_eq!(
        app.session().undo().last(),
        Some(&Undo::Due {
            id: task.id,
            due: Some(day("2026-10-30")),
            time: None,
        })
    );
    assert_eq!(status(&app), ("Due date cleared, u to undo", false));

    // The keys `t` and `+` record the same entry, and none when the date stays.
    let before = app.session().undo().len();
    run(&s, &mut app, |app| {
        Effect::set_due(app, task.id, Some(day("2026-10-20")))
    });
    assert_eq!(
        app.session().undo()[before..],
        [Undo::Due {
            id: task.id,
            due: None,
            time: None,
        }]
    );
    assert_eq!(status(&app), ("Due 2026-10-20, u to undo", false));
    run(&s, &mut app, |app| {
        Effect::set_due(app, task.id, Some(day("2026-10-20")))
    });
    assert_eq!(app.session().undo().len(), before + 1);

    let before = app.session().undo().len();
    run(&s, &mut app, |app| {
        Effect::move_to(app, task.id, s.project.id)
    });
    assert_eq!(
        app.session().undo().len(),
        before,
        "moving to its own project is no change"
    );
    run(&s, &mut app, |app| {
        Effect::move_to(app, task.id, s.other.id)
    });
    assert_eq!(
        app.session().undo()[before..],
        [Undo::Moved {
            id: task.id,
            project: s.project.id
        }]
    );

    let before = app.session().undo().len();
    run(&s, &mut app, |_| Effect::Delete(task.id));
    assert_eq!(
        app.session().undo()[before..],
        [Undo::Deleted { id: task.id }]
    );
    assert_eq!(status(&app), ("Deleted, u to undo", false));
}

#[test]
fn a_failed_change_records_nothing() {
    let s = server();
    let task = s.add("gone");
    let mut app = session(&s);
    s.client.delete_task(task.id).unwrap();

    run(&s, &mut app, |app| Effect::set_done(app, task.id, true));
    assert_eq!(app.session().undo(), []);
    assert!(status(&app).1);
}

#[test]
fn several_undos_walk_back_through_the_changes() {
    let s = server();
    let task = s.add("walks back");
    let mut app = session(&s);
    run(&s, &mut app, |app| Effect::set_done(app, task.id, true));
    run(&s, &mut app, |app| {
        Effect::set_due(app, task.id, Some(day("2026-10-30")))
    });
    run(&s, &mut app, |app| {
        Effect::move_to(app, task.id, s.other.id)
    });
    assert_eq!(app.session().undo().len(), 3);

    press_u(&s, &mut app);
    assert_eq!(status(&app), ("Undone: move, u to undo more", false));
    assert_eq!(app.session().undo().len(), 2);
    assert_eq!(s.task(task.id).project_id, s.project.id);

    press_u(&s, &mut app);
    assert_eq!(status(&app), ("Undone: due date, u to undo more", false));
    assert_eq!(s.task(task.id).due_date, None);

    press_u(&s, &mut app);
    assert_eq!(status(&app), ("Undone: done", false));
    assert_eq!(app.session().undo(), []);
    assert!(!s.task(task.id).is_completed());

    press_u(&s, &mut app);
    assert_eq!(status(&app), ("Nothing to undo", false));
}

#[test]
fn undoing_a_delete_selects_the_task_again() {
    let s = server();
    let task = s.add("comes back");
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    run(&s, &mut app, |_| Effect::Delete(task.id));
    assert!(app.task(task.id).is_none());

    press_u(&s, &mut app);
    assert_eq!(status(&app), ("Undone: delete", false));
    assert_eq!(app.selected_task().map(|t| t.id), Some(task.id));
}

#[test]
fn a_failed_undo_is_reported_and_keeps_the_entry() {
    let s = server();
    let task = s.add("deleted elsewhere");
    let mut app = session(&s);
    run(&s, &mut app, |app| Effect::set_done(app, task.id, true));
    run(&s, &mut app, |app| {
        Effect::set_due(app, task.id, Some(day("2026-10-30")))
    });
    s.client.delete_task(task.id).unwrap();

    press_u(&s, &mut app);
    assert!(status(&app).1);
    assert_eq!(
        app.session().undo().len(),
        2,
        "the failed entry stays for another try"
    );
    let entry = app.session().undo().last().cloned().unwrap();
    assert_eq!(
        app.handle_key(key(KeyCode::Char('u'))),
        Some(Effect::Undo { entry, last: false })
    );
}

#[test]
fn a_failed_undo_goes_back_under_the_entries_pushed_meanwhile() {
    let mut f = fixture();
    let (a, b, c) = (
        entry(TaskId::now_v7()),
        entry(TaskId::now_v7()),
        entry(f.late),
    );
    f.app.push_undo(a.clone());
    f.app.push_undo(b.clone());

    let effect = f.app.handle_key(key(KeyCode::Char('u'))).unwrap();
    assert_eq!(
        effect,
        Effect::Undo {
            entry: b.clone(),
            last: false
        }
    );
    let pending = write::begin(&mut f.app, &effect);
    assert_eq!(f.app.session().undo(), std::slice::from_ref(&a));
    f.app.push_undo(c.clone());

    let failed = Err(crate::error::Error::Invalid("gone".into()));
    assert!(write::finish(&mut f.app, &pending, failed, true).is_none());
    assert_eq!(f.app.session().undo(), [a, b, c]);
}

#[test]
fn restoring_an_undo_at_the_limit_forgets_the_oldest() {
    let mut f = fixture();
    let first = entry(TaskId::now_v7());
    f.app.push_undo(first.clone());
    for _ in 1..undo::LIMIT {
        f.app.push_undo(entry(f.late));
    }
    f.app.restore_undo(entry(f.today), 1);
    assert_eq!(f.app.session().undo().len(), undo::LIMIT);
    assert!(!f.app.session().undo().contains(&first));
    assert_eq!(f.app.session().undo()[0], entry(f.today));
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
    assert_eq!(reverted(&s.client, &done).unwrap_err().code(), "not_found");
    let due = Undo::Due {
        id: task.id,
        due: None,
        time: None,
    };
    assert_eq!(reverted(&s.client, &due).unwrap_err().code(), "not_found");

    // Deleted from another client with its project: nothing to restore.
    s.client.delete_project(s.project.id).unwrap();
    assert_eq!(
        reverted(&s.client, &entry(task.id)).unwrap_err().code(),
        "not_found"
    );
    let moved = Undo::Moved {
        id: TaskId::now_v7(),
        project: s.other.id,
    };
    assert_eq!(reverted(&s.client, &moved).unwrap_err().code(), "not_found");
}

/// What `u` puts back of a task: its completion, its due date, its project, and the task
/// itself after a delete.
type Restorable = (
    Option<DateTime<Utc>>,
    Option<NaiveDate>,
    ProjectId,
    Option<DateTime<Utc>>,
);

fn restorable(task: &Task) -> Restorable {
    (
        task.completed_at,
        task.due_date,
        task.project_id,
        task.deleted_at,
    )
}

/// A change to the task of this id: an effect, or keys that make one.
type Change<'a> = dyn Fn(TaskId, &mut App) -> Effect + 'a;

#[test]
fn undoing_every_change_puts_the_task_back() {
    let s = server();
    let task = s.add("comes back");
    let dated = s
        .client
        .add_task(&NewTask {
            project_id: s.project.id,
            title: "dated".into(),
            due_date: Some(day("2026-10-25")),
            ..Default::default()
        })
        .unwrap();
    let finished = s.add("done days ago");
    let at = Utc::now() - Duration::days(3);
    let completion = Completion {
        completed_at: Some(at),
    };
    s.client.complete(finished.id, Some(&completion)).unwrap();
    let mut app = session(&s);
    // Every task in sight, the one completed days ago too.
    app.handle_key(key(KeyCode::Char('3')));
    app.handle_key(key(KeyCode::Char('c')));
    crate::tui::load(&s.client, &mut app).unwrap();
    assert!(app.task(finished.id).is_some());

    let press = |code| {
        move |id, app: &mut App| {
            select(app, id);
            app.handle_key(key(code)).expect("a change")
        }
    };
    let changes: [(&str, TaskId, &Change<'_>); 8] = [
        ("done", task.id, &|id, app| Effect::set_done(app, id, true)),
        ("reopen", finished.id, &|id, app| {
            Effect::set_done(app, id, false)
        }),
        ("due set", task.id, &|id, app| {
            Effect::set_due(app, id, Some(day("2026-10-30")))
        }),
        ("due cleared", dated.id, &|id, app| {
            Effect::set_due(app, id, None)
        }),
        ("t", task.id, &press(KeyCode::Char('t'))),
        ("+", dated.id, &press(KeyCode::Char('+'))),
        ("move", task.id, &|id, app| {
            Effect::move_to(app, id, s.other.id)
        }),
        ("delete", task.id, &|id, _| Effect::Delete(id)),
    ];
    for (what, id, change) in changes {
        let before = restorable(&s.task(id));
        let effect = change(id, &mut app);
        run(&s, &mut app, |_| effect);
        assert_eq!(app.session().undo().len(), 1, "{what} records one entry");

        press_u(&s, &mut app);
        assert_eq!(
            status(&app),
            (format!("Undone: {}", undone(what)).as_str(), false)
        );
        assert!(
            app.session().undo().is_empty(),
            "{what}: undoing records nothing"
        );
        assert_eq!(restorable(&s.task(id)), before, "{what}");
    }
}

/// What the footer calls the change undone.
fn undone(change: &str) -> &str {
    match change {
        "done" | "reopen" => "done",
        "move" => "move",
        "delete" => "delete",
        _ => "due date",
    }
}

#[test]
fn a_stale_copy_does_not_turn_another_change_into_an_undo() {
    let s = server();
    let task = s.add("changed elsewhere");
    let mut app = session(&s);
    // Another client dates it, behind the app's back.
    let patch = TaskPatch {
        due_date: Some(Some(day("2026-11-02"))),
        ..Default::default()
    };
    s.client.edit_task(&task.id.to_string(), &patch).unwrap();
    assert_eq!(
        app.task(task.id).unwrap().due_date,
        None,
        "the copy is stale"
    );

    run(&s, &mut app, |_| {
        Effect::SetTitle(task.id, "renamed".into())
    });
    assert!(app.session().undo().is_empty(), "a title is not taken back");

    // Stale again, and moved: only the move is taken back.
    let patch = TaskPatch {
        due_date: Some(Some(day("2026-11-03"))),
        ..Default::default()
    };
    s.client.edit_task(&task.id.to_string(), &patch).unwrap();
    run(&s, &mut app, |app| {
        Effect::move_to(app, task.id, s.other.id)
    });
    assert_eq!(
        app.session().undo(),
        [Undo::Moved {
            id: task.id,
            project: s.project.id
        }]
    );
    press_u(&s, &mut app);
    let now = s.task(task.id);
    assert_eq!(now.project_id, s.project.id);
    assert_eq!(
        now.due_date,
        Some(day("2026-11-03")),
        "the other client's date stays"
    );
}
