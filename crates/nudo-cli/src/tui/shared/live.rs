//! What the live stream announces that the state cares about: which task changed and
//! how, and why the connection is down ([`Offline`], from `crate::events`). The stream
//! itself is followed in `crate::events`, and `runtime/live.rs` tells the TUI of it.

use nudo_core::model::{ProjectId, TaskId};

pub use crate::events::Offline;

/// What happened to one task, as the server announced it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskChange {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Created,
    Updated,
    Deleted,
}
