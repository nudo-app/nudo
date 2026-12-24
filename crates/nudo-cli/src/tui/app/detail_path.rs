//! How the detail got to the open task and where `←` goes from it.

use nudo_core::model::TaskId;

use super::{App, focus::Focus};

impl App {
    /// Opens task `id` in the detail without the list selecting it: any task the list does
    /// not show, such as an old completed subtask, one the factory view hides or one a
    /// search leaves out.
    pub(in crate::tui) fn open_unlisted(&mut self, id: TaskId) {
        self.detail.open(Some(id));
        self.detail.unlisted();
        self.set_focus(Focus::Detail);
    }

    /// Whether the open task `open` was opened alone ([`Self::open_unlisted`]) and the
    /// keys are still on it: the detail keeps it, whatever the list selects. Once the keys
    /// leave the detail, or the task is gone, it follows the selection again.
    pub(super) fn kept_alone(&self, open: TaskId) -> bool {
        self.detail.alone() && self.focus == Focus::Detail && self.task(open).is_some()
    }

    /// Records that the open task was reached by going down from `parent`'s detail.
    pub(in crate::tui) fn set_opened_from(&mut self, parent: Option<TaskId>) {
        self.detail.set_from_parent(parent);
    }

    /// Moves the keys to the open task from the mouse or from `]`/`[`. Arriving from
    /// another panel is an entry from the list, so the origin is forgotten; a click while
    /// the keys are already there keeps it.
    pub(in crate::tui) fn enter_open_detail(&mut self) {
        if self.focus != Focus::Detail {
            self.set_opened_from(None);
        }
        self.set_focus(Focus::Detail);
    }

    /// Where ← goes from the open subtask: its parent, only if it was reached by going
    /// down from that parent's detail, the parent is still its parent and the view shows
    /// it. Otherwise ← goes to the list.
    pub fn back_to_parent(&self) -> Option<TaskId> {
        let parent = self.parent_in_view()?;
        (self.detail.opened_from() == Some(parent)).then_some(parent)
    }
}
