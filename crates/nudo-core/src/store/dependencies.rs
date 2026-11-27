//! Dependencies between tasks (ADR 0059). The live tasks at the other end of each one
//! travel inside their task, read with one query per listing. Soft-deleting a task leaves
//! its rows, which reads skip while it is deleted, so restoring it brings them back;
//! purging it or deleting its project removes them (`ON DELETE CASCADE`). Adding and
//! removing one leave the task's `updated_at` alone, as comments and links do.

use std::collections::HashMap;

use chrono::Utc;
use rusqlite::{Connection, params};

use super::{Store, json_ids};
use crate::model::{DependencyAdded, SearchHit, Task, TaskId, TaskRef};
use crate::{Entity, Error, Result};

impl Store {
    /// Makes `task` depend on `depends_on`, both not deleted and in any project.
    ///
    /// - A task that depends on itself fails with [`Error::Invalid`].
    /// - A dependency that closes a cycle, through deleted tasks too, fails with
    ///   [`Error::DependencyCycle`].
    /// - A dependency the task already has changes nothing (`created` is `false`).
    pub fn add_dependency(&mut self, task: TaskId, depends_on: TaskId) -> Result<DependencyAdded> {
        self.live_task(task)?;
        self.live_task(depends_on)?;
        if task == depends_on {
            return Err(Error::Invalid("a task cannot depend on itself".into()));
        }
        let tx = self.conn.transaction()?;
        if reaches(&tx, depends_on, task)? {
            return Err(Error::DependencyCycle { task, depends_on });
        }
        let inserted = tx.execute(
            "INSERT OR IGNORE INTO task_dependencies (task_id, depends_on_id, created_at)
             VALUES (?1, ?2, ?3)",
            params![task, depends_on, Utc::now()],
        )?;
        tx.commit()?;
        Ok(DependencyAdded {
            created: inserted > 0,
        })
    }

    /// Removes the dependency of `task` on `depends_on`, both not deleted; it is
    /// [`Error::NotFound`] if `task` does not have it.
    pub fn remove_dependency(&mut self, task: TaskId, depends_on: TaskId) -> Result<()> {
        self.live_task(task)?;
        self.live_task(depends_on)?;
        let removed = self.conn.execute(
            "DELETE FROM task_dependencies WHERE task_id = ?1 AND depends_on_id = ?2",
            params![task, depends_on],
        )?;
        if removed == 0 {
            return Err(Error::not_found(
                Entity::Dependency,
                format_args!("{task} -> {depends_on}"),
            ));
        }
        Ok(())
    }
}

/// Whether `from` waits for `to`, directly or through other tasks. Deleted tasks are
/// walked too: restoring one must not close a cycle. `UNION` drops the repeated rows, so
/// the walk ends.
fn reaches(conn: &Connection, from: TaskId, to: TaskId) -> Result<bool> {
    Ok(conn.query_row(
        "WITH RECURSIVE reach(id) AS (
             SELECT ?1
             UNION
             SELECT d.depends_on_id FROM task_dependencies d JOIN reach r ON d.task_id = r.id
         )
         SELECT EXISTS (SELECT 1 FROM reach WHERE id = ?2)",
        params![from, to],
        |r| r.get(0),
    )?)
}

/// What a task has on each side: the tasks it depends on, and the tasks that depend on it.
#[derive(Default)]
struct Sides {
    depends_on: Vec<TaskRef>,
    blocks: Vec<TaskRef>,
}

/// Fills in the live dependencies of `tasks`, in both directions, with one query.
pub(super) fn attach_dependencies(conn: &Connection, tasks: &mut [Task]) -> Result<()> {
    let mut found = dependencies_by_task(conn, tasks.iter().map(|t| t.id))?;
    for task in tasks {
        let sides = found.remove(&task.id).unwrap_or_default();
        task.depends_on = sides.depends_on;
        task.blocks = sides.blocks;
    }
    Ok(())
}

/// Fills in the live dependencies of the tasks of `hits`, with one query.
pub(super) fn attach_hit_dependencies(conn: &Connection, hits: &mut [SearchHit]) -> Result<()> {
    let mut found = dependencies_by_task(conn, hits.iter().map(|h| h.task.id))?;
    for hit in hits {
        let sides = found.remove(&hit.task.id).unwrap_or_default();
        hit.task.depends_on = sides.depends_on;
        hit.task.blocks = sides.blocks;
    }
    Ok(())
}

