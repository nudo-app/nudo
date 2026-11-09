//! Removing soft-deleted tasks for good, and giving the space back.

use chrono::{DateTime, Utc};
use rusqlite::params;

use super::Store;
use crate::Result;

impl Store {
    /// Removes for good the tasks deleted before `before`. Returns how many were removed.
    ///
    /// A parent and its subtasks go in the same statement, as foreign keys are checked at
    /// its end. A deleted task that still has a subtask not being purged is kept, so the
    /// purge never breaks a `parent_id`. That can't happen today (deleting a task deletes
    /// its subtasks, and a subtask can't be restored under a deleted parent), but the guard
    /// keeps the statement safe. The search index is cleaned by the `tasks_fts` trigger.
    pub fn purge_deleted_tasks(&mut self, before: DateTime<Utc>) -> Result<usize> {
        let tx = self.conn.transaction()?;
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
