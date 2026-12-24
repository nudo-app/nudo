//! The tree of tasks as the loaded data has it: what is above a task, and the places under
//! other tasks it can move to. Safe on data with a cycle.

use std::collections::{HashMap, HashSet};
use std::iter;

use nudo_core::model::{Task, TaskId};

use super::App;
use super::data::Data;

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
