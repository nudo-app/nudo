//! How the detail got to the open task and where `←` goes from it.

use std::collections::HashSet;

use nudo_core::model::{Task, TaskId};

use super::detail::OpenTask;
use super::tree::ancestors;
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

    /// Moves the keys to the open task from the mouse or from `]`/`[`. Arriving from
    /// another panel is an entry from the list, so the origins are forgotten; a click while
    /// the keys are already there keeps them.
    pub(in crate::tui) fn enter_open_detail(&mut self) {
        if self.focus != Focus::Detail {
            self.detail.forget_origins();
        }
        self.set_focus(Focus::Detail);
    }

    /// Opens task `id`, which is under the open one, from the open one's detail: `←` comes
    /// back. It is selected in the list if the list shows it, and otherwise opens alone,
    /// with the row standing for it selected if it is too deep to have one.
    pub(in crate::tui) fn descend(&mut self, id: TaskId) {
        let path = self.detail.take_path();
        self.select_task(id);
        self.detail.put_path(path);
        self.detail.push(id);
        self.keep_if_unselected(id);
        self.set_focus(Focus::Detail);
    }

    /// Where ← goes from the open task: the last task it was reached from by going down
    /// that is still above it and in the list, as a row or stood for by one. Without one, ←
    /// goes to the list.
    pub(in crate::tui) fn origin(&self) -> Option<TaskId> {
        let above: HashSet<TaskId> = self.above(self.open_task()?).into_iter().collect();
        (self.detail.path().rev()).find(|id| above.contains(id) && self.in_list(*id))
    }

    /// Goes back to [`Self::origin`], as it was left, with the task come from highlighted.
    /// Whether there was one.
    pub(in crate::tui) fn ascend(&mut self) -> bool {
        let (Some(from), Some(to)) = (self.detail.task(), self.origin()) else {
            return false;
        };
        let path = self.detail.take_path();
        self.go_up(path, to);
        let row = self.detail_row_for(to, from);
        self.highlight_subtask(row);
        self.drop_stale_pick();
        true
    }

    /// Opens the nearest of the tasks `above` one that is gone which is still there and in
    /// the list, with the way down `path` had to it. Whether there was one.
    pub(super) fn open_above(&mut self, path: Vec<OpenTask>, above: &[TaskId]) -> bool {
        let there =
            |id: &&TaskId| !self.is_gone(**id) && self.task(**id).is_some() && self.in_list(**id);
        let Some(&to) = above.iter().find(there) else {
            return false;
        };
        self.go_up(path, to);
        true
    }

    /// The loaded tasks above `task`, its parent first.
    pub(super) fn above(&self, task: &Task) -> Vec<TaskId> {
        ancestors(&self.data, task).map(|t| t.id).collect()
    }

    /// Whether the list has a row for the task, or one standing for it.
    fn in_list(&self, id: TaskId) -> bool {
        self.list.shows(id) || self.list.below(id).is_some()
    }

    /// Opens `to`, a task above the open one: as it was left if it is on `path`, or from
    /// its top.
    fn go_up(&mut self, mut path: Vec<OpenTask>, to: TaskId) {
        self.select_task(to);
        let on_path = path.iter().position(|open| open.is(to));
        match on_path {
            Some(at) => path.truncate(at + 1),
            None => {
                let above = self.task(to).map_or_else(Vec::new, |t| self.above(t));
                path.retain(|open| above.iter().any(|id| open.is(*id)));
            }
        }
        self.detail.put_path(path);
        if on_path.is_none() {
            self.detail.push(to);
        }
        self.keep_if_unselected(to);
    }

    /// Marks the open task `id` as opened alone when the list did not select it.
    fn keep_if_unselected(&mut self, id: TaskId) {
        if self.selected_task().is_some_and(|t| t.id == id) {
            self.detail.listed();
        } else {
            self.detail.unlisted();
        }
    }
}
