//! The tree of tasks: what a parent can take, the walks over a subtree, and deleting and
//! restoring a task with its subtasks, at any depth. The walks use `UNION`, so they end
//! even if the data has a cycle.

use chrono::Utc;
use rusqlite::{Connection, params};

use super::Store;
use crate::model::{ProjectId, Task, TaskId};
use crate::{Error, Rejection, Result};

/// A subquery with the ids of everything under the task in parameter `?{param}`: its
/// subtasks, theirs and so on, deleted ones included.
pub(super) fn descendants_sql(param: usize) -> String {
    format!(
        "(WITH RECURSIVE below(id) AS (
             SELECT id FROM tasks WHERE parent_id = ?{param}
             UNION
             SELECT c.id FROM tasks c JOIN below ON c.parent_id = below.id
         )
         SELECT id FROM below)"
    )
}

/// The condition of a filter by the parent in parameter `?{param}`, on the tasks `t`: its
/// subtasks, or everything under it.
pub(super) fn parent_condition(param: usize, descendants: bool) -> String {
    if descendants {
        format!(" AND t.id IN {}", descendants_sql(param))
    } else {
        format!(" AND t.parent_id = ?{param}")
    }
}

/// The depth limit: a subtask takes no subtasks.
fn check_depth(parent: &Task) -> Result<()> {
    if parent.parent_id.is_some() {
        return Err(Error::Rejected(Rejection::SubtaskTooDeep));
    }
    Ok(())
}

/// Whether `task` is under `ancestor`, at any depth.
fn is_under(conn: &Connection, task: TaskId, ancestor: TaskId) -> Result<bool> {
    Ok(conn.query_row(
        "WITH RECURSIVE above(id) AS (
             SELECT parent_id FROM tasks WHERE id = ?1
             UNION
             SELECT t.parent_id FROM tasks t JOIN above ON t.id = above.id
         )
         SELECT EXISTS (SELECT 1 FROM above WHERE id = ?2)",
        params![task, ancestor],
        |r| r.get(0),
    )?)
}

impl Store {
    /// Checks that `parent` can take a subtask in `project`: it is a live, top-level task
    /// of that project.
    pub(super) fn check_parent(&self, project: ProjectId, parent: TaskId) -> Result<()> {
        check_depth(&self.live_parent(project, parent)?)
    }

    /// The task `parent`, if it is alive and in `project`.
    fn live_parent(&self, project: ProjectId, parent: TaskId) -> Result<Task> {
        let parent = self.live_task(parent)?;
        if parent.project_id != project {
            return Err(Error::Rejected(Rejection::ParentInOtherProject));
        }
        Ok(parent)
    }

    /// Checks that `task` can become a subtask of `parent`: not itself nor anything under
    /// it, a parent that can take a subtask in the task's project, and no live subtasks of
    /// its own.
    fn check_new_parent(&self, task: &Task, parent: TaskId) -> Result<()> {
        if parent == task.id {
            return Err(Error::Rejected(Rejection::OwnParent));
        }
        let parent = self.live_parent(task.project_id, parent)?;
        if is_under(&self.conn, parent.id, task.id)? {
            return Err(Error::Rejected(Rejection::UnderOwnSubtask));
        }
        check_depth(&parent)?;
        let has_subtasks: bool = self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM tasks WHERE parent_id = ?1 AND deleted_at IS NULL)",
            params![task.id],
            |r| r.get(0),
        )?;
        if has_subtasks {
            return Err(Error::Rejected(Rejection::ParentHasSubtasks));
        }
        Ok(())
    }

    /// The error of a change of parent that cannot happen: the project and the parent
    /// change in separate patches, and the new parent (none for the top level) must be
    /// able to take the task.
    pub(super) fn check_parent_change(
        &self,
        task: &Task,
        parent: Option<TaskId>,
        project_changes: bool,
    ) -> Result<()> {
        if project_changes {
            return Err(Error::Invalid(
                "change a task's project and its parent separately".into(),
            ));
        }
        match parent {
            Some(parent) => self.check_new_parent(task, parent),
            None => Ok(()),
        }
    }

    /// Soft-deletes a task and everything under it. [`Self::restore_task`] brings them
    /// back.
    pub fn delete_task(&mut self, id: TaskId) -> Result<()> {
        self.live_task(id)?;
        let below = descendants_sql(1);
        self.conn.execute(
            &format!(
                "UPDATE tasks SET deleted_at = ?2, updated_at = ?2
                 WHERE (id = ?1 OR id IN {below}) AND deleted_at IS NULL"
            ),
            params![id, Utc::now()],
        )?;
        Ok(())
    }

    /// Undoes [`Self::delete_task`]: brings back the task and what that delete removed
    /// under it, which shares its `deleted_at`. What was deleted earlier stays deleted.
    /// A subtask whose parent has since become a subtask itself cannot be restored: there
    /// is only one level of subtasks.
    pub fn restore_task(&mut self, id: TaskId) -> Result<Task> {
        let task = self.task(id)?;
        let Some(deleted_at) = task.deleted_at else {
            return Err(Error::Invalid("task is not deleted".into()));
        };
        if let Some(parent) = task.parent_id {
            let parent = self.task(parent)?;
            if parent.deleted_at.is_some() {
                return Err(Error::Invalid("its parent task is deleted".into()));
            }
            if parent.parent_id.is_some() {
                return Err(Error::Invalid("its parent task is now a subtask".into()));
            }
        }
        self.project(task.project_id)?;
        self.conn.execute(
            "WITH RECURSIVE gone(id) AS (
                 SELECT ?1
                 UNION
                 SELECT c.id FROM tasks c JOIN gone ON c.parent_id = gone.id
                 WHERE c.deleted_at = ?2
             )
             UPDATE tasks SET deleted_at = NULL, updated_at = ?3
             WHERE id IN (SELECT id FROM gone)",
            params![id, deleted_at, Utc::now()],
        )?;
        self.task(id)
    }
}