/// The live tasks at the other end of the dependencies of each of `ids` that has any,
/// oldest dependency first. One query, whatever the number of tasks.
fn dependencies_by_task(
    conn: &Connection,
    ids: impl ExactSizeIterator<Item = TaskId>,
) -> Result<HashMap<TaskId, Sides>> {
    let mut found: HashMap<TaskId, Sides> = HashMap::new();
    if ids.len() == 0 {
        return Ok(found);
    }
    let mut stmt = conn.prepare(
        "SELECT 0 AS side, d.task_id AS owner, t.id, t.project_id, t.title, t.completed_at,
                d.created_at
         FROM task_dependencies d JOIN tasks t ON t.id = d.depends_on_id
         WHERE d.task_id IN (SELECT value FROM json_each(?1)) AND t.deleted_at IS NULL
         UNION ALL
         SELECT 1, d.depends_on_id, t.id, t.project_id, t.title, t.completed_at, d.created_at
         FROM task_dependencies d JOIN tasks t ON t.id = d.task_id
         WHERE d.depends_on_id IN (SELECT value FROM json_each(?1)) AND t.deleted_at IS NULL
         ORDER BY 7, 3",
    )?;
    let rows = stmt.query_map(params![json_ids(ids)], |r| {
        let task_ref = TaskRef {
            id: r.get(2)?,
            project_id: r.get(3)?,
            title: r.get(4)?,
            completed_at: r.get(5)?,
        };
        Ok((r.get::<_, i64>(0)?, r.get::<_, TaskId>(1)?, task_ref))
    })?;
    for row in rows {
        let (side, owner, task_ref) = row?;
        let sides = found.entry(owner).or_default();
        if side == 0 {
            sides.depends_on.push(task_ref);
        } else {
            sides.blocks.push(task_ref);
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::super::testing::store_with_task;
    use super::Store;
    use crate::Error;
    use crate::model::{
        NewTask, ProjectId, ProjectKind, StatusFilter, Task, TaskFilter, TaskId, TaskRef,
    };
    use crate::project::ProjectIdentity;

    fn project_of(store: &Store, task: TaskId) -> ProjectId {
        store.task(task).unwrap().project_id
    }

    fn add_task(store: &mut Store, title: &str) -> TaskId {
        let project_id = project_of(
            store,
            store.list_tasks(&TaskFilter::default()).unwrap()[0].id,
        );
        let new = NewTask {
            project_id,
            title: title.into(),
            ..Default::default()
        };
        store.add_task(&new).unwrap().id
    }

    fn rows(store: &Store) -> u64 {
        store
            .conn
            .query_row("SELECT count(*) FROM task_dependencies", [], |r| r.get(0))
            .unwrap()
    }

    fn unblocked(store: &Store) -> Vec<TaskId> {
        let filter = TaskFilter {
            unblocked: true,
            ..Default::default()
        };
        store
            .list_tasks(&filter)
            .unwrap()
            .into_iter()
            .map(|t| t.id)
            .collect()
    }

    fn titles(refs: &[TaskRef]) -> Vec<&str> {
        refs.iter().map(|r| r.title.as_str()).collect()
    }

    /// `a` depends on `b`.
    fn depend(store: &mut Store, a: TaskId, b: TaskId) {
        store.add_dependency(a, b).unwrap();
    }

    fn task(store: &Store, id: TaskId) -> Task {
        store.task(id).unwrap()
    }

    #[test]
    fn adding_a_dependency_blocks_the_task_until_the_dependency_is_completed() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        assert!(task(&store, a).is_blocked());
        store.complete_task(b).unwrap();
        assert!(!task(&store, a).is_blocked());
    }

    #[test]
    fn a_dependency_travels_in_both_tasks() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        assert_eq!(titles(&task(&store, a).depends_on), ["b"]);
        assert_eq!(titles(&task(&store, b).blocks), ["a"]);
    }

    #[test]
    fn a_listing_reads_the_dependencies_of_its_tasks_in_both_directions() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        let c = add_task(&mut store, "c");
        depend(&mut store, a, b);
        depend(&mut store, b, c);
        let tasks = store.list_tasks(&TaskFilter::default()).unwrap();
        let of = |id| tasks.iter().find(|t| t.id == id).unwrap();
        assert_eq!(titles(&of(b).depends_on), ["c"]);
        assert_eq!(titles(&of(b).blocks), ["a"]);
    }

    #[test]
    fn a_task_cannot_depend_on_itself() {
        let (mut store, a) = store_with_task("a");
        let result = store.add_dependency(a, a);
        assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");
    }

    #[test]
    fn a_dependency_that_closes_a_cycle_is_refused() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        let c = add_task(&mut store, "c");
        depend(&mut store, a, b);
        depend(&mut store, b, c);
        let result = store.add_dependency(c, a);
        assert!(
            matches!(result, Err(Error::DependencyCycle { task, depends_on }) if (task, depends_on) == (c, a)),
            "{result:?}"
        );
    }

    #[test]
    fn a_refused_cycle_leaves_no_row() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        store.add_dependency(b, a).unwrap_err();
        assert_eq!(rows(&store), 1);
    }

    #[test]
    fn a_cycle_through_a_deleted_task_is_refused() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        let c = add_task(&mut store, "c");
        depend(&mut store, a, b);
        depend(&mut store, b, c);
        store.delete_task(b).unwrap();
        let result = store.add_dependency(c, a);
        assert!(
            matches!(result, Err(Error::DependencyCycle { .. })),
            "{result:?}"
        );
    }

    #[test]
    fn adding_the_same_dependency_twice_is_a_no_op() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        let first = store.add_dependency(a, b).unwrap();
        let second = store.add_dependency(a, b).unwrap();
        assert_eq!(
            (first.created, second.created, rows(&store)),
            (true, false, 1)
        );
    }

    #[test]
    fn a_deleted_dependency_stops_blocking_and_comes_back_on_restore() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        store.delete_task(b).unwrap();
        assert!(!task(&store, a).is_blocked());
        assert_eq!(titles(&task(&store, a).depends_on), Vec::<&str>::new());
        store.restore_task(b).unwrap();
        assert_eq!(titles(&task(&store, a).depends_on), ["b"]);
    }

    #[test]
    fn a_deleted_task_has_no_dependency_to_add_or_remove() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        store.delete_task(b).unwrap();
        let result = store.add_dependency(a, b);
        assert!(matches!(result, Err(Error::NotFound { .. })), "{result:?}");
    }

    #[test]
    fn removing_a_dependency_unblocks_the_task() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        store.remove_dependency(a, b).unwrap();
        assert!(!task(&store, a).is_blocked());
    }

    #[test]
    fn removing_a_dependency_that_does_not_exist_is_not_found() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        let result = store.remove_dependency(a, b);
        assert!(matches!(result, Err(Error::NotFound { .. })), "{result:?}");
    }

    #[test]
    fn adding_or_removing_a_dependency_leaves_updated_at_alone() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        let before = task(&store, a).updated_at;
        depend(&mut store, a, b);
        store.remove_dependency(a, b).unwrap();
        assert_eq!(task(&store, a).updated_at, before);
    }

    #[test]
    fn purging_a_task_removes_its_dependency_rows() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        store.delete_task(b).unwrap();
        store.purge_deleted_tasks(chrono::Utc::now()).unwrap();
        assert_eq!(rows(&store), 0);
    }

    #[test]
    fn deleting_a_project_removes_its_dependency_rows() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        store.delete_project(project_of(&store, a)).unwrap();
        assert_eq!(rows(&store), 0);
    }

    #[test]
    fn a_dependency_across_projects_is_allowed() {
        let (mut store, a) = store_with_task("a");
        let identity = ProjectIdentity {
            aliases: Vec::new(),
            key: "github.com/x/bar".into(),
            name: "bar".into(),
            kind: ProjectKind::Git,
            root: "/src/bar".into(),
        };
        let other = store.resolve_project(&identity, "laptop").unwrap().id;
        let new = NewTask {
            project_id: other,
            title: "b".into(),
            ..Default::default()
        };
        let b = store.add_task(&new).unwrap().id;
        let added = store.add_dependency(a, b).unwrap();
        assert_eq!(
            (added.created, task(&store, a).depends_on[0].project_id),
            (true, other)
        );
    }

    #[test]
    fn the_unblocked_filter_leaves_out_blocked_tasks() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        assert_eq!(unblocked(&store), [b]);
    }

    #[test]
    fn the_unblocked_filter_lets_a_task_through_once_its_dependency_is_completed() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        store.complete_task(b).unwrap();
        assert_eq!(unblocked(&store), [a]);
    }

    #[test]
    fn the_unblocked_filter_leaves_out_completed_tasks_whatever_their_status_filter() {
        let (mut store, a) = store_with_task("a");
        store.complete_task(a).unwrap();
        let filter = TaskFilter {
            unblocked: true,
            status: StatusFilter::All,
            ..Default::default()
        };
        assert_eq!(store.list_tasks(&filter).unwrap().len(), 0);
    }

    #[test]
    fn the_unblocked_filter_counts_only_unblocked_tasks() {
        let (mut store, a) = store_with_task("a");
        let b = add_task(&mut store, "b");
        depend(&mut store, a, b);
        let filter = TaskFilter {
            unblocked: true,
            ..Default::default()
        };
        assert_eq!(store.count_tasks(&filter).unwrap().total, 1);
    }
}
