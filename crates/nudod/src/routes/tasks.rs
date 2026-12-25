//! Task routes: list, count, add, read, edit, complete, reorder, delete, restore and search.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::Store;
use nudo_core::api::{Anchor, ReorderRequest, SearchQuery};
use nudo_core::model::{
    Completion, NewTask, NotesVersion, SearchHit, Task, TaskCount, TaskFilter, TaskId, TaskPatch,
};

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::{Actor, ApiJson, ApiPath, ApiQuery};
use crate::writes::{Writer, task_id};

/// The tasks of the projects the actor can reach. A filter on a project they can't reach is
/// not found.
pub(crate) async fn list_tasks(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<Vec<Task>>> {
    let store = state.store().await;
    check_filter(&store, actor, &filter)?;
    Ok(Json(store.list_tasks_for(actor, &filter)?))
}

pub(crate) async fn count_tasks(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<TaskCount>> {
    let store = state.store().await;
    check_filter(&store, actor, &filter)?;
    Ok(Json(store.count_tasks_for(actor, &filter)?))
}

/// A filter that names a project is for a project the actor can reach.
fn check_filter(store: &Store, actor: uuid::Uuid, filter: &TaskFilter) -> nudo_core::Result<()> {
    if let Some(project) = filter.project_id {
        store.check_access(actor, project)?;
    }
    Ok(())
}

pub(crate) async fn add_task(
    writer: Writer,
    ApiJson(new): ApiJson<NewTask>,
) -> ApiResult<(StatusCode, Json<Task>)> {
    let added = writer.add_task(&new).await?;
    let status = if added.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(added.task)))
}

pub(crate) async fn get_task(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let store = state.store().await;
    let id = task_id(&store, actor, &reference)?;
    let mut task = store.live_task(id)?;
    store.as_seen_by(actor, &mut task)?;
    Ok(Json(task))
}

/// The versions of the notes that changes replaced, newest first (ADR 0116).
pub(crate) async fn notes_history(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Vec<NotesVersion>>> {
    let store = state.store().await;
    let id = task_id(&store, actor, &reference)?;
    Ok(Json(store.notes_history_for(actor, id)?))
}

pub(crate) async fn update_task(
    writer: Writer,
    ApiPath(reference): ApiPath<String>,
    ApiJson(patch): ApiJson<TaskPatch>,
) -> ApiResult<Json<Task>> {
    let actor = writer.actor();
    let task = writer
        .write_task(&reference, |store, id| {
            // A task moves to a project, or under a parent, that the actor can reach.
            if let Some(project) = patch.project_id {
                store.check_access(actor, project)?;
            }
            if let Some(Some(parent)) = patch.parent_id {
                store.check_task_access(actor, parent)?;
            }
            store.update_task(id, patch)
        })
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
    let actor = writer.actor();
    let task = writer
        .write_task(&reference, |store, id| match at {
            Some(at) => store.complete_task_at_by(id, at, Some(actor)),
            None => store.complete_task_by(id, Some(actor)),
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
    let actor = writer.actor();
    let task = writer
        .write_task(&reference, |store, id| {
            let (Anchor::After(sibling) | Anchor::Before(sibling)) = anchor;
            store.check_task_access(actor, sibling)?;
            store.reorder_task(id, anchor)
        })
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
    let task = writer.restore_task(id).await?;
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
    Actor(actor): Actor,
    ApiQuery(query): ApiQuery<SearchQuery>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<Vec<SearchHit>>> {
    let store = state.store().await;
    check_filter(&store, actor, &filter)?;
    Ok(Json(store.search_for(actor, &query.q, &filter)?))
}
