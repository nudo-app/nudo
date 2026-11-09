//! Task routes: list, count, add, read, edit, complete, reorder, delete, restore and search.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::Store;
use nudo_core::api::{ReorderRequest, SearchQuery};
use nudo_core::model::{Completion, NewTask, SearchHit, Task, TaskCount, TaskFilter, TaskPatch};
use uuid::Uuid;

use crate::error::ApiResult;
use crate::extract::{ApiJson, ApiPath, ApiQuery};
use crate::{AppState, Event};

/// A task can be addressed by its full UUID or by a short fragment of it.
fn task_id(store: &Store, reference: &str) -> nudo_core::Result<Uuid> {
    match Uuid::parse_str(reference) {
        Ok(id) => Ok(id),
        Err(_) => Ok(store.find_task(reference)?.id),
    }
}

pub(crate) async fn list_tasks(
    State(state): State<AppState>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<Vec<Task>>> {
    Ok(Json(state.store().list_tasks(&filter)?))
}

pub(crate) async fn count_tasks(
    State(state): State<AppState>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<TaskCount>> {
    Ok(Json(state.store().count_tasks(&filter)?))
}

pub(crate) async fn add_task(
    State(state): State<AppState>,
    ApiJson(new): ApiJson<NewTask>,
) -> ApiResult<(StatusCode, Json<Task>)> {
    let task = state.store().add_task(new)?;
    state.emit(Event::TaskCreated { task: task.clone() });
    Ok((StatusCode::CREATED, Json(task)))
}

pub(crate) async fn get_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let store = state.store();
    let id = task_id(&store, &reference)?;
    Ok(Json(store.live_task(id)?))
}

pub(crate) async fn update_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
    ApiJson(patch): ApiJson<TaskPatch>,
) -> ApiResult<Json<Task>> {
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        store.update_task(id, patch)?
    };
    state.emit(Event::TaskUpdated { task: task.clone() });
    Ok(Json(task))
}

/// The body is optional: without one, or without `completed_at`, the task is completed now.
pub(crate) async fn complete_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
    body: Option<ApiJson<Completion>>,
) -> ApiResult<Json<Task>> {
    let at = body.and_then(|ApiJson(c)| c.completed_at);
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        match at {
            Some(at) => store.complete_task_at(id, at)?,
            None => store.complete_task(id)?,
        }
    };
    state.emit(Event::TaskUpdated { task: task.clone() });
    Ok(Json(task))
}

pub(crate) async fn uncomplete_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        store.uncomplete_task(id)?
    };
    state.emit(Event::TaskUpdated { task: task.clone() });
    Ok(Json(task))
}

/// Moves a task next to one of its siblings. Renumbering the siblings, when the gap between
/// two positions runs out, is not announced: the event carries only the moved task, so a
/// consumer that tracks positions should reload the list.
pub(crate) async fn reorder_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
    ApiJson(request): ApiJson<ReorderRequest>,
) -> ApiResult<Json<Task>> {
    let anchor = request.anchor()?;
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        store.reorder_task(id, anchor)?
    };
    state.emit(Event::TaskUpdated { task: task.clone() });
    Ok(Json(task))
}

/// Undoes a delete. Short IDs don't reach deleted tasks, so this takes a full ID.
pub(crate) async fn restore_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let id = Uuid::parse_str(&reference)
        .map_err(|_| nudo_core::Error::Invalid(format!("invalid ID: '{reference}'")))?;
    let task = state.store().restore_task(id)?;
    state.emit(Event::TaskCreated { task: task.clone() });
    Ok(Json(task))
}

pub(crate) async fn delete_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<StatusCode> {
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        let task = store.live_task(id)?;
        store.delete_task(id)?;
        task
    };
    state.emit(Event::TaskDeleted {
        id: task.id,
        project_id: task.project_id,
    });
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn search(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<SearchQuery>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<Vec<SearchHit>>> {
    Ok(Json(state.store().search(&query.q, &filter)?))
}
