//! The keys and the clicks of the popup of invitations. Answering one closes the popup.

use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::Position;

use crate::tui::app::frame_map::PopupScroll;
use crate::tui::app::{App, Modal};
use crate::tui::components::Outcome;
use crate::tui::components::invitations::Invitations;
use crate::tui::shared::effect::Effect;

pub(super) fn key(app: &mut App, mut popup: Invitations, key: KeyEvent) -> Option<Effect> {
    match popup.handle_key(key) {
        Outcome::Submit(answer) => return Some(Effect::AnswerInvitation(answer)),
        Outcome::Cancel => {}
        Outcome::Consumed | Outcome::Ignored => app.open(Modal::Invitations(popup)),
    }
    None
}

/// A press inside the popup: on «accept» or «decline» it answers, and on an invitation it
/// selects it.
pub(super) fn click(app: &mut App, at: Position) -> Option<Effect> {
    let drawn = app.frame_map().popup.as_ref()?;
    let button = drawn.cells.iter().position(|cell| cell.contains(at));
    let row = drawn
        .rows
        .filter(|rows| rows.contains(at))
        .map(|rows| match drawn.scroll {
            Some(PopupScroll::Invitations(scroll, _)) => usize::from(at.y - rows.y) + scroll.offset,
            _ => usize::from(at.y - rows.y),
        });
    let Modal::Invitations(mut popup) = app.take_modal() else {
        return None;
    };
    if let Some(button) = button {
        return popup.answer(button == 0).map(Effect::AnswerInvitation);
    }
    if let Some(row) = row {
        popup.click(row);
    }
    app.open(Modal::Invitations(popup));
    None
}
