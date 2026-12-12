//! The server calls of the comments that carry a reply or a question (ADR 0103): adding a
//! comment or a reply, and putting into words the refusal of a stage change while the task
//! has open questions.

use nudo_core::model::{CommentId, TaskId};

use super::effect::{EffectResult, Feedback, Select, feedback};
use crate::client::{Client, NewComment};
use crate::error::{Error, Result};

/// Adds a comment by `author` to the task `id`, a reply to the comment `reply_to` of it if
/// there is one. `ready` and `released` (whether the task is `ready`, and whether the reply
/// sends it back to `open`) are for the footer.
pub(super) fn add(
    client: &Client,
    id: TaskId,
    author: &str,
    body: &str,
    reply_to: Option<CommentId>,
    (ready, released): (bool, bool),
) -> Result<EffectResult> {
    let reply = reply_to.map(|comment| comment.to_string());
    let new = NewComment {
        reply_to: reply.as_deref(),
        ..NewComment::note(author, body)
    };
    let comment = client.add_comment(&id.to_string(), &new)?;
    Ok(EffectResult {
        select: Some(Select::Commented(id, comment.id)),
        feedback: Some(Feedback::Commented { ready, released }),
        ..EffectResult::default()
    })
}

/// `err`, in the user's language and naming the open questions when it says the task has
/// some: the server's text is English and names full IDs.
pub(super) fn questions_error(client: &Client, err: Error, task: TaskId) -> Error {
    if err.code() != "open_questions" {
        return err;
    }
    match client.task(&task.to_string()) {
        Ok(task) => crate::commands::comments::open_questions_error(&task).unwrap_or(err),
        Err(_) => err,
    }
}

/// Replaces the body of the comment `id`.
pub(super) fn edit_comment(client: &Client, id: CommentId, body: &str) -> Result<EffectResult> {
    client.edit_comment(&id.to_string(), body)?;
    Ok(feedback(Feedback::CommentEdited))
}

/// Deletes the comment `id`.
pub(super) fn delete_comment(client: &Client, id: CommentId) -> Result<EffectResult> {
    client.delete_comment(&id.to_string())?;
    Ok(feedback(Feedback::CommentDeleted))
}
