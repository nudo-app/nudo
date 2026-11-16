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
        says(&|_| Effect::SetNotes(task.id, "call Ana".into())),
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
            Feedback::DueSet(day("2026-10-30")),
            "Due 2026-10-30, u to undo",
        ),
        (Feedback::DueCleared, "Due date cleared, u to undo"),
        (Feedback::NotesSaved, "Notes saved"),
        (Feedback::Commented, "Comment added"),
        (Feedback::CommentEdited, "Comment edited"),
        (Feedback::CommentDeleted, "Comment deleted"),
        (Feedback::Moved("two".into()), "Moved to two, u to undo"),
        (Feedback::Deleted, "Deleted, u to undo"),
        (
            Feedback::Undone {
                what: Undo::Due { id, due: None },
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
