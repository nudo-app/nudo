//! Finding and listing tasks: by a fragment of their ID, and by a filter, for everyone or
//! for the projects one user can reach.

use rusqlite::params;
use uuid::Uuid;

use super::access::hide_unreachable;
use super::{
    SqlArgs, Store, TASK_COLS, attach_details, is_id_fragment, single, task_conditions,
    task_from_row,
};
use crate::model::{ProjectId, StatusFilter, Task, TaskCount, TaskFilter};
use crate::{Entity, Error, Result};

impl Store {
    /// Non-deleted task whose ID starts or ends with `fragment`, for short IDs in the CLI
    /// (see [`crate::model::short_id`] for the form shown to users).
    pub fn find_task(&self, fragment: &str) -> Result<Task> {
        self.find_task_scoped(None, fragment)
    }

    /// Like [`Self::find_task`], among the tasks of the projects `user` can reach: a
    /// fragment that only matches someone else's task is not found, and never ambiguous.
    pub fn find_task_for(&self, user: Uuid, fragment: &str) -> Result<Task> {
        self.find_task_scoped(Some(user), fragment)
    }

    fn find_task_scoped(&self, viewer: Option<Uuid>, fragment: &str) -> Result<Task> {
        let fragment = fragment.trim().to_lowercase();
        if !is_id_fragment(&fragment) {
            return Err(Error::invalid_id(fragment));
        }
        let scope = if viewer.is_some() {
            format!(" AND t.project_id IN {}", super::access::accessible_sql(2))
        } else {
            String::new()
        };
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {TASK_COLS} FROM tasks t
             WHERE t.deleted_at IS NULL AND (t.id LIKE ?1 || '%' OR t.id LIKE '%' || ?1){scope}
             LIMIT 2"
        ))?;
        let rows = match viewer {
            Some(user) => stmt.query_map(params![fragment, user.to_string()], task_from_row)?,
            None => stmt.query_map(params![fragment], task_from_row)?,
        };
        let found = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        let mut task = single(found, Entity::Task, &fragment)?;
        attach_details(&self.conn, std::slice::from_mut(&mut task))?;
        if let Some(user) = viewer {
            hide_unreachable(&self.conn, user, std::slice::from_mut(&mut task))?;
        }
        Ok(task)
    }

    /// Non-deleted tasks matching the filter, in manual order. Parents and subtasks come
    /// mixed; callers group them by `parent_id`.
    pub fn list_tasks(&self, filter: &TaskFilter) -> Result<Vec<Task>> {
        self.list_tasks_scoped(None, filter)
    }

    /// Like [`Self::list_tasks`], over the tasks of the projects `user` can reach.
    pub fn list_tasks_for(&self, user: Uuid, filter: &TaskFilter) -> Result<Vec<Task>> {
        self.list_tasks_scoped(Some(user), filter)
    }

    fn list_tasks_scoped(&self, viewer: Option<Uuid>, filter: &TaskFilter) -> Result<Vec<Task>> {
        let mut args = SqlArgs::new();
        let conditions = task_conditions(filter, viewer, &mut args)?;
        let mut sql = format!("SELECT {TASK_COLS} FROM tasks t WHERE {conditions}");
        sql += if filter.status == StatusFilter::Completed {
            " ORDER BY t.completed_at DESC, t.id DESC"
        } else {
            " ORDER BY t.project_id, t.position, t.id"
        };
        if let Some(limit) = filter.limit {
            args.push(Box::new(i64::try_from(limit).unwrap_or(i64::MAX)));
            sql += &format!(" LIMIT ?{}", args.len());
        }

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), task_from_row)?;
        let mut tasks = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        attach_details(&self.conn, &mut tasks)?;
        if let Some(user) = viewer {
            hide_unreachable(&self.conn, user, &mut tasks)?;
        }
        Ok(tasks)
    }

    /// Tasks matching a filter (its `limit` aside), per project.
    pub fn count_tasks(&self, filter: &TaskFilter) -> Result<TaskCount> {
        self.count_tasks_scoped(None, filter)
    }

    /// Like [`Self::count_tasks`], over the tasks of the projects `user` can reach.
    pub fn count_tasks_for(&self, user: Uuid, filter: &TaskFilter) -> Result<TaskCount> {
        self.count_tasks_scoped(Some(user), filter)
    }

    fn count_tasks_scoped(&self, viewer: Option<Uuid>, filter: &TaskFilter) -> Result<TaskCount> {
        let mut args = SqlArgs::new();
        let conditions = task_conditions(filter, viewer, &mut args)?;
        let sql = format!(
            "SELECT t.project_id, count(*) FROM tasks t WHERE {conditions} GROUP BY t.project_id"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), |r| {
            Ok((r.get::<_, ProjectId>(0)?, r.get::<_, u64>(1)?))
        })?;
        let mut count = TaskCount::default();
        for row in rows {
            let (project, n) = row?;
            count.total += n;
            count.by_project.insert(project, n);
        }
        Ok(count)
    }
}
