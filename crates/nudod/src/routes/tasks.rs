//! Task routes: list, count, add, read, edit, complete, reorder, delete, restore and search.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::Store;
use nudo_core::api::{ReorderRequest, SearchQuery};
use nudo_core::model::{
    Completion, NewTask, NotesVersion, SearchHit, Task, TaskCount, TaskFilter, TaskId, TaskPatch,
};

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::{ApiJson, ApiPath, ApiQuery};
use crate::writes::{Writer, task_id};

pub(crate) async fn list_tasks(
    State(state): State<AppState>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<Vec<Task>>> {
    Ok(Json(state.store().await.list_tasks(&filter)?))
}

pub(crate) async fn count_tasks(
    State(state): State<AppState>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<TaskCount>> {
    Ok(Json(state.store().await.count_tasks(&filter)?))
}

pub(crate) async fn add_task(
    writer: Writer,
    ApiJson(new): ApiJson<NewTask>,
) -> ApiResult<(StatusCode, Json<Task>)> {
    let added = writer.add_task(|store| store.create_task(&new)).await?;
    let status = if added.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(added.task)))
}

pub(crate) async fn get_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let store = state.store().await;
    let id = task_id(&store, &reference)?;
    Ok(Json(store.live_task(id)?))
}

/// The versions of the notes that changes replaced, newest first (ADR 0116).
pub(crate) async fn notes_history(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Vec<NotesVersion>>> {
    let store = state.store().await;
    let id = task_id(&store, &reference)?;
    Ok(Json(store.notes_history(id)?))
}

pub(crate) async fn update_task(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
    ApiJson(patch): ApiJson<TaskPatch>,
) -> ApiResult<Json<Task>> {
    let task = writer
        .write_task(&reference, |store, id| store.update_task(id, patch))
        .await?;
    Ok(Json(task))
}

/// The body is optional: without one, or without `completed_at`, the task is completed now.
pub(crate) async fn complete_task(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
    body: Option<ApiJson<Completion>>,
) -> ApiResult<Json<Task>> {
    let at = body.and_then(|ApiJson(c)| c.completed_at);
    let task = writer
        .write_task(&reference, |store, id| match at {
            Some(at) => store.complete_task_at(id, at),
            None => store.complete_task(id),
        })
        .await?;
    Ok(Json(task))
}

pub(crate) async fn uncomplete_task(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let task = writer
        .write_task(&reference, Store::uncomplete_task)
        .await?;
    Ok(Json(task))
}

/// Moves a task next to one of its siblings. Renumbering the siblings, when the gap between
/// two positions runs out, is not announced: the event carries only the moved task, so a
/// consumer that tracks positions should reload the list.
pub(crate) async fn reorder_task(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
    ApiJson(request): ApiJson<ReorderRequest>,
) -> ApiResult<Json<Task>> {
    let anchor = request.anchor()?;
    let task = writer
        .write_task(&reference, |store, id| store.reorder_task(id, anchor))
        .await?;
    Ok(Json(task))
}

/// Undoes a delete. Short IDs don't reach deleted tasks, so this takes a full ID.
pub(crate) async fn restore_task(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let id = reference.parse::<TaskId>().map_err(|_| {
        nudo_core::Error::Rejected(nudo_core::Rejection::InvalidId {
            id: reference.clone(),
        })
    })?;
    let task = writer.create_task(|store| store.restore_task(id)).await?;
    Ok(Json(task))
}

pub(crate) async fn delete_task(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<StatusCode> {
    writer.delete_task(&reference).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn search(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<SearchQuery>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<Vec<SearchHit>>> {
    Ok(Json(state.store().await.search(&query.q, &filter)?))
}
