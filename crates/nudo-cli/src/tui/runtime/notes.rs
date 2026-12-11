//! The server call that saves the notes of a task.

use nudo_core::model::{TaskId, TaskPatch};

use super::effect::{EffectResult, Feedback};
use crate::client::Client;
use crate::error::Result;

/// Saves `notes` as the notes of the task `id`, written by `author` for their history. The
/// server refuses them with `notes_changed` unless the notes still hash to `base`.
pub(super) fn save(
    client: &Client,
    id: TaskId,
    notes: String,
    base: Option<String>,
    author: String,
) -> Result<EffectResult> {
    let patch = TaskPatch {
        notes_md: Some(notes),
        if_notes_hash: base,
        author: (!author.is_empty()).then_some(author),
        ..TaskPatch::default()
    };
    client.edit_task(&id.to_string(), &patch)?;
    Ok(EffectResult {
        feedback: Some(Feedback::NotesSaved),
        ..EffectResult::default()
    })
}
