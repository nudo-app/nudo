//! Comment routes: add a comment to a task, look one up, edit its body, withdraw a
//! question and delete it (ADR 0030, 0041, 0103). Comments are read with their task, so there is no route to list
//! them; looking one up tells which comment a fragment of an ID names. All writes
//! announce the task as `task_updated`, and adding one also announces `comment_added`
//! (ADR 0100).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::api::{AddComment, EditComment};
use nudo_core::model::Comment;

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::{Actor, ApiJson, ApiPath};
use crate::writes::Writer;

/// Adds a comment to the task, given by its full ID or a fragment of it.
pub(crate) async fn add_comment(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
    ApiJson(body): ApiJson<AddComment>,
) -> ApiResult<(StatusCode, Json<Comment>)> {
    let comment = writer.add_comment(&reference, &body).await?;
    Ok((StatusCode::CREATED, Json(comment)))
}

/// The comment given by its full ID or a fragment of it, on a live task.
pub(crate) async fn get_comment(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Comment>> {
    Ok(Json(
        state.store().await.find_comment_for(actor, &reference)?,
    ))
}

/// Replaces the body of a comment, given by its full ID or a fragment of it, and returns
/// the comment.
pub(crate) async fn edit_comment(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
    ApiJson(body): ApiJson<EditComment>,
) -> ApiResult<Json<Comment>> {
    Ok(Json(writer.edit_comment(&reference, &body.body_md).await?))
}

/// Withdraws a question, given by its full ID or a fragment of it, and returns it
/// (ADR 0103).
pub(crate) async fn withdraw_comment(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Comment>> {
    Ok(Json(writer.withdraw_comment(&reference).await?))
}

/// Deletes a comment for good, given by its full ID or a fragment of it.
pub(crate) async fn delete_comment(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<StatusCode> {
    writer.delete_comment(&reference).await?;
    Ok(StatusCode::NO_CONTENT)
}
