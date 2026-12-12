//! What the footer says once an effect has run: the worker brings back a typed result,
//! and the main thread puts it into words (`write::feedback_text`).

use nudo_core::api::Anchor;

use super::undo::{Server, press_u, run, server, session, status};
use super::*;
use crate::tui::runtime::effect::Feedback;
use crate::tui::runtime::write::feedback_text;
use crate::tui::shared::effect::Effect;
use crate::tui::shared::undo::Undo;

/// The footer after `effect`, run as the TUI runs it.
fn footer_after(s: &Server, app: &mut App, make: impl FnOnce(&App) -> Effect) -> String {
    run(s, app, make);
    let (text, error) = status(app);
    assert!(!error, "{text}");
    text.to_string()
}

#[test]
fn every_effect_says_what_it_did() {
    let s = server();
    let task = s.add("milk");
    let other = s.other.id;
    let mut app = session(&s);
    let mut says = |make: &dyn Fn(&App) -> Effect| footer_after(&s, &mut app, make);

    assert_eq!(
        says(&|app| Effect::set_done(app, task.id, true)),
        "Done: milk, u to undo"
    );
    assert_eq!(
        says(&|app| Effect::set_done(app, task.id, false)),
        "Reopened: milk, u to undo"
    );
    assert_eq!(
        says(&|app| Effect::set_due(app, task.id, Some(day("2026-10-30")))),
        "Due 2026-10-30, u to undo"
    );
    assert_eq!(
        says(&|app| Effect::set_due(app, task.id, None)),
        "Due date cleared, u to undo"
    );
    assert_eq!(
        says(&|app| Effect::set_due_at(app, task.id, Some(day("2026-10-31")), Some(time(9, 30)))),
        "Due 2026-10-31 09:30, u to undo"
    );
    assert_eq!(
        says(&|app| Effect::set_due_at(app, task.id, Some(day("2026-10-31")), Some(time(10, 0)))),
        "Due 2026-10-31 10:00, u to undo"
    );
    // A date alone keeps the time the task has.
    assert_eq!(
        says(&|app| Effect::set_due(app, task.id, Some(day("2026-11-01")))),
        "Due 2026-11-01 10:00, u to undo"
    );
    assert_eq!(
        says(&|_| Effect::SetStage {
            id: task.id,
            stage: Some(nudo_core::model::StageId::OPEN),
            issue: None,
        }),
        "Handed to agents (open)"
    );
    assert_eq!(
        says(&|_| Effect::SetStage {
            id: task.id,
            stage: None,
            issue: None,
        }),
        "Taken back from agents"
    );
    assert_eq!(
        says(&|_| notes_effect(task.id, "call Ana", "")),
        "Notes saved"
    );
    assert_eq!(
        says(&|app| Effect::move_to(app, task.id, other)),
        "Moved to /tmp/two, u to undo"
    );
    assert_eq!(says(&|_| Effect::Delete(task.id)), "Deleted, u to undo");
    let added = says(&|_| Effect::Add {
        project: Some(s.project.id),
        parent: None,
        title: "bread".into(),
        due: None,
        labels: Vec::new(),
    });
    assert_eq!(added, format!("Added {}", app_added_id(&s, "bread")));
    assert_eq!(
        says(&|_| Effect::RenameProject(other, "groceries".into())),
        "Renamed to groceries"
    );
    // Its only task is deleted: with nothing to lose, it goes without asking.
    assert_eq!(
        says(&|app| Effect::AskDeleteProject {
            id: other,
            name: app.project_name(other).into_owned(),
        }),
        "Deleted groceries"
    );
    let project = s.project.id;
    assert_eq!(
        says(&|app| Effect::DeleteProject {
            id: project,
            name: app.project_name(project).into_owned(),
        }),
        "Deleted /tmp/one"
    );
}

/// The short id of the task called `title` on the server.
fn app_added_id(s: &Server, title: &str) -> String {
    let filter = nudo_core::model::TaskFilter {
        status: nudo_core::model::StatusFilter::All,
        ..Default::default()
    };
    let tasks = s.client.tasks(&filter).unwrap();
    let task = tasks.iter().find(|t| t.title == title).expect("added");
    task.short_id()
}

#[test]
fn undoing_says_what_it_took_back_and_whether_more_is_left() {
    let s = server();
    let task = s.add("milk");
    let mut app = session(&s);
    run(&s, &mut app, |app| Effect::set_done(app, task.id, true));
    run(&s, &mut app, |_| Effect::Delete(task.id));

    press_u(&s, &mut app);
    assert_eq!(status(&app), ("Undone: delete, u to undo more", false));
    press_u(&s, &mut app);
    assert_eq!(status(&app), ("Undone: done", false));
}

