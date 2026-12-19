//! The tasks marked in the list, which have the selection's background.

use super::list::TaskList;
use super::list_gaps::Tint;
use crate::tui::app::Row;

impl TaskList<'_> {
    /// The tint of row `i` if its task is marked: the selection's background, without the
    /// selection's bar.
    pub(super) fn marked_tint(&self, i: usize) -> Option<Tint> {
        let Some(Row::Task { id, .. }) = self.rows.get(i) else {
            return None;
        };
        self.context.source.is_marked(*id).then(|| Tint {
            color: self.context.theme.selection_bg(),
            selected: false,
        })
    }
}
