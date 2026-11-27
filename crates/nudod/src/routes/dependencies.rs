//! Dependency routes: make a task depend on another and stop it (ADR 0059). Dependencies
//! are read with their task, so there is no route to list them. Both writes announce the
//! two tasks they change as `task_updated`, the dependent one first.

use axum::Json;
use axum::http::StatusCode;
use nudo_core::api::AddDependency;
use nudo_core::model::Task;

use crate::error::ApiResult;
use crate::extract::{ApiJson, ApiPath};
use crate::writes::Writer;

/// Makes a task, given by its full ID or a fragment of it, depend on another, given the
/// same way. Answers 201 with the dependent task, or 200 with it unchanged if it already
/// had the dependency.
pub(crate) async fn add_dependency(
    writer: Writer,
    ApiPath(task): ApiPath<String>,
    ApiJson(body): ApiJson<AddDependency>,
) -> ApiResult<(StatusCode, Json<Task>)> {
    let (added, task) = writer
        .write_dependency(&task, &body.depends_on, |store, task, depends_on| {
            store.add_dependency(task, depends_on)
        })
        .await?;
    let status = if added.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(task)))
}

/// Stops a task depending on another, both given by their full IDs or fragments of them.
pub(crate) async fn remove_dependency(
    writer: Writer,
    ApiPath((task, depends_on)): ApiPath<(String, String)>,
) -> ApiResult<StatusCode> {
    writer
        .write_dependency(&task, &depends_on, |store, task, depends_on| {
            store.remove_dependency(task, depends_on)
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
