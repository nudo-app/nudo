//! Answering an open question of the open task with one of its options (ADR 0103): a
//! click on its button or its digit (`1` to `9`) only picks it, since an answer cannot be
//! taken back, and the send button, or `enter`, writes a reply whose text is the option's,
//! with the app's author.

use nudo_core::model::{Comment, CommentId, StageId};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::app::{App, Focus};
use crate::tui::shared::effect::Effect;

/// The question `question` of the open task, when it still waits for an answer and offers
/// options.
fn open_question(app: &App, question: CommentId) -> Option<&Comment> {
    let open = app.open_task()?;
    (open.open_questions().into_iter()).find(|c| c.id == question && !c.options.is_empty())
}

/// The reply that answers `question` with its option number `option`, counted from 0.
/// `None` when it is not an open question of the open task or has no such option.
pub(super) fn effect(app: &App, question: CommentId, option: usize) -> Option<Effect> {
    let comment = open_question(app, question)?;
    let body = comment.options.get(option)?.clone();
    let task = comment.task_id;
    Some(Effect::AddComment {
        id: task,
        author: app.author().to_string(),
        body,
        reply_to: Some(question),
        ready: app
            .task(task)
            .is_some_and(|t| t.stage == Some(StageId::READY)),
        released: app.task(task).is_some_and(|t| {
            t.stage == Some(StageId::NEEDS_INPUT) && t.open_questions().len() == 1
        }),
    })
}

/// Sends the option picked for `question`, which must still be an open question of the
/// open task, and forgets the pick. `None` when nothing is picked for it.
pub(super) fn send(app: &mut App, question: CommentId) -> Option<Effect> {
    let (picked, option) = app.detail().picked()?;
    if picked != question {
        return None;
    }
    let effect = effect(app, question, option);
    app.unpick_answer();
    effect
}

/// The question highlighted in the detail, when the detail has the keys and no modifier is
/// held.
fn highlighted_question(app: &App, key: KeyEvent) -> Option<CommentId> {
    let held = KeyModifiers::CONTROL | KeyModifiers::ALT;
    if app.focus() != Focus::Detail || key.modifiers.intersects(held) {
        return None;
    }
    app.detail_comment().map(|c| c.id)
}

/// A digit with an open question that has that option highlighted in the open task picks
/// it, as a click on it does. Any other key, and any digit otherwise, is left to switch
/// views.
pub(super) fn digit(app: &mut App, key: KeyEvent) -> bool {
    let KeyCode::Char(c @ '1'..='9') = key.code else {
        return false;
    };
    let Some(question) = highlighted_question(app, key) else {
        return false;
    };
    let option = usize::from(c as u8 - b'1');
    if effect(app, question, option).is_none() {
        return false;
    }
    app.pick_answer(question, option);
    true
}

/// `enter` with an option picked for the highlighted question sends it, as its send button
/// does. `None` for any other key, which is left to the rest.
pub(super) fn enter(app: &mut App, key: KeyEvent) -> Option<Effect> {
    if key.code != KeyCode::Enter {
        return None;
    }
    let question = highlighted_question(app, key)?;
    send(app, question)
}