#[cfg(test)]
#[expect(
    clippy::many_single_char_names,
    reason = "tasks are named by their place in the tree"
)]
mod tests {
    use std::path::PathBuf;

    use rusqlite::params;

    use super::super::Store;
    use super::super::testing::{store_with_factory, store_with_task};
    use crate::model::{
        NewTask, ProjectId, ProjectKind, StageId, StatusFilter, TaskFilter, TaskId, TaskPatch,
    };
    use crate::project::ProjectIdentity;
    use crate::{Error, Rejection};

    fn add(store: &mut Store, project: ProjectId, title: &str) -> TaskId {
        let task = NewTask {
            project_id: project,
            title: title.into(),
            ..Default::default()
        };
        store.add_task(&task).unwrap().id
    }

    /// By SQL, which the depth limit does not reach.
    fn hang(store: &Store, child: TaskId, parent: TaskId) {
        store
            .conn
            .execute(
                "UPDATE tasks SET parent_id = ?2 WHERE id = ?1",
                params![child, parent],
            )
            .unwrap();
    }

    /// Adds a chain of tasks under `parent`, one per title, each under the previous one.
    fn chain<const N: usize>(store: &mut Store, parent: TaskId, titles: [&str; N]) -> [TaskId; N] {
        let project = store.task(parent).unwrap().project_id;
        let mut above = parent;
        titles.map(|title| {
            let id = add(store, project, title);
            hang(store, id, above);
            above = id;
            id
        })
    }

    fn deleted<const N: usize>(store: &Store, ids: [TaskId; N]) -> [bool; N] {
        ids.map(|id| store.task(id).unwrap().deleted_at.is_some())
    }

    fn reparent(store: &mut Store, task: TaskId, parent: TaskId) -> crate::Result<()> {
        let patch = TaskPatch {
            parent_id: Some(Some(parent)),
            ..Default::default()
        };
        store.update_task(task, patch).map(drop)
    }

    fn subtree(parent: TaskId, descendants: bool) -> TaskFilter {
        TaskFilter {
            parent_id: Some(parent),
            descendants,
            status: StatusFilter::All,
            ..Default::default()
        }
    }

    fn titles(store: &Store, filter: &TaskFilter) -> Vec<String> {
        let mut titles: Vec<String> = store
            .list_tasks(filter)
            .unwrap()
            .into_iter()
            .map(|t| t.title)
            .collect();
        titles.sort();
        titles
    }

    #[test]
    fn deleting_reaches_the_whole_subtree() {
        let (mut store, a) = store_with_task("a");
        let [b, c, d, e] = chain(&mut store, a, ["b", "c", "d", "e"]);

        store.delete_task(b).unwrap();

        assert_eq!(
            deleted(&store, [a, b, c, d, e]),
            [false, true, true, true, true]
        );
    }

