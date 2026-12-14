//! The text of the notes and comment inputs survives `esc` and a failed write.

use nudo_core::model::CommentId;

use super::undo::{Server, run, server, session, status};
use super::*;
use crate::tui::app::DetailItem;

fn input_kind(app: &App) -> Option<&InputKind> {
    match app.modal() {
        Modal::Input(input) => Some(&input.kind),
        _ => None,
    }
}

fn input_text(app: &App) -> String {
    match app.modal() {
        Modal::Input(input) => input.field.text().to_string(),
        other => panic!("no input open: {other:?}"),
    }
}

fn press(app: &mut App, c: char) -> Option<Effect> {
    app.handle_key(key(KeyCode::Char(c)))
}

fn esc(app: &mut App) {
    assert_eq!(app.handle_key(key(KeyCode::Esc)), None);
}

/// Opens the notes input of the `today` task, types `text` and closes it with `esc`.
fn abandon_notes(f: &mut Fixture, text: &str) {
    select(&mut f.app, f.today);
    press(&mut f.app, 'n');
    type_text(&mut f.app, text);
    esc(&mut f.app);
}

#[test]
fn esc_keeps_the_notes_and_n_brings_them_back() {
    let mut f = fixture();
    abandon_notes(&mut f, "half written");
    assert_eq!(
        status(&f.app),
        ("Draft kept; open it again to continue", false)
    );
    press(&mut f.app, 'n');
    assert_eq!(input_kind(&f.app), Some(&InputKind::Notes(f.today)));
    assert_eq!(input_text(&f.app), "half written");
    assert_eq!(status(&f.app), ("Draft restored", false));
}

#[test]
fn esc_without_changes_or_with_the_text_cleared_leaves_no_draft() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f.app, 'n');
    esc(&mut f.app);
    assert!(!f.app.has_draft(DraftKey::Notes(f.today)));

    abandon_notes(&mut f, "something");
    assert!(f.app.has_draft(DraftKey::Notes(f.today)));
    press(&mut f.app, 'n');
    f.app.handle_key(ctrl('u'));
    esc(&mut f.app);
    assert!(!f.app.has_draft(DraftKey::Notes(f.today)));
    press(&mut f.app, 'n');
    assert_eq!(input_text(&f.app), "");
}

#[test]
fn a_comment_draft_belongs_to_its_task() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    press(&mut f.app, 'C');
    type_text(&mut f.app, "for late");
    esc(&mut f.app);

    select(&mut f.app, f.today);
    press(&mut f.app, 'C');
    assert_eq!(input_text(&f.app), "");
    esc(&mut f.app);

    select(&mut f.app, f.late);
    press(&mut f.app, 'C');
    assert_eq!(input_kind(&f.app), Some(&InputKind::Comment(f.late)));
    assert_eq!(input_text(&f.app), "for late");
}

#[test]
fn a_comment_edit_draft_is_keyed_by_the_comment() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments = ["first", "second"]
        .iter()
        .map(|body| comment(f.today, body, local_noon(TODAY)))
        .collect();
    let ids: Vec<CommentId> = task.comments.iter().map(|c| c.id).collect();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    render(&mut f.app, 127, 50);

    f.app.highlight_item(Some(DetailItem::Comment(ids[0])));
    press(&mut f.app, 'e');
    let first = match input_kind(&f.app) {
        Some(InputKind::EditComment(id)) => *id,
        other => panic!("{other:?}"),
    };
    type_text(&mut f.app, " edited");
    esc(&mut f.app);
    assert!(f.app.has_draft(DraftKey::EditComment(first)));
    let other = ids.iter().find(|id| **id != first).unwrap();
    assert!(!f.app.has_draft(DraftKey::EditComment(*other)));

    f.app.highlight_item(Some(DetailItem::Comment(first)));
    press(&mut f.app, 'e');
    assert!(
        input_text(&f.app).ends_with("edited"),
        "{}",
        input_text(&f.app)
    );
}

#[test]
fn a_successful_enter_drops_the_draft() {
    let s = server();
    let task = s.add("write");
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    select(&mut app, task.id);
    press(&mut app, 'n');
    type_text(&mut app, "saved text");
    let effect = app.handle_key(key(KeyCode::Enter));
    assert!(app.has_draft(DraftKey::Notes(task.id)));
    run(&s, &mut app, |_| effect.unwrap());
    assert!(!app.has_draft(DraftKey::Notes(task.id)));
    assert_eq!(s.task(task.id).notes_md, "saved text");
}

/// Notes the server refuses for being too long, with the task still there.
fn too_long() -> String {
    "x".repeat(nudo_core::model::MAX_NOTES_CHARS + 1)
}

#[test]
fn a_failed_write_keeps_the_text_and_n_brings_it_back() {
    let s = server();
    let task = s.add("refused");
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    select(&mut app, task.id);
    let text = too_long();
    app.store_draft(DraftKey::Notes(task.id), text.clone());
    run(&s, &mut app, |_| notes_effect(task.id, &text, ""));
    let (footer, error) = status(&app);
    assert!(error);
    assert!(
        footer.ends_with("; the text is kept as a draft"),
        "{footer}"
    );
    press(&mut app, 'n');
    assert_eq!(input_text(&app), text);
}

