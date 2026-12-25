//! How the detail got to the open task, the panels on the way and where the keys go from
//! one to another.

use std::cmp::Ordering;
use std::collections::HashSet;

use nudo_core::model::{Task, TaskId};

use super::detail::{OpenTask, Way};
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

    /// Moves the keys to the panel of `id`, as a click on it does.
    pub(in crate::tui) fn enter_panel(&mut self, id: TaskId) {
        if self.detail.task() == Some(id) {
            self.set_focus(Focus::Detail);
        } else {
            self.focus_panel(id);
        }
    }

    /// The task of the panel to the right of the open one.
    pub(in crate::tui) fn next_panel(&self) -> Option<TaskId> {
        self.detail.next().filter(|id| self.task(*id).is_some())
    }

    /// Moves the keys to the panel on the right, if there is one.
    pub(in crate::tui) fn focus_next_panel(&mut self) {
        if let Some(id) = self.next_panel() {
            self.focus_panel(id);
        }
    }

    /// Moves the keys to the panel of `id`, which keeps its place, and selects its task in
    /// the list as far as the list shows it.
    pub(in crate::tui) fn focus_panel(&mut self, id: TaskId) {
        if !self.detail.path().any(|open| open == id) {
            return;
        }
        let mut way = self.detail.take_path();
        self.select_task(id);
        way.at = (way.panels.iter())
            .position(|open| open.is(id))
            .unwrap_or(way.at);
        self.detail.put_path(way);
        self.keep_if_unselected(id);
        self.set_focus(Focus::Detail);
    }

    /// Whether the keys are on a task of the row that has no room left for the list: what
    /// acts on the list would act unseen.
    pub(in crate::tui) fn list_off_row(&self) -> bool {
        self.focus == Focus::Detail
            && !self.any_maximized()
            && self.frame_map.beside
            && self.frame_map.list.is_none()
    }

    /// Moves the keys to a list off the row, as after ← on every panel: they pass by the
    /// first one, so that the list selects its task and the whole way stays open, which ←
    /// would close as it goes.
    pub(in crate::tui) fn back_to_list(&mut self) {
        let first = self.detail.path().find(|id| self.task(*id).is_some());
        if let Some(first) = first {
            self.focus_panel(first);
        }
        self.set_focus(Focus::List);
    }

    /// Closes every panel but the open one.
    pub(in crate::tui) fn close_other_panels(&mut self) {
        if let Some(open) = self.detail.task() {
            self.detail.keep_only(open);
        }
    }

    /// The reader moved in the list: the detail shows one panel again, the selected task's
    /// or, on a header, the open one's.
    pub(super) fn keep_one_panel(&mut self) {
        let selected = self.selected_task().map(|t| t.id);
        if let Some(id) = selected.or(self.detail.task()) {
            self.detail.keep_only(id);
        }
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

    /// Where ← goes from the open task: the nearest task on the way down to it that is
    /// still loaded and above it, whether the list shows it or not and whether there is
    /// room for its panel. Without one, ← goes to the list.
    pub(in crate::tui) fn origin(&self) -> Option<TaskId> {
        let above: HashSet<TaskId> = self.above(self.open_task()?).into_iter().collect();
        (self.detail.path().take(self.detail.at()).rev()).find(|id| above.contains(id))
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

    /// Gives the keys back to the task `id` with its way, `path`, taken before the list
    /// moved the detail, and takes in what changed meanwhile as a reload does. With its
    /// task gone, the nearest one on its left takes its place.
    pub(super) fn come_back(&mut self, id: TaskId, path: Way) {
        if self.task(id).is_some() && !self.is_gone(id) {
            self.select_task(id);
            self.detail.put_path(path);
            self.keep_if_unselected(id);
        } else {
            let left = path.panels[..path.at].iter().rev();
            let left: Vec<TaskId> = left.map(OpenTask::task).collect();
            if !self.open_above(path, &left) {
                return;
            }
        }
        self.set_focus(Focus::Detail);
        self.detail.forget_refs();
        self.prune_panels();
        self.drop_gone_highlight();
        self.drop_stale_pick();
    }

    /// Opens the nearest task still there on the way down `path` had to one that is gone,
    /// whether the list shows it or not, as ← would at any width. With none left, the
    /// nearest of the tasks `above` it that is in the list. Whether there was one.
    pub(super) fn open_above(&mut self, path: Way, above: &[TaskId]) -> bool {
        let there = |id: &TaskId| !self.is_gone(*id) && self.task(*id).is_some();
        let came_from = (path.panels[..path.at.min(path.panels.len())].iter().rev())
            .map(OpenTask::task)
            .find(|id| there(id) && above.contains(id));
        let listed = || (above.iter().copied()).find(|id| there(id) && self.in_list(*id));
        let Some(to) = came_from.or_else(listed) else {
            return false;
        };
        self.go_up(path, to);
        true
    }

    /// Closes the panels a change took off the way to and from the one with the keys, which
    /// stays whatever happens, so as not to take away what is being read: those on its
    /// left that are no longer above it, and those on its right from the first one that is
    /// gone or no longer under the one before. With that panel's task gone there is
    /// nothing to measure from.
    pub(super) fn prune_panels(&mut self) {
        let Some(open) = self.detail.task().filter(|id| self.task(*id).is_some()) else {
            return;
        };
        let path: Vec<TaskId> = self.detail.path().collect();
        let at = self.detail.at();
        let mut hanging = true;
        let keep: Vec<bool> = (path.iter().enumerate())
            .map(|(i, &id)| match i.cmp(&at) {
                Ordering::Less => {
                    !self.is_gone(id) && self.task(id).is_some() && self.may_be_under(open, id)
                }
                Ordering::Equal => true,
                Ordering::Greater => {
                    hanging &= !self.is_gone(id) && self.may_be_under(id, path[i - 1]);
                    hanging
                }
            })
            .collect();
        self.detail.retain(&keep);
    }

    /// Whether `id` is under `over`, as far as the loaded tasks can tell: a way up broken
    /// by one that is not loaded says nothing against it.
    fn may_be_under(&self, id: TaskId, over: TaskId) -> bool {
        let Some(task) = self.task(id) else {
            return false;
        };
        let mut top = task;
        for above in ancestors(&self.data, task) {
            if above.id == over {
                return true;
            }
            top = above;
        }
        top.parent_id.is_some()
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
    fn go_up(&mut self, mut path: Way, to: TaskId) {
        self.select_task(to);
        let on_path = path.panels.iter().position(|open| open.is(to));
        match on_path {
            Some(at) => {
                path.panels.truncate(at + 1);
                path.at = at;
            }
            None => {
                let above = self.task(to).map_or_else(Vec::new, |t| self.above(t));
                path.panels
                    .retain(|open| above.iter().any(|id| open.is(*id)));
                path.at = path.panels.len().saturating_sub(1);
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
