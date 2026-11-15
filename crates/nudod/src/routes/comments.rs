//! Comment routes: add a comment to a task, look one up and delete one (ADR 0030).
//! Comments are read with their task, so there is no route to list them; looking one up
//! tells which comment a fragment of an ID names. Both writes announce the task as
//! `task_updated`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::api::AddComment;
use nudo_core::model::Comment;

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::{ApiJson, ApiPath};
use crate::writes::Writer;

/// Adds a comment to the task, given by its full ID or a fragment of it.
pub(crate) async fn add_comment(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
    ApiJson(body): ApiJson<AddComment>,
) -> ApiResult<(StatusCode, Json<Comment>)> {
    let comment = writer.write_in_task(&reference, |store, id| {
        store.add_comment(id, &body.author, &body.body_md)
    })?;
    Ok((StatusCode::CREATED, Json(comment)))
}

/// The comment given by its full ID or a fragment of it, on a live task.
pub(crate) async fn get_comment(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Comment>> {
    Ok(Json(state.store().find_comment(&reference)?))
}

/// Deletes a comment for good, given by its full ID or a fragment of it.
pub(crate) async fn delete_comment(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<StatusCode> {
    writer.delete_comment(&reference)?;
    Ok(StatusCode::NO_CONTENT)
}
