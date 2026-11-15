//! Moving the selection and scrolling the panels with the wheel, and whether the list
//! follows the selection or stays where the mouse left it (ADR 0036).
//!
//! The list has two ways of scrolling. Following the selection, each frame scrolls it as
//! little as it takes to keep the selected row in sight. Free, it stays where the wheel
//! or a click left it, and the frame only keeps it from passing the end. A key that moves
//! the selection, a jump to a task, another view, filter or search goes back to following.

use nudo_core::model::TaskId;

use super::App;

impl App {
    /// Moves the selection by `delta` rows, stopping at both ends, and brings it into
    /// sight.
    pub(in crate::tui) fn move_selection(&mut self, delta: isize) {
        self.list.move_selection(delta);
        self.follow_selection();
    }

    /// Selects row `i` of the list. The list scrolls as it did: a click leaves it where it
    /// is ([`Self::leave_list_scrolled`]).
    pub(in crate::tui) fn select_row(&mut self, i: usize) {
        self.list.select_row(i);
    }

    /// Moves the selection to a task, if the current view shows it, and brings it into
    /// sight.
    pub fn select_task(&mut self, id: TaskId) {
        if let Some(rows) = self.list.select_task(id, &self.data) {
            self.rows_changed(rows);
        }
        self.follow_selection();
    }

    /// Selects the first task of the list, for rows the user asked for (a search), and
    /// brings it into sight.
    pub(super) fn select_first_task(&mut self) {
        self.list.select_first_task();
        self.follow_selection();
    }

    /// Scrolls the list by `delta` lines, leaving the selection where it is; the next frame
    /// caps it at the last screenful. The list stays there until it follows the selection
    /// again.
    pub(in crate::tui) fn scroll_list(&mut self, delta: isize) {
        self.scroll.list = self.scroll.list.saturating_add_signed(delta);
        self.leave_list_scrolled();
    }

    /// Leaves the list where it is on screen, as a click on one of its rows does: the row
    /// is in sight already.
    pub(in crate::tui) fn leave_list_scrolled(&mut self) {
        self.scroll.list_free = true;
    }

    /// Scrolls the sidebar by `delta` lines, leaving the view as it is; the next frame caps
    /// it at the last screenful.
    pub(in crate::tui) fn scroll_sidebar(&mut self, delta: isize) {
        self.scroll.sidebar = self.scroll.sidebar.saturating_add_signed(delta);
    }

    /// The next frame scrolls the list to keep the selection in sight.
    pub(super) fn follow_selection(&mut self) {
        self.scroll.list_free = false;
    }

    /// The last row of the list the last frame showed, or 0.
    pub(super) fn last_row_shown(&self) -> usize {
        let lines = self.frame_map.list.as_ref().map(|list| &list.lines);
        lines
            .and_then(|lines| lines.iter().rev().find_map(|row| *row))
            .unwrap_or(0)
    }
}
