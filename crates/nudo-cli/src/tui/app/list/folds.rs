//! Which parent tasks have their subtasks folded, as a past session left them.

use nudo_core::model::TaskId;

use super::{Data, ListView, RowsChanged};

impl ListView {
    /// Replaces the tasks whose subtasks are folded, and rebuilds the rows.
    pub(in crate::tui::app) fn set_folded(
        &mut self,
        folded: impl IntoIterator<Item = TaskId>,
        data: &Data,
    ) -> RowsChanged {
        self.folded = folded.into_iter().collect();
        self.refresh(data)
    }
}
