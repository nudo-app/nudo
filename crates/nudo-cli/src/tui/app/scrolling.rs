//! Moving the selection and scrolling the panels with the wheel, and whether the list
//! follows the selection or stays where the mouse left it.
//!
//! The list has two ways of scrolling. Following the selection, each frame scrolls it as
//! little as it takes to keep the selected row in sight. Free, it stays where the wheel
//! or a click left it, and the frame only keeps it from passing the end. A key that moves
//! the selection, a jump to a task, another view, filter or search goes back to following.
//!
//! The wheel scrolls a panel by a number of lines; dragging its scrollbar, to a line
//! ([`App::scroll_to`]). Both leave the selection, the highlight and the focus alone.

use nudo_core::model::TaskId;

use super::frame_map::ScrollPanel;
use super::{App, Modal};

/// A scrollbar held with the button down: the panel it scrolls, and the row of the thumb
/// the pointer holds it by, so that the thumb does not jump under the pointer. Where the
/// scrollbar is comes from each frame's map, which follows the panel's size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollDrag {
    pub panel: ScrollPanel,
    pub grab: u16,
}

impl App {
    /// Moves the selection by `delta` rows, stopping at both ends, and brings it into
    /// sight.
    pub(in crate::tui) fn move_selection(&mut self, delta: isize) {
        let before = self.list.selected_id();
        self.list.move_selection(delta);
        self.follow_selection();
        if self.list.selected_id() != before {
            self.keep_one_panel();
        }
    }

    /// Selects row `i` of the list. The list scrolls as it did: a click leaves it where it
    /// is ([`Self::leave_list_scrolled`]).
    pub(in crate::tui) fn select_row(&mut self, i: usize) {
        self.list.clear_marked();
        self.list.select_row(i);
        self.keep_one_panel();
    }

    /// Moves the selection to a task, if the current view shows it, and brings it into
    /// sight.
    pub fn select_task(&mut self, id: TaskId) {
        self.list.clear_marked();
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
        let line = self.scroll.list.saturating_add_signed(delta);
        self.scroll_to(ScrollPanel::List, line);
    }

    /// Scrolls `panel` so that `line` is its first visible one, as dragging its scrollbar
    /// does; the next frame caps it at the last screenful. The list stays there until it
    /// follows the selection again; the open task keeps its highlight.
    pub(in crate::tui) fn scroll_to(&mut self, panel: ScrollPanel, line: usize) {
        match panel {
            ScrollPanel::Sidebar => self.scroll.sidebar = line,
            ScrollPanel::List => {
                self.scroll.list = line;
                self.leave_list_scrolled();
            }
            ScrollPanel::Column(key) => {
                self.board.tops.insert(key, line);
                self.leave_list_scrolled();
            }
            ScrollPanel::Detail(task) => self.detail.set_scroll_of(task, line),
            ScrollPanel::Popup => match &mut self.modal {
                Modal::Help(help) => help.scroll_to(line),
                Modal::News(news) => news.scroll_to(line),
                Modal::Versions(versions) => versions.scroll_to(line),
                Modal::Invitations(invitations) => invitations.scroll_to(line),
                _ => {}
            },
        }
    }

    /// Holds the scrollbar of `panel` by row `grab` of its thumb.
    pub(in crate::tui) fn begin_drag(&mut self, panel: ScrollPanel, grab: u16) {
        self.pointer.drag = Some(ScrollDrag { panel, grab });
    }

    /// The scrollbar held with the button down, if any.
    pub(in crate::tui) fn dragging(&self) -> Option<ScrollDrag> {
        self.pointer.drag
    }

    /// Lets go of the scrollbar held, if any.
    pub(in crate::tui) fn end_drag(&mut self) {
        self.pointer.drag = None;
    }

    /// Leaves the list where it is on screen, as a click on one of its rows does: the row
    /// is in sight already.
    pub(in crate::tui) fn leave_list_scrolled(&mut self) {
        self.scroll.list_free = true;
    }

    /// Scrolls the sidebar by `delta` lines, leaving the view as it is; the next frame caps
    /// it at the last screenful.
    pub(in crate::tui) fn scroll_sidebar(&mut self, delta: isize) {
        let line = self.scroll.sidebar.saturating_add_signed(delta);
        self.scroll_to(ScrollPanel::Sidebar, line);
    }

    /// The sidebar goes back to its top, for the first match of its search to show.
    pub(in crate::tui) fn sidebar_to_top(&mut self) {
        self.scroll.sidebar = 0;
        self.scroll.sidebar_shown_view = None;
    }

    /// The next frame brings the sidebar's current view or highlight into sight again.
    pub(in crate::tui) fn reveal_sidebar_again(&mut self) {
        self.scroll.sidebar_shown_view = None;
    }

    /// The next frame scrolls the list to keep the selection in sight.
    pub(super) fn follow_selection(&mut self) {
        self.scroll.list_free = false;
    }

    /// The last row of the list the last frame showed, or 0.
    pub(super) fn last_row_shown(&self) -> usize {
        let map = &self.frame_map;
        let columns = (map.board.iter()).flat_map(|board| &board.columns);
        let lists = (map.list.iter()).map(|list| &list.rows);
        lists
            .chain(columns.map(|column| &column.rows))
            .flat_map(|drawn| drawn.lines.iter().flatten().copied())
            .max()
            .unwrap_or(0)
    }
}
