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
    /// Completed tasks after the open ones of their section, the
    /// most recent first; subtasks the same under their task. Open tasks keep the server
    /// order (the sort is stable), except that Overdue and Upcoming go by due date, the
    /// earliest first, No date reverses it: the newest task, which the server puts
    /// last, comes first, and a stage goes by the time its tasks entered it, the last
    /// one in first.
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
                // The last task in comes first (ADR 0117); a task with no mark goes last and
                // ties keep the server order, the sort being stable.
                SectionKey::Stage(..) => tasks.sort_by_key(|t| {
                    (
                        t.is_completed(),
                        Reverse(t.completed_at),
                        Reverse(t.stage_entered_at),
                    )
                }),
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
}
