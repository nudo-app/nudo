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

    /// As [`Self::extend_marked`], among the subtasks of the open task, from the one
    /// highlighted in its detail, which the highlight follows. Nothing happens with none
    /// highlighted. Returns whether it moved.
    pub(in crate::tui) fn extend_marked_subtasks(&mut self, down: bool) -> bool {
        let Some(open) = self.detail.task() else {
            return false;
        };
        let Some(cursor) = self.detail_subtask().map(|task| task.id) else {
            return false;
        };
        let siblings: Vec<TaskId> = self.subtasks(open).iter().map(|task| task.id).collect();
        let Some(target) = self
            .list
            .extend_marked_among(&siblings, cursor, down, &self.data)
        else {
            return false;
        };
        self.highlight_subtask(Some(target));
        true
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
