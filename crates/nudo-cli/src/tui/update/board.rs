//! Keys in the factory view drawn as a board: the arrows, the page keys, `Home` and `End`
//! move inside a column, and `←` and `→` to the next one. The rest are the list's.

use crate::tui::app::{App, Focus};
use crate::tui::shared::keymap::{Action, PAGE};

/// Whether the board took the key. Not `←` in the first column nor `→` in the last one,
/// which leave the list as they do without a board.
pub(super) fn key(app: &mut App, action: Action) -> bool {
    if app.focus() != Focus::List || !app.on_board() {
        return false;
    }
    match action {
        Action::MoveDown => app.move_in_column(1),
        Action::MoveUp => app.move_in_column(-1),
        Action::PageDown => app.move_in_column(PAGE),
        Action::PageUp => app.move_in_column(-PAGE),
        Action::Top => app.move_in_column(isize::MIN / 2),
        Action::Bottom => app.move_in_column(isize::MAX / 2),
        Action::FocusLeft => return app.move_to_column(false),
        Action::FocusRight => return app.move_to_column(true),
        _ => return false,
    }
    true
}
