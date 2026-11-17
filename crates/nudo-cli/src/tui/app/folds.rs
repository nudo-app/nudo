//! Folding the list: sections, and the subtasks of a task.

use nudo_core::model::TaskId;

use super::{App, Row, SectionKey, Subtasks};

impl App {
    /// Folds or unfolds a section of the view.
    pub(in crate::tui) fn toggle_section(&mut self, key: SectionKey) {
        let rows = self.list.toggle_section(key, &self.data);
        self.rows_changed(rows);
    }

    /// Folds or unfolds the subtasks of a task, or of its parent when the list shows the
    /// task under it; nothing when it has none in the list.
    pub(in crate::tui) fn toggle_subtasks(&mut self, task: TaskId) {
        let parent = self.task(task).and_then(|t| t.parent_id);
        let id = parent.filter(|p| self.list.shows(*p)).unwrap_or(task);
        let parent = |r: &Row| matches!(r, Row::Task { id: t, subtasks, .. } if *t == id && *subtasks != Subtasks::None);
        if self.list.rows().iter().any(parent) {
            let rows = self.list.toggle_subtasks(id, &self.data);
            self.rows_changed(rows);
        }
    }

    /// Folds the subtasks of these tasks and unfolds those of every other, as a past
    /// session left them.
    pub fn set_folded(&mut self, folded: impl IntoIterator<Item = TaskId>) {
        let rows = self.list.set_folded(folded, &self.data);
        self.rows_changed(rows);
    }

    /// Unfolds the subtasks of a task, if they are folded, so that one just moved under it
    /// shows.
    pub(in crate::tui) fn unfold_subtasks(&mut self, task: TaskId) {
        if let Some(rows) = self.list.unfold_subtasks(task, &self.data) {
            self.rows_changed(rows);
        }
    }
}