/// What says nothing leaves the footer as the key left it. Moving and marking done say
/// "u to undo" even when there is nothing to undo, as they always have.
#[test]
fn effects_that_say_nothing_and_the_ones_that_always_offer_undo() {
    let s = server();
    let task = s.add("milk");
    let second = s.add("bread");
    let mut app = session(&s);
    let quiet: [&dyn Fn(&App) -> Effect; 3] = [
        &|_| Effect::SetTitle(task.id, "oat milk".into()),
        &|_| Effect::Reorder(second.id, Anchor::After(task.id)),
        // The date it already has.
        &|app| Effect::set_due(app, task.id, None),
    ];
    for make in quiet {
        app.set_status("before", false);
        let effect = make(&app);
        run(&s, &mut app, |_| effect.clone());
        assert_eq!(status(&app), ("before", false), "{effect:?}");
    }
    assert_eq!(app.session().undo(), []);

    // To the project it is in: nothing to undo, but it says so all the same.
    run(&s, &mut app, |app| {
        Effect::move_to(app, task.id, s.project.id)
    });
    assert_eq!(status(&app), ("Moved to /tmp/one, u to undo", false));
    assert_eq!(app.session().undo(), []);
    // A task the app has not loaded: nothing recorded, the same words.
    let unseen = s.add("unseen");
    run(&s, &mut app, |app| {
        assert!(app.task(unseen.id).is_none());
        Effect::set_done(app, unseen.id, true)
    });
    assert_eq!(status(&app), ("Done: unseen, u to undo", false));
    assert_eq!(app.session().undo(), []);
}

#[test]
fn every_feedback_has_its_words() {
    let (id, project) = (TaskId::now_v7(), ProjectId::now_v7());
    for (feedback, text) in [
        (Feedback::Done("milk".into()), "Done: milk, u to undo"),
        (
            Feedback::Reopened("milk".into()),
            "Reopened: milk, u to undo",
        ),
        (Feedback::Added("a1b2c3".into()), "Added a1b2c3"),
        (
            Feedback::DueSet {
                date: day("2026-10-30"),
                time: None,
            },
            "Due 2026-10-30, u to undo",
        ),
        (
            Feedback::DueSet {
                date: day("2026-10-30"),
                time: Some(time(9, 30)),
            },
            "Due 2026-10-30 09:30, u to undo",
        ),
        (Feedback::DueCleared, "Due date cleared, u to undo"),
        (Feedback::NotesSaved, "Notes saved"),
        (
            Feedback::Commented {
                ready: false,
                released: false,
            },
            "Comment added",
        ),
        (
            Feedback::Commented {
                ready: true,
                released: false,
            },
            "Comment added. The task is ready: press o to send it back to open",
        ),
        (
            Feedback::Commented {
                ready: false,
                released: true,
            },
            "Reply sent: no questions left, the task goes back to open",
        ),
        (
            Feedback::StageOpen {
                issue: Some("issues/588".into()),
            },
            "Handed to agents (open); its issue issues/588 is still open on the forge",
        ),
        (
            Feedback::StageHeld,
            "Back in needs-input: it has open questions",
        ),
        (Feedback::CommentEdited, "Comment edited"),
        (Feedback::CommentDeleted, "Comment deleted"),
        (Feedback::DependencyAdded, "Dependency added"),
        (Feedback::DependencyRemoved, "Dependency removed"),
        (Feedback::Moved("two".into()), "Moved to two, u to undo"),
        (
            Feedback::Nested("big one".into()),
            "Now a subtask of “big one”, u to undo",
        ),
        (Feedback::Unnested, "Now a top-level task, u to undo"),
        (Feedback::Deleted, "Deleted, u to undo"),
        (
            Feedback::Undone {
                what: Undo::Due {
                    id,
                    due: None,
                    time: None,
                },
                more: false,
            },
            "Undone: due date",
        ),
        (
            Feedback::Undone {
                what: Undo::Moved { id, project },
                more: true,
            },
            "Undone: move, u to undo more",
        ),
        (Feedback::ProjectRenamed("two".into()), "Renamed to two"),
        (Feedback::ProjectDeleted("two".into()), "Deleted two"),
    ] {
        assert_eq!(feedback_text(&feedback), text, "{feedback:?}");
    }
}

/// The store counts every subtask, loaded or not: its refusal is shown in the user's
/// language, and any other error passes untouched.
#[test]
fn the_refusal_of_a_task_with_subtasks_is_translated() {
    use crate::error::Error;
    use crate::tui::runtime::effect::translated_reparent_error;
    let api = |message: &str| Error::Api {
        code: "invalid".into(),
        message: message.into(),
        subject: None,
        reason: None,
    };
    let refused = api("a task with subtasks cannot become a subtask");
    let parent = Some(TaskId::now_v7());
    assert_eq!(
        translated_reparent_error(refused, parent).to_string(),
        "That task has subtasks, so it cannot become one"
    );
    let wrong_code = Error::Api {
        code: "not_found".into(),
        message: "a task with subtasks cannot become a subtask".into(),
        subject: None,
        reason: None,
    };
    assert_eq!(
        translated_reparent_error(wrong_code, parent).to_string(),
        "a task with subtasks cannot become a subtask"
    );
    let other = api("a task cannot be its own parent");
    assert_eq!(
        translated_reparent_error(other, parent).to_string(),
        "a task cannot be its own parent"
    );
    let top = api("a task with subtasks cannot become a subtask");
    assert_eq!(
        translated_reparent_error(top, None).to_string(),
        "a task with subtasks cannot become a subtask"
    );
}

/// An older nudod ignores `parent_id` and answers with success: the effect fails rather
/// than telling the move was made.
#[test]
fn an_answer_that_kept_the_parent_is_an_old_nudod() {
    use crate::tui::runtime::effect::ensure_reparented;
    let f = fixture();
    let child = f.app.task(f.child).unwrap();
    assert!(ensure_reparented(child.parent_id, child).is_ok());
    assert!(matches!(
        ensure_reparented(None, child),
        Err(crate::error::Error::Invalid(_))
    ));
    let error = ensure_reparented(Some(f.late), child).unwrap_err();
    assert_eq!(
        error.to_string(),
        "This nudod does not support changing the parent; update it"
    );
}
