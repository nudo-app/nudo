//! Answering an open question of the open task with one of its options (ADR 0103): a
//! click on its button answers at once, and its digit (`1` to `9`) asks first, because the
//! digits `1` to `4` switch views and an answer cannot be taken back. Either writes a reply
//! whose text is the option's, with the app's author.

use nudo_core::model::{Comment, CommentId, Stage, short_id};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::app::{App, Focus};
use crate::tui::components::confirm::Confirm;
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
            .is_some_and(|t| t.stage == Some(Stage::Ready)),
    })
}

/// A digit with an open question that has that option highlighted in the open task: asks
/// whether to answer it, and says so. Any other key, and any digit otherwise, is left to
/// switch views.
pub(super) fn digit(app: &mut App, key: KeyEvent) -> bool {
    let KeyCode::Char(c @ '1'..='9') = key.code else {
        return false;
    };
    let held = KeyModifiers::CONTROL | KeyModifiers::ALT;
    if app.focus() != Focus::Detail || key.modifiers.intersects(held) {
        return false;
    }
    let Some(question) = app.detail_comment().map(|c| c.id) else {
        return false;
    };
    let option = usize::from(c as u8 - b'1');
    let Some(effect) = effect(app, question, option) else {
        return false;
    };
    let Effect::AddComment { body, .. } = &effect else {
        return false;
    };
    let subject = body.clone();
    app.dismiss();
    app.ask(Confirm::new(
        subject,
        |name| fl!("tui-confirm-answer", name = name, id = short_id(&question)),
        effect,
    ));
    true
}
