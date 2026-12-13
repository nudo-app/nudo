//! A task edited in its own row of the list, as the draft of a new task (ADR 0151): `e` on
//! the list turns the row into the draft, with its date and label buttons, and `enter`
//! saves in one write what changed.

use nudo_core::model::TaskPatch;

use super::label_toggles::offer;
use super::undo::{run, server, session, status};
use super::*;
use crate::tui::app::Chip;
use crate::tui::shared::effect::DueChange;
use crate::tui::shared::undo::Undo;

const SIZE: (u16, u16) = (100, 20);

fn press(f: &mut Fixture, code: KeyCode) -> Option<Effect> {
    let effect = f.app.handle_key(key(code));
    render(&mut f.app, SIZE.0, SIZE.1);
    effect
}

/// `e` on `id` in the list, with the labels `offered` answered by the server.
fn editing(id: impl FnOnce(&Fixture) -> TaskId, offered: &[(&str, u64)]) -> Fixture {
    let mut f = fixture();
    let id = id(&f);
    select(&mut f.app, id);
    let asked = press(&mut f, KeyCode::Char('e'));
    assert_eq!(
        asked,
        Some(Effect::AskProjectLabels {
            project: Some(f.nudo)
        })
    );
    offer(&mut f.app, Some(f.nudo), offered);
    render(&mut f.app, SIZE.0, SIZE.1);
    f
}

fn with_labels(f: &mut Fixture, id: TaskId, names: &[&str]) {
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == id).unwrap();
    task.labels = (names.iter())
        .map(|name| label(name, "d93f0b", task.project_id))
        .collect();
    set_tasks(&mut f.app, tasks);
}

fn text(f: &Fixture) -> String {
    match f.app.modal() {
        Modal::Input(input) => input.field.text().to_string(),
        other => panic!("unexpected {other:?}"),
    }
}

fn is_edit(f: &Fixture) -> bool {
    matches!(f.app.modal(), Modal::Input(i) if matches!(i.kind, InputKind::Edit { .. }))
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_string()).collect()
}

/// Moves the focus to the button `chip` of the row and presses `space` on it.
fn press_chip(f: &mut Fixture, chip: &Chip) {
    press(f, KeyCode::Tab);
    for _ in 0..20 {
        if matches!(f.app.modal(), Modal::Input(i) if i.chip_focus() == Some(chip)) {
            press(f, KeyCode::Char(' '));
            return;
        }
        press(f, KeyCode::Tab);
    }
    panic!("no button {chip:?}");
}

#[test]
fn e_opens_the_row_with_the_title_the_date_and_the_labels() {
    let mut f = fixture();
    let today = f.today;
    with_labels(&mut f, today, &["bug"]);
    select(&mut f.app, f.today);
    assert_eq!(
        press(&mut f, KeyCode::Char('e')),
        Some(Effect::AskProjectLabels {
            project: Some(f.nudo)
        })
    );
    assert_eq!(text(&f), "due today @today");
    let Modal::Input(input) = f.app.modal() else {
        panic!("no input");
    };
    let draft = input.draft().unwrap();
    assert_eq!(
        (draft.chosen.clone(), draft.pinned.clone()),
        (names(&["bug"]), names(&["bug"]))
    );
    let screen = f.screen();
    assert!(screen.contains("○ due today @today"), "{screen}");
    assert!(!screen.contains('⏶'), "{screen}");

    // Another date is written as an ISO date, and the time is not in the text.
    f.app.handle_key(key(KeyCode::Esc));
    select(&mut f.app, f.later);
    press(&mut f, KeyCode::Char('e'));
    assert_eq!(text(&f), "next week @2026-10-24");
    f.app.handle_key(key(KeyCode::Esc));
    select(&mut f.app, f.child);
    press(&mut f, KeyCode::Char('e'));
    assert_eq!(text(&f), "a subtask");
}

