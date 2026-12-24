//! The tree of tasks: what a parent can take, and deleting and restoring a task with its
//! subtasks.

use chrono::Utc;
use rusqlite::params;

use super::Store;
use crate::model::{ProjectId, Task, TaskId};
use crate::{Error, Rejection, Result};

impl Store {
    /// Checks that `parent` can take a subtask in `project`: it is a live, top-level task
    /// of that project.
    pub(super) fn check_parent(&self, project: ProjectId, parent: TaskId) -> Result<()> {
        let parent = self.live_task(parent)?;
        if parent.project_id != project {
            return Err(Error::Rejected(Rejection::ParentInOtherProject));
        }
        if parent.parent_id.is_some() {
            return Err(Error::Rejected(Rejection::SubtaskTooDeep));
        }
        Ok(())
    }

    /// Checks that `task` can become a subtask of `parent`: not itself, a parent that can
    /// take a subtask in the task's project, and no live subtasks of its own.
    fn check_new_parent(&self, task: &Task, parent: TaskId) -> Result<()> {
        if parent == task.id {
            return Err(Error::Rejected(Rejection::OwnParent));
        }
        self.check_parent(task.project_id, parent)?;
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

    /// Soft-deletes a task and its subtasks. [`Self::restore_task`] brings them back.
    pub fn delete_task(&mut self, id: TaskId) -> Result<()> {
        self.live_task(id)?;
        self.conn.execute(
            "UPDATE tasks SET deleted_at = ?2, updated_at = ?2
             WHERE (id = ?1 OR parent_id = ?1) AND deleted_at IS NULL",
            params![id, Utc::now()],
        )?;
        Ok(())
    }

    /// Undoes [`Self::delete_task`]: brings back the task and the subtasks that delete
    /// removed with it, which share its `deleted_at`. Subtasks deleted earlier stay deleted.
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
            "UPDATE tasks SET deleted_at = NULL, updated_at = ?3
             WHERE id = ?1 OR (parent_id = ?1 AND deleted_at = ?2)",
            params![id, deleted_at, Utc::now()],
        )?;
        self.task(id)
    }
}
