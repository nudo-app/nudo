//! The order of the tasks of one project in a listing.

use std::collections::{HashMap, HashSet};

use nudo_core::model::{Task, TaskId};

/// Walks the tasks of a group in the order they are listed, each with its depth: a task,
/// then its subtasks. A subtask whose parent is filtered out is shown at the top level.
pub(super) fn group_lines(group: &[&Task], each: &mut impl FnMut(&Task, usize)) {
    let shown: HashSet<TaskId> = group.iter().map(|t| t.id).collect();
    let mut children: HashMap<TaskId, Vec<&Task>> = HashMap::new();
    for task in group {
        if let Some(parent) = task.parent_id.filter(|p| shown.contains(p)) {
            children.entry(parent).or_default().push(task);
        }
    }
    for task in group
        .iter()
        .filter(|t| t.parent_id.is_none_or(|p| !shown.contains(&p)))
    {
        each(task, 0);
        children
            .get(&task.id)
            .into_iter()
            .flatten()
            .for_each(|c| each(c, 1));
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
}
