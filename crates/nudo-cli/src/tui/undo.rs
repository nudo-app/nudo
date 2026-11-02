//! What `u` can take back: the changes made in this session, newest last.

use chrono::{DateTime, NaiveDate, Utc};
use nudo_core::model::{Completion, Task, TaskPatch};
use uuid::Uuid;

use crate::client::Client;
use crate::error::Result;

/// How many changes are remembered; the oldest are forgotten first.
pub const LIMIT: usize = 50;

/// A change, with what is needed to revert it.
#[derive(Debug, Clone, PartialEq)]
pub enum Undo {
    /// The task was marked done or not done; this is its completion time before.
    Done {
        id: Uuid,
        completed_at: Option<DateTime<Utc>>,
    },
    Deleted {
        id: Uuid,
    },
    /// The project the task was in before.
    Moved {
        id: Uuid,
        project: Uuid,
    },
    /// The due date before.
    Due {
        id: Uuid,
        due: Option<NaiveDate>,
    },
}

impl Undo {
    /// What reverting does, for the footer.
    pub fn label(&self) -> String {
        match self {
            Undo::Done { .. } => fl!("tui-undo-done"),
            Undo::Deleted { .. } => fl!("tui-undo-delete"),
            Undo::Moved { .. } => fl!("tui-undo-move"),
            Undo::Due { .. } => fl!("tui-undo-due"),
        }
    }

    /// Reverts the change on the server, returning the task as it is now.
    pub fn revert(&self, client: &Client) -> Result<Task> {
        match *self {
            Undo::Done {
                id,
                completed_at: Some(at),
            } => client.complete(
                id,
                Some(&Completion {
                    completed_at: Some(at),
                }),
            ),
            Undo::Done {
                id,
                completed_at: None,
            } => client.uncomplete(id),
            Undo::Deleted { id } => client.restore_task(id),
            Undo::Moved { id, project } => patch(
                client,
                id,
                TaskPatch {
                    project_id: Some(project),
                    ..Default::default()
                },
            ),
            Undo::Due { id, due } => patch(
                client,
                id,
                TaskPatch {
                    due_date: Some(due),
                    ..Default::default()
                },
            ),
        }
    }
}

fn patch(client: &Client, id: Uuid, patch: TaskPatch) -> Result<Task> {
    client.edit_task(&id.to_string(), &patch)
}
