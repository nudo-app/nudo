//! The server calls that add and remove a dependency between two tasks.

use nudo_core::model::{TaskId, short_id};

use super::effect::{EffectResult, Feedback, feedback};
use crate::client::Client;
use crate::error::{Error, Result};

/// Makes `task` depend on `depends_on`.
pub(super) fn add_dependency(
    client: &Client,
    task: TaskId,
    depends_on: TaskId,
) -> Result<EffectResult> {
    client
        .add_dependency(&task.to_string(), &depends_on.to_string())
        .map_err(|err| cycle_error(err, task, depends_on))?;
    Ok(feedback(Feedback::DependencyAdded))
}

/// Removes the dependency of `task` on `depends_on`.
pub(super) fn remove_dependency(
    client: &Client,
    task: TaskId,
    depends_on: TaskId,
) -> Result<EffectResult> {
    client.remove_dependency(&task.to_string(), &depends_on.to_string())?;
    Ok(feedback(Feedback::DependencyRemoved))
}

/// `err`, in the user's language when it is a cycle: the server's text is English.
fn cycle_error(err: Error, task: TaskId, depends_on: TaskId) -> Error {
    if err.code() != "dependency_cycle" {
        return err;
    }
    Error::Refused {
        code: "dependency_cycle",
        message: fl!(
            "error-dependency-cycle",
            task = short_id(&task),
            on = short_id(&depends_on)
        ),
    }
}
