//! The state of the factory view's board: how far it is scrolled, and the moves of the
//! selection in it. Its columns are the sections of the list's rows.

use std::collections::HashMap;

use super::frame_map::ScrollPanel;
use super::{App, Focus, SectionKey};

/// How far the board is scrolled. As the list, it follows the selection unless the mouse
/// scrolled it (`Scroll::list_free`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BoardScroll {
    /// The first column on screen, when not all of them fit.
    pub first: usize,
    /// The first visible line of each column.
    pub tops: HashMap<SectionKey, usize>,
}

impl App {
    /// Whether the factory view is on screen as a board, which the keys move through by
    /// columns: what the last frame drew, as the mouse.
    pub(in crate::tui) fn on_board(&self) -> bool {
        self.frame_map.board.is_some() && self.list.factory()
    }

    pub(in crate::tui) fn board_scroll(&self) -> &BoardScroll {
        &self.board
    }

    /// As [`Self::move_selection`], without leaving the column of the board.
    pub(in crate::tui) fn move_in_column(&mut self, delta: isize) {
        let before = self.list.selected_id();
        self.list.move_in_column(delta);
        self.follow_selection();
        if self.list.selected_id() != before {
            self.keep_one_panel();
        }
    }

    /// Moves the selection to the column on the `right` or the left. `false` when there is
    /// none there, for the key to do what it does in the list.
    pub(in crate::tui) fn move_to_column(&mut self, right: bool) -> bool {
        let moved = self.list.move_to_column(right);
        if moved {
            self.follow_selection();
            self.keep_one_panel();
        }
        moved
    }

    /// Selects row `i`, in a column out of sight, and brings the column into sight.
    pub(in crate::tui) fn show_board_column(&mut self, i: usize) {
        self.select_row(i);
        self.set_focus(Focus::List);
        self.follow_selection();
    }

    /// Scrolls the column of section `key` by `delta` lines, leaving the selection where it
    /// is; the next frame caps it at the last screenful.
    pub(in crate::tui) fn scroll_column(&mut self, key: SectionKey, delta: isize) {
        let top = self.board.tops.get(&key).copied().unwrap_or(0);
        self.scroll_to(ScrollPanel::Column(key), top.saturating_add_signed(delta));
    }
}
