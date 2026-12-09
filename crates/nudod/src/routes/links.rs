//! Remote link routes: link a task to an issue, a pull request or a web page, unlink it,
//! and find the tasks that have an item (ADR 0038, 0039, 0094). Links are read with their task, so there
//! is no route to list them. Both writes announce the task as `task_updated`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::api::{AddLink, LinkQuery};
use nudo_core::model::{Task, TaskLink};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::extract::{ApiJson, ApiPath, ApiQuery};
use crate::writes::Writer;

/// Links a task, given by its full ID or a fragment of it, to an item. Answers 201 with
/// the new link, or 200 with the link the task already had for that item.
pub(crate) async fn add_link(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
    ApiJson(body): ApiJson<AddLink>,
) -> ApiResult<(StatusCode, Json<TaskLink>)> {
    let linked = writer
        .write_in_task(&reference, |store, id| {
            store.link_task(
                id,
                &body.url,
                body.service.as_deref(),
                body.new_remote,
                body.name.as_deref(),
            )
        })
        .await?;
    let status = if linked.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(linked.link)))
}

/// Unlinks a link of the task, named by its full ID or a fragment of it. The task has to
/// hold it: a fragment is only looked for among that task's live links.
pub(crate) async fn delete_link(
    writer: Writer,
    ApiPath((task, link)): ApiPath<(String, String)>,
) -> ApiResult<StatusCode> {
    writer
        .write_in_task(&task, |store, id| store.detach_link(id, &link))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The task of the oldest live link to the item at the URL, deleted or not; 404 if no
/// task has it. Kept for clients that predate [`tasks_for_url`].
pub(crate) async fn task_for_url(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<LinkQuery>,
) -> ApiResult<Json<Task>> {
    let task = state
        .store()
        .await
        .tasks_for_url(&query.url, query.service.as_deref())?
        .into_iter()
        .next();
    task.map(Json).ok_or_else(|| {
        ApiError::from(nudo_core::Error::not_found(
            nudo_core::Entity::Link,
            &query.url,
        ))
    })
}

/// Every task with a live link to the item at the URL, deleted or not, the oldest link
/// first: `[]` when there is none, never 404.
pub(crate) async fn tasks_for_url(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<LinkQuery>,
) -> ApiResult<Json<Vec<Task>>> {
    let tasks = state
        .store()
        .await
        .tasks_for_url(&query.url, query.service.as_deref())?;
    Ok(Json(tasks))
}