#[test]
fn enter_with_no_change_closes_without_writing() {
    let mut f = editing(|f| f.late, &[]);
    assert_eq!(text(&f), "late one @2026-10-15");
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn enter_saves_only_what_changed_in_one_write() {
    let mut f = editing(|f| f.late, &[]);
    type_text(&mut f.app, "");
    f.app.handle_key(key(KeyCode::Home));
    type_text(&mut f.app, "very ");
    let before = f.app.task(f.late).cloned();
    assert_eq!(
        press(&mut f, KeyCode::Enter),
        Some(Effect::EditTask {
            id: f.late,
            title: Some("very late one".into()),
            due: None,
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            before,
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn a_date_button_changes_the_date_and_deleting_the_at_date_clears_it() {
    let mut f = editing(|f| f.late, &[]);
    press_chip(&mut f, &Chip::Tomorrow);
    assert_eq!(text(&f), "late one @tomorrow");
    let Some(Effect::EditTask { title, due, .. }) = press(&mut f, KeyCode::Enter) else {
        panic!("no write");
    };
    assert_eq!(
        (title, due),
        (None, Some(DueChange::Set(day("2026-10-20"))))
    );

    let mut f = editing(|f| f.later, &[]);
    f.app.handle_key(ctrl('w'));
    assert_eq!(text(&f), "next week ");
    let Some(Effect::EditTask { title, due, .. }) = press(&mut f, KeyCode::Enter) else {
        panic!("no write");
    };
    assert_eq!((title, due), (None, Some(DueChange::Clear)));
}

#[test]
fn a_typed_at_word_is_a_date_as_when_adding() {
    let mut f = editing(|f| f.late, &[]);
    f.app.handle_key(ctrl('w'));
    type_text(&mut f.app, "@fri");
    let Some(Effect::EditTask { due, .. }) = press(&mut f, KeyCode::Enter) else {
        panic!("no write");
    };
    assert_eq!(due, Some(DueChange::Set(day("2026-10-23"))));
}

#[test]
fn the_label_buttons_and_the_popup_add_and_remove_by_name() {
    let mut f = fixture();
    let today = f.today;
    with_labels(&mut f, today, &["bug"]);
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Char('e'));
    offer(&mut f.app, Some(f.nudo), &[("bug", 3), ("ui", 2)]);
    render(&mut f.app, SIZE.0, SIZE.1);
    press_chip(&mut f, &Chip::Label("bug".into()));
    press(&mut f, KeyCode::Right);
    press_chip(&mut f, &Chip::Label("ui".into()));
    let Some(Effect::EditTask {
        title,
        due,
        add_labels,
        remove_labels,
        ..
    }) = press(&mut f, KeyCode::Enter)
    else {
        panic!("no write");
    };
    assert_eq!(title, None);
    assert_eq!(due, None);
    assert_eq!(add_labels, names(&["ui"]));
    assert_eq!(remove_labels, names(&["bug"]));

    // The popup of «more…» writes nothing until the row's `enter`.
    let mut f = fixture();
    select(&mut f.app, f.later);
    press(&mut f, KeyCode::Char('e'));
    offer(&mut f.app, Some(f.nudo), &[("bug", 3)]);
    render(&mut f.app, SIZE.0, SIZE.1);
    press_chip(&mut f, &Chip::More);
    assert!(matches!(f.app.modal(), Modal::AddLabels { .. }));
    type_text(&mut f.app, "brand new");
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert!(is_edit(&f));
    let Some(Effect::EditTask { add_labels, .. }) = press(&mut f, KeyCode::Enter) else {
        panic!("no write");
    };
    assert_eq!(add_labels, names(&["brand new"]));
}

#[test]
fn a_date_that_cannot_be_read_or_an_empty_title_keeps_the_input_open() {
    let mut f = editing(|f| f.later, &[]);
    type_text(&mut f.app, "@zzz");
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert!(is_edit(&f));
    assert!(status(&f.app).1);

    let mut f = editing(|f| f.later, &[]);
    f.app.handle_key(ctrl('u'));
    type_text(&mut f.app, "@today");
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert!(is_edit(&f));
    assert_eq!(
        status(&f.app),
        (fl!("tui-error-title-empty").as_str(), true)
    );
}

#[test]
fn a_title_that_already_ended_in_an_at_word_keeps_it() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.later).unwrap().title = "ping @john".into();
    tasks.iter_mut().find(|t| t.id == f.later).unwrap().due_date = None;
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.later);
    press(&mut f, KeyCode::Char('e'));
    assert_eq!(text(&f), "ping @john");
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert_eq!(*f.app.modal(), Modal::None);

    // A label on it saves without touching the title.
    press(&mut f, KeyCode::Char('e'));
    offer(&mut f.app, Some(f.nudo), &[("bug", 1)]);
    render(&mut f.app, SIZE.0, SIZE.1);
    press_chip(&mut f, &Chip::Label("bug".into()));
    let Some(Effect::EditTask { title, due, .. }) = press(&mut f, KeyCode::Enter) else {
        panic!("no write");
    };
    assert_eq!((title, due), (None, None));

    // A word that was not at the end of the title is a date, as when adding.
    press(&mut f, KeyCode::Char('e'));
    type_text(&mut f.app, " @fri");
    let Some(Effect::EditTask { title, due, .. }) = press(&mut f, KeyCode::Enter) else {
        panic!("no write");
    };
    assert_eq!(
        (title, due),
        (None, Some(DueChange::Set(day("2026-10-23"))))
    );
}

#[test]
fn a_task_that_leaves_the_list_discards_the_edit() {
    let mut f = editing(|f| f.later, &[]);
    type_text(&mut f.app, " more");
    let tasks = (f.app.data().tasks().iter())
        .filter(|t| t.id != f.later)
        .cloned()
        .collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(status(&f.app), (fl!("tui-edit-row-gone").as_str(), true));
}

#[test]
fn a_reload_that_moves_the_task_moves_the_row() {
    let mut f = editing(|f| f.late, &[]);
    type_text(&mut f.app, "");
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.reverse();
    set_tasks(&mut f.app, tasks);
    assert!(is_edit(&f));
    let screen = f.screen();
    assert!(screen.contains("late one @2026-10-15"), "{screen}");
}

#[test]
fn from_the_detail_only_the_title_is_edited_in_the_footer() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.handle_key(key(KeyCode::Char('e'))), None);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Title(f.late)));
    assert_eq!(text(&f), "late one");
}

