//! Removing soft-deleted tasks for good, and giving the space back.

use chrono::{DateTime, Utc};
use rusqlite::params;

use super::Store;
use super::projects::delete_project_rows;
use crate::Result;
use crate::model::ProjectId;

impl Store {
    /// Removes for good the tasks deleted before `before`. Returns how many were removed.
    ///
    /// A parent and its subtasks go in the same statement, as foreign keys are checked at
    /// its end. A deleted task that still has a subtask not being purged is kept, so the
    /// purge never breaks a `parent_id`. That can't happen today (deleting a task deletes
    /// its subtasks, and a subtask can't be restored under a deleted parent), but the guard
    /// keeps the statement safe. The search index is cleaned by the `tasks_fts` trigger.
    pub fn purge_deleted_tasks(&mut self, before: DateTime<Utc>) -> Result<usize> {
        let tx = self.tx()?;
        // `before` is bound as a `DateTime`, so it has the same text form as `deleted_at`
        // and the string comparison orders them correctly.
        let purged = tx.execute(
            "DELETE FROM tasks
             WHERE deleted_at IS NOT NULL AND deleted_at < ?1
               AND NOT EXISTS (
                 SELECT 1 FROM tasks c
                 WHERE c.parent_id = tasks.id
                   AND (c.deleted_at IS NULL OR c.deleted_at >= ?1))",
            params![before],
        )?;
        tx.commit()?;
        Ok(purged)
    }

    /// Removes for good the projects of removed users that have no tasks left, the inbox
    /// included. Returns how many were removed.
    ///
    /// Removing a user sends their private projects to the trash with their tasks, so a
    /// project goes once the purge of tasks has taken the last of them. A project that still
    /// has a member is never touched, though a removed user's can't have one.
    pub fn purge_removed_users_projects(&mut self) -> Result<usize> {
        let tx = self.tx()?;
        let mut stmt = tx.prepare(
            "SELECT p.id FROM projects p JOIN users u ON u.id = p.owner_id
             WHERE u.removed_at IS NOT NULL
               AND NOT EXISTS (SELECT 1 FROM tasks t WHERE t.project_id = p.id)
               AND NOT EXISTS (SELECT 1 FROM project_members m WHERE m.project_id = p.id)",
        )?;
        let ids = stmt
            .query_map([], |r| r.get::<_, ProjectId>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(stmt);
        for id in &ids {
            delete_project_rows(&tx, *id)?;
        }
        tx.commit()?;
        Ok(ids.len())
    }

    /// Rebuilds the database file to give free pages back to the file system. In WAL mode
    /// the rebuilt pages land in the WAL first, so a checkpoint follows to shrink the main
    /// file right away. Must not run inside a transaction.
    pub fn vacuum(&self) -> Result<()> {
        self.conn.execute_batch("VACUUM")?;
        // Returns a row (busy, log, checkpointed), which `execute_batch` discards. It is a
        // no-op for an in-memory database.
        self.conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        Ok(())
    }
}
