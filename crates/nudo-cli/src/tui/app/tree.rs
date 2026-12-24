//! The tree of tasks as the loaded data has it: what is above a task, what of the tree under
//! it the detail draws, and the places under other tasks it can move to. Safe on data with a
//! cycle.

use std::collections::{HashMap, HashSet};
use std::iter;

use chrono::NaiveDate;
use nudo_core::model::{StageId, Task, TaskId};

use super::data::Data;
use super::{App, Subtasks};

/// The levels of the tree under the open task that the detail draws, as the list draws three.
pub(in crate::tui) const DETAIL_LEVELS: usize = 3;

/// A row of the tree under the open task.
pub(in crate::tui) struct SubRow<'a> {
    pub task: &'a Task,
    /// 0 for a direct subtask.
    pub depth: u8,
    /// [`Subtasks::Below`] on a row of the last level with open tasks under it, else none.
    pub below: Subtasks,
}

/// Everything under the open task: the rows the detail draws, and how many there are at any
/// depth, the open ones and all.
pub(in crate::tui) struct Subtree<'a> {
    pub rows: Vec<SubRow<'a>>,
    pub open: usize,
    pub total: usize,
}

impl Subtasks {
    /// Counts a task too deep for a row on the marker of the row that stands for it, if it
    /// is open.
    pub(super) fn count(&mut self, task: &Task, today: NaiveDate) {
        if task.is_completed() {
            return;
        }
        let (open, overdue, waiting) = match *self {
            Self::Below {
                open,
                overdue,
                waiting,
            } => (open, overdue, waiting),
            _ => (0, false, false),
        };
        *self = Self::Below {
            open: open + 1,
            overdue: overdue || task.due_date.is_some_and(|due| due < today),
            waiting: waiting || task.stage == Some(StageId::NEEDS_INPUT),
        };
    }
}

/// The loaded tasks above `task`, its parent first.
pub(super) fn ancestors<'a>(data: &'a Data, task: &Task) -> impl Iterator<Item = &'a Task> {
    let parent = move |t: &Task| t.parent_id.and_then(|id| data.task(id));
    let mut seen = HashSet::from([task.id]);
    iter::successors(parent(task), move |t| parent(t)).take_while(move |t| seen.insert(t.id))
}

/// How the move picker names a task to go under: its title, and after it the path down to
/// it. The popup cuts on the right, so it is the path that is lost.
pub(super) fn path_label(data: &Data, task: &Task) -> String {
    let mut path: Vec<&str> = ancestors(data, task).map(|t| t.title.as_str()).collect();
    if path.is_empty() {
        return task.title.clone();
    }
    path.reverse();
    format!("{} · {}", task.title, path.join(" › "))
}

impl App {
    /// The tree under task `id` as the detail draws it: all of it counted, filtered by
    /// nothing, and what is deeper than its last level counted on that level's rows.
    pub(in crate::tui) fn detail_tree(&self, id: TaskId) -> Subtree<'_> {
        let today = self.today();
        let mut tree = Subtree {
            rows: Vec::new(),
            open: 0,
            total: 0,
        };
        for (depth, task) in self.data.subtree(id) {
            tree.total += 1;
            tree.open += usize::from(!task.is_completed());
            if depth < DETAIL_LEVELS {
                tree.rows.push(SubRow {
                    task,
                    depth: u8::try_from(depth).unwrap_or(u8::MAX),
                    below: Subtasks::None,
                });
            } else {
                // Tree order: the last row of the last level is the one above it.
                let last = (tree.rows.iter_mut().rev())
                    .find(|row| usize::from(row.depth) == DETAIL_LEVELS - 1);
                if let Some(row) = last {
                    row.below.count(task, today);
                }
            }
        }
        tree
    }

    /// The row of the tree under `open` that shows `id` or stands for it, if it is under it.
    pub(in crate::tui) fn detail_row_for(&self, open: TaskId, id: TaskId) -> Option<TaskId> {
        let task = self.data.task(id)?;
        let mut path: Vec<TaskId> = ancestors(&self.data, task).map(|t| t.id).collect();
        let under = path.iter().position(|above| *above == open)?;
        path.truncate(under);
        path.reverse();
        path.push(id);
        path.get(under.min(DETAIL_LEVELS - 1)).copied()
    }

    /// The tasks that `moved`, which are siblings, can go under: every open task of their
    /// project but themselves, their parent and what is under them, in tree order, each
    /// with the label the picker shows (see [`path_label`]).
    pub fn parent_candidates(&self, moved: &[&Task]) -> Vec<(TaskId, String)> {
        let Some(first) = moved.first() else {
            return Vec::new();
        };
        let tasks = self.data.tasks().iter();
        let project: HashMap<TaskId, &Task> = tasks
            .filter(|t| t.project_id == first.project_id)
            .map(|t| (t.id, t))
            .collect();
        let mut children: HashMap<Option<TaskId>, Vec<&Task>> = HashMap::new();
        for task in project.values() {
            let parent = task.parent_id.filter(|id| project.contains_key(id));
            children.entry(parent).or_default().push(task);
        }
        for siblings in children.values_mut() {
            siblings.sort_by(|a, b| a.position.total_cmp(&b.position).then(a.id.cmp(&b.id)));
        }
        let under = |id: Option<TaskId>| children.get(&id).into_iter().flatten().rev().copied();
        let mut stack: Vec<&Task> = under(None).collect();
        let mut candidates = Vec::new();
        while let Some(task) = stack.pop() {
            // Skipping one of them leaves out what is under it too.
            if moved.iter().any(|m| m.id == task.id) {
                continue;
            }
            if !task.is_completed() && Some(task.id) != first.parent_id {
                candidates.push((task.id, path_label(&self.data, task)));
            }
            stack.extend(under(Some(task.id)));
        }
        candidates
    }
}