#[test]
fn a_click_on_a_button_or_the_text_works_as_in_the_draft() {
    let mut f = editing(|f| f.late, &[]);
    let (rect, _) = (f.app.frame_map().add_chips.iter())
        .find(|(_, chip)| *chip == Chip::Tomorrow)
        .cloned()
        .expect("a Tomorrow button");
    click(&mut f.app, (rect.x, rect.y));
    assert_eq!(text(&f), "late one @tomorrow");
    assert!(is_edit(&f));
}

#[test]
fn the_server_gets_one_patch_and_the_date_alone_has_an_undo() {
    let s = server();
    let task = s.add("recorded");
    s.client
        .edit_task(
            &task.id.to_string(),
            &TaskPatch {
                due_date: Some(Some(day("2026-10-30"))),
                due_time: Some(Some(time(9, 30))),
                ..Default::default()
            },
        )
        .unwrap();
    let mut app = session(&s);

    // The date alone: the time stays, there is an undo and the message of `SetDue`.
    run(&s, &mut app, |app| {
        Effect::edit_task(
            app,
            task.id,
            None,
            Some(DueChange::Set(day("2026-11-02"))),
            (Vec::new(), Vec::new()),
        )
    });
    let now = s.task(task.id);
    assert_eq!(
        (now.due_date, now.due_time),
        (Some(day("2026-11-02")), Some(time(9, 30)))
    );
    assert_eq!(
        app.session().undo().last(),
        Some(&Undo::Due {
            id: task.id,
            due: Some(day("2026-10-30")),
            time: Some(time(9, 30)),
        })
    );
    assert_eq!(status(&app), ("Due 2026-11-02 09:30, u to undo", false));

    // The title, the date and the labels together: one write, no undo.
    let undo = app.session().undo().len();
    run(&s, &mut app, |app| {
        Effect::edit_task(
            app,
            task.id,
            Some("renamed".into()),
            Some(DueChange::Set(day("2026-11-05"))),
            (names(&["bug"]), Vec::new()),
        )
    });
    let now = s.task(task.id);
    assert_eq!(now.title, "renamed");
    assert_eq!(now.labels.len(), 1);
    assert_eq!(app.session().undo().len(), undo);

    // The labels alone have the undo of `SetLabels`.
    run(&s, &mut app, |app| {
        Effect::edit_task(app, task.id, None, None, (names(&["ui"]), names(&["bug"])))
    });
    assert!(matches!(
        app.session().undo().last(),
        Some(Undo::Labels { .. })
    ));

    // Clearing the date clears the time too.
    run(&s, &mut app, |app| {
        Effect::edit_task(
            app,
            task.id,
            None,
            Some(DueChange::Clear),
            (Vec::new(), Vec::new()),
        )
    });
    let now = s.task(task.id);
    assert_eq!((now.due_date, now.due_time), (None, None));
}
