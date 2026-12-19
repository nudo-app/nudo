//! The range of tasks marked in the list: see [`ListView::marked`](super::ListView::marked).

use nudo_core::model::TaskId;

use super::App;

impl App {
    /// The tasks marked, in list order; none when there is no range.
    pub fn marked(&self) -> &[TaskId] {
        self.list.marked()
    }

    /// Whether the task is marked.
    pub fn is_marked(&self, id: TaskId) -> bool {
        self.list.is_marked(id)
    }

    /// Marks the next sibling below or above, or takes the last one off the range, and
    /// brings the selection into sight.
    pub(in crate::tui) fn extend_marked(&mut self, down: bool) {
        if self.list.extend_marked(down, &self.data) {
            self.follow_selection();
        }
    }

    /// Extends the range from its anchor to the task at row `i`, for a click with a modifier,
    /// and brings the selection into sight. A task that cannot join the range changes nothing.
    pub(in crate::tui) fn extend_marked_to(&mut self, i: usize) {
        if self.list.extend_marked_to(i, &self.data) {
            self.follow_selection();
        }
    }

    /// Forgets the range. Returns whether there was one.
    pub(in crate::tui) fn clear_marked(&mut self) -> bool {
        self.list.clear_marked()
    }
}
