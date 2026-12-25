//! What a button of the mouse held down keeps in place: the scrollbar it drags, and the
//! columns on screen and their widths, so that none moves from under the pointer until it
//! lets go.

use super::App;
use super::columns::Columns;
use super::scrolling::ScrollDrag;

#[derive(Default)]
pub(super) struct Pointer {
    pub drag: Option<ScrollDrag>,
    /// The columns on screen when the button went down.
    held: Option<Columns>,
}

impl App {
    /// Keeps `columns` while the button is down.
    pub(in crate::tui) fn hold_columns(&mut self, columns: Columns) {
        self.pointer.held = Some(columns);
    }

    /// Whether the button down holds a scrollbar or the columns, for the event loop to
    /// read pointer moves meanwhile.
    pub fn pointer_held(&self) -> bool {
        self.pointer.drag.is_some() || self.pointer.held.is_some()
    }

    /// The columns the button down keeps.
    pub(in crate::tui) fn held_columns(&self) -> Option<&Columns> {
        self.pointer.held.as_ref()
    }

    /// The button is up, or a key came: the columns follow the focus again.
    pub(in crate::tui) fn release_columns(&mut self) {
        self.pointer.held = None;
    }

    /// Another width: the columns held are not of this screen.
    pub(super) fn release_columns_unless(&mut self, width: u16) {
        if self.held_columns().is_some_and(|held| held.width != width) {
            self.release_columns();
        }
    }
}