    #[test]
    fn restoring_leaves_a_branch_deleted_earlier_in_the_trash() {
        let (mut store, a) = store_with_task("a");
        let [b, c, d, e] = chain(&mut store, a, ["b", "c", "d", "e"]);
        let [f, g] = chain(&mut store, b, ["f", "g"]);
        store.delete_task(f).unwrap();
        store.delete_task(a).unwrap();
        assert_eq!(deleted(&store, [a, b, c, d, e]), [true; 5]);

        store.restore_task(a).unwrap();

        assert_eq!(deleted(&store, [a, b, c, d, e]), [false; 5]);
        assert_eq!(deleted(&store, [f, g]), [true; 2]);
    }

    #[test]
    fn moving_to_a_project_takes_the_whole_subtree() {
        let (mut store, a) = store_with_factory("a");
        let [b, c, d, e] = chain(&mut store, a, ["b", "c", "d", "e"]);
        for (task, stage) in [(c, StageId::NEEDS_INPUT), (d, StageId::READY)] {
            let patch = TaskPatch {
                stage: Some(Some(stage)),
                ..Default::default()
            };
            store.update_task(task, patch).unwrap();
        }
        let patch = TaskPatch {
            add_labels: vec!["deep".into()],
            ..Default::default()
        };
        store.update_task(e, patch).unwrap();
        store.delete_task(e).unwrap();
        let identity = ProjectIdentity {
            aliases: Vec::new(),
            key: "forgejo/xleon/bar".into(),
            name: "bar".into(),
            kind: ProjectKind::Git,
            root: PathBuf::from("/src/bar"),
        };
        let other = store.resolve_project(&identity, "laptop").unwrap().id;

        let patch = TaskPatch {
            project_id: Some(other),
            ..Default::default()
        };
        store.update_task(a, patch).unwrap();

        for id in [a, b, c, d, e] {
            assert_eq!(store.task(id).unwrap().project_id, other);
        }
        assert_eq!(store.task(c).unwrap().stage, Some(StageId::NEEDS_INPUT));
        assert_eq!(store.task(d).unwrap().stage, None);
        let labels = store.task(e).unwrap().labels;
        let carried = store.list_labels(other).unwrap();
        assert_eq!(labels.len(), 1);
        assert_eq!(carried.len(), 1);
        assert_eq!(labels[0].id, carried[0].label.id);
    }

    #[test]
    fn a_task_cannot_go_under_its_own_subtree() {
        let (mut store, a) = store_with_task("a");
        let [b, _, _, e] = chain(&mut store, a, ["b", "c", "d", "e"]);

        for below in [b, e] {
            assert!(matches!(
                reparent(&mut store, a, below),
                Err(Error::Rejected(Rejection::UnderOwnSubtask))
            ));
        }
        assert_eq!(store.task(a).unwrap().parent_id, None);
    }

    #[test]
    fn descendants_lists_and_counts_the_whole_subtree() {
        let (mut store, a) = store_with_task("a");
        let [b, ..] = chain(&mut store, a, ["b", "c", "d", "e"]);

        assert_eq!(titles(&store, &subtree(b, false)), ["c"]);
        assert_eq!(titles(&store, &subtree(b, true)), ["c", "d", "e"]);
        assert_eq!(store.count_tasks(&subtree(b, true)).unwrap().total, 3);
        let no_parent = TaskFilter {
            descendants: true,
            ..Default::default()
        };
        assert_eq!(store.count_tasks(&no_parent).unwrap().total, 5);
    }

    #[test]
    fn a_cycle_in_the_data_does_not_hang_the_walks() {
        let (mut store, a) = store_with_task("a");
        let [b, c] = chain(&mut store, a, ["b", "c"]);
        hang(&store, a, c);
        let project = store.task(a).unwrap().project_id;
        let outsider = add(&mut store, project, "outsider");

        assert_eq!(titles(&store, &subtree(a, true)), ["a", "b", "c"]);
        assert!(matches!(
            reparent(&mut store, outsider, a),
            Err(Error::Rejected(Rejection::SubtaskTooDeep))
        ));
        store.delete_task(a).unwrap();
        assert_eq!(
            deleted(&store, [a, b, c, outsider]),
            [true, true, true, false]
        );
    }
}
