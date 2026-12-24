//! The order of the tasks of one project in a listing.

use std::collections::{HashMap, HashSet};

use nudo_core::model::{Task, TaskId};

/// Walks the tasks of a group in the order they are listed, each with its depth: a task,
/// then its subtasks, at any depth. A subtask whose parent is filtered out is shown at the
/// top level.
pub(super) fn group_lines(group: &[&Task], each: &mut impl FnMut(&Task, usize)) {
    let shown: HashSet<TaskId> = group.iter().map(|t| t.id).collect();
    let roots = group
        .iter()
        .copied()
        .filter(|t| t.parent_id.is_none_or(|p| !shown.contains(&p)));
    walk(roots.collect(), &children_of(group.iter().copied()), each);
}

/// The tasks of `tasks` below `root`, at any depth, in the order they are listed: each
/// followed by its own subtasks.
pub(crate) fn subtree(root: TaskId, tasks: &[Task]) -> Vec<Task> {
    let children = children_of(tasks.iter().filter(|t| t.id != root));
    let top = children.get(&root).cloned().unwrap_or_default();
    let mut below = Vec::new();
    walk(top, &children, &mut |task, _| below.push(task.clone()));
    below
}

/// The subtasks among `tasks` of each parent, in the order given.
fn children_of<'a>(tasks: impl Iterator<Item = &'a Task>) -> HashMap<TaskId, Vec<&'a Task>> {
    let mut children: HashMap<TaskId, Vec<&Task>> = HashMap::new();
    for task in tasks {
        if let Some(parent) = task.parent_id {
            children.entry(parent).or_default().push(task);
        }
    }
    children
}

/// `roots` and what is below them in `children`, depth first. With its own stack, as there
/// is no limit to the depth.
fn walk(
    roots: Vec<&Task>,
    children: &HashMap<TaskId, Vec<&Task>>,
    each: &mut impl FnMut(&Task, usize),
) {
    let mut pending: Vec<(&Task, usize)> = roots.into_iter().rev().map(|t| (t, 0)).collect();
    while let Some((task, depth)) = pending.pop() {
        each(task, depth);
        let below = children.get(&task.id).into_iter().flatten().rev();
        pending.extend(below.map(|child| (*child, depth + 1)));
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::ProjectId;
    use uuid::Uuid;

    use super::*;
    use crate::output::tests::standup_task as task;

    #[test]
    fn group_lines_puts_subtasks_under_their_parent_and_orphans_at_the_top() {
        let project = ProjectId::from_uuid(Uuid::nil());
        let a = task("a", project);
        let b = task("b", project);
        let mut a1 = task("a1", project);
        a1.parent_id = Some(a.id);
        let mut a2 = task("a2", project);
        a2.parent_id = Some(a.id);
        let mut orphan = task("orphan", project);
        orphan.parent_id = Some(TaskId::now_v7());
        let group = [&a1, &b, &a, &orphan, &a2];
        let mut seen = Vec::new();
        group_lines(&group, &mut |t, depth| seen.push((t.title.clone(), depth)));
        let expected: Vec<(String, usize)> =
            [("b", 0), ("a", 0), ("a1", 1), ("a2", 1), ("orphan", 0)]
                .map(|(t, d)| (t.to_string(), d))
                .into();
        assert_eq!(seen, expected);
    }

    /// `len` tasks, each a subtask of the one before.
    fn chain(len: usize) -> Vec<Task> {
        let project = ProjectId::from_uuid(Uuid::nil());
        let mut tasks: Vec<Task> = Vec::new();
        for level in 1..=len {
            let mut next = task(&level.to_string(), project);
            next.parent_id = tasks.last().map(|t| t.id);
            tasks.push(next);
        }
        tasks
    }

    #[test]
    fn group_lines_goes_down_to_any_depth() {
        let tasks = chain(8);
        let group: Vec<&Task> = tasks.iter().rev().collect();
        let mut seen = Vec::new();
        group_lines(&group, &mut |t, depth| seen.push((t.title.clone(), depth)));
        let expected: Vec<(String, usize)> = (1..=8).map(|l| (l.to_string(), l - 1)).collect();
        assert_eq!(seen, expected);
    }

    #[test]
    fn subtree_is_everything_below_the_root_each_followed_by_its_own() {
        let mut tasks = chain(4);
        let mut second = task("second", tasks[0].project_id);
        second.parent_id = Some(tasks[0].id);
        let stranger = task("stranger", tasks[0].project_id);
        tasks.insert(1, second);
        tasks.push(stranger);
        let titles: Vec<String> = subtree(tasks[0].id, &tasks)
            .into_iter()
            .map(|t| t.title)
            .collect();
        assert_eq!(titles, ["second", "2", "3", "4"]);
    }
}