#[test]
fn a_failed_write_of_the_editor_text_keeps_it_as_a_draft() {
    let s = server();
    let task = s.add("refused");
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    select(&mut app, task.id);
    let text = too_long();
    let effect =
        crate::tui::runtime::write::from_editor(&mut app, InEditor::Notes(task.id), |_, _| {
            Ok(Some(text.clone()))
        });
    run(&s, &mut app, |_| effect.unwrap());
    assert!(status(&app).0.ends_with("; the text is kept as a draft"));
    press(&mut app, 'n');
    assert_eq!(input_text(&app), text);
}

#[test]
fn a_draft_equal_to_the_saved_notes_is_dropped_silently() {
    let mut f = fixture();
    abandon_notes(&mut f, "same");
    // The notes became what the draft says, as when a write whose answer was lost landed.
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = "same".into();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    press(&mut f.app, 'n');
    assert_eq!(input_text(&f.app), "same");
    assert!(!f.app.has_draft(DraftKey::Notes(f.today)));
    assert!(f.app.chrome().status().is_none());
}

#[test]
fn a_draft_with_line_breaks_reopens_in_the_input_and_the_editor_ignores_it() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = "one\ntwo".into();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    assert_eq!(
        press(&mut f.app, 'n'),
        Some(Effect::EditInEditor(InEditor::Notes(f.today)))
    );
    f.app
        .store_draft(DraftKey::Notes(f.today), "draft\nlines".into());
    assert_eq!(press(&mut f.app, 'n'), None);
    assert_eq!(input_text(&f.app), "draft\nlines");
    esc(&mut f.app);
    assert_eq!(
        press(&mut f.app, 'N'),
        Some(Effect::EditInEditor(InEditor::Notes(f.today)))
    );
}

/// Another client sets the notes of the task behind the app's back.
fn change_notes_elsewhere(s: &Server, id: TaskId, notes: &str) {
    let patch = nudo_core::model::TaskPatch {
        notes_md: Some(notes.into()),
        ..Default::default()
    };
    s.client.edit_task(&id.to_string(), &patch).unwrap();
}

/// A session with `a` and `n` typed on a fresh task, and the effect of `enter`.
fn typed_notes(s: &Server, text: &str) -> (App, TaskId, Effect) {
    let task = s.add("shared");
    let mut app = session(s);
    app.handle_key(key(KeyCode::Char('3')));
    select(&mut app, task.id);
    press(&mut app, 'n');
    type_text(&mut app, text);
    let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
    (app, task.id, effect)
}

#[test]
fn the_notes_save_carries_the_hash_of_the_notes_it_opened_over() {
    let s = server();
    let (_, id, effect) = typed_notes(&s, "mine");
    assert_eq!(effect, notes_effect(id, "mine", ""));
}

#[test]
fn notes_changed_elsewhere_are_not_overwritten_and_the_text_stays_a_draft() {
    let s = server();
    let (mut app, id, effect) = typed_notes(&s, "mine");
    change_notes_elsewhere(&s, id, "theirs");
    run(&s, &mut app, |_| effect);

    let (footer, error) = status(&app);
    assert!(error);
    assert!(footer.starts_with("The notes changed while"), "{footer}");
    assert_eq!(s.task(id).notes_md, "theirs");
    assert!(app.has_draft(DraftKey::Notes(id)));
    assert_eq!(app.notes_base(id), None);

    // Opening again brings the draft, over the notes as they are now.
    crate::tui::load(&s.client, &mut app).unwrap();
    select(&mut app, id);
    press(&mut app, 'n');
    assert_eq!(input_text(&app), "mine");
    let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
    assert_eq!(effect, notes_effect(id, "mine", "theirs"));
    run(&s, &mut app, |_| effect);
    assert_eq!(s.task(id).notes_md, "mine");
    assert!(!app.has_draft(DraftKey::Notes(id)));
    assert_eq!(app.notes_base(id), None);
}

#[test]
fn a_live_update_of_the_notes_does_not_move_the_base() {
    let s = server();
    let (mut app, id, effect) = typed_notes(&s, "mine");
    change_notes_elsewhere(&s, id, "theirs");
    // The app learns of the change before the save goes out.
    crate::tui::load(&s.client, &mut app).unwrap();
    run(&s, &mut app, |_| effect);
    assert_eq!(s.task(id).notes_md, "theirs");
    assert!(status(&app).0.starts_with("The notes changed while"));
}

#[test]
fn the_editor_save_is_checked_against_the_notes_it_opened() {
    let s = server();
    let task = s.add("shared");
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    select(&mut app, task.id);
    let effect =
        crate::tui::runtime::write::from_editor(&mut app, InEditor::Notes(task.id), |_, _| {
            Ok(Some("edited".into()))
        })
        .unwrap();
    assert_eq!(effect, notes_effect(task.id, "edited", ""));
    change_notes_elsewhere(&s, task.id, "theirs");
    run(&s, &mut app, |_| effect);
    assert_eq!(s.task(task.id).notes_md, "theirs");
    assert!(app.has_draft(DraftKey::Notes(task.id)));
}
