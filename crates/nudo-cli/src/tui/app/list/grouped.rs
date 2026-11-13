//! The tasks a view shows, sorted out into sections and under their parents, as the rows
//! of the list are built from them.

use std::cmp::Reverse;
use std::collections::HashMap;

use nudo_core::model::{Task, TaskId};

use super::SectionKey;

/// The tasks a view shows, as `ListView::group` sorts them out.
#[derive(Default)]
pub(super) struct Grouped<'a> {
    /// The subtasks of each shown task.
    pub(super) children: HashMap<TaskId, Vec<&'a Task>>,
    /// The other tasks, by section.
    pub(super) sections: HashMap<SectionKey, Vec<&'a Task>>,
}

impl Grouped<'_> {
    /// Completed tasks after the open ones of their section (today's, under Today), the
    /// most recent first; subtasks the same under their task. Open tasks keep the server
    /// order (the sort is stable), except that Overdue and Upcoming go by due date, the
    /// earliest first, and No date reverses it: the newest task, which the server puts
    /// last, comes first.
    pub(super) fn sort(&mut self) {
        for tasks in self.children.values_mut() {
            tasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at)));
        }
        for (key, tasks) in &mut self.sections {
            match key {
                SectionKey::Overdue | SectionKey::Upcoming => {
                    tasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at), t.due_date));
                }
                SectionKey::NoDate => {
                    tasks.reverse();
                    tasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at)));
                }
                _ => tasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at))),
            }
        }
    }

    pub(super) fn subtasks(&self, id: TaskId) -> impl Iterator<Item = &Task> {
        self.children.get(&id).into_iter().flatten().copied()
    }

    /// How many rows `tasks` of a section take with their subtasks.
    pub(super) fn count(&self, tasks: &[&Task]) -> usize {
        tasks
            .iter()
            .map(|t| 1 + self.children.get(&t.id).map_or(0, Vec::len))
            .sum()
    }

    /// How many of the rows [`Self::count`] counts are completed tasks.
    pub(super) fn done(&self, tasks: &[&Task]) -> usize {
        tasks
            .iter()
            .flat_map(|t| std::iter::once(*t).chain(self.subtasks(t.id)))
            .filter(|t| t.is_completed())
            .count()
    }
}
