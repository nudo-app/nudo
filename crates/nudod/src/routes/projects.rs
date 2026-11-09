//! Project routes: list, resolve, init, the inbox, paths, move, rename and delete.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::api::{
    LinkPathRequest, MoveProjectRequest, ProjectPathsQuery, ProjectsQuery, RenameProjectRequest,
    ResolveRequest,
};
use nudo_core::model::{InitOutcome, Project, ProjectPath, ProjectSummary};
use uuid::Uuid;

use crate::error::ApiResult;
use crate::extract::{ApiJson, ApiPath, ApiQuery};
use crate::{AppState, Event};

pub(crate) async fn list_projects(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<ProjectsQuery>,
) -> ApiResult<Json<Vec<ProjectSummary>>> {
    Ok(Json(state.store().list_projects(query.today)?))
}

/// Project for an identity resolved by a client. Git repos are created on demand, unless
/// the request says otherwise; plain directories must have been initialized
/// (404 `no_project` otherwise).
pub(crate) async fn resolve_project(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<ResolveRequest>,
) -> ApiResult<Json<Project>> {
    let mut store = state.store();
    let project = if req.create {
        store.resolve_project(&req.identity, &req.machine)?
    } else {
        store.resolve_existing_project(&req.identity, &req.machine)?
    };
    Ok(Json(project))
}

/// Turns a directory into a project (409 `nested_project` if a git repo contains it,
/// `project_exists` if its key belongs to a project that has no path here).
pub(crate) async fn init_project(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<ResolveRequest>,
) -> ApiResult<Json<InitOutcome>> {
    let outcome = state.store().init_project(&req.identity, &req.machine)?;
    state.emit(Event::ProjectUpdated {
        project: outcome.project.clone(),
    });
    Ok(Json(outcome))
}

pub(crate) async fn inbox(State(state): State<AppState>) -> ApiResult<Json<Project>> {
    Ok(Json(state.store().inbox()?))
}

/// Adds a path to a project (409 `path_taken` if another project has it, `nested_project`
/// if that puts a directory inside a repo).
pub(crate) async fn link_path(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(req): ApiJson<LinkPathRequest>,
) -> ApiResult<StatusCode> {
    let project = state
        .store()
        .link_path(id, &req.machine, &req.path.to_string_lossy())?;
    state.emit(Event::ProjectUpdated { project });
    Ok(StatusCode::NO_CONTENT)
}

/// Replaces a path of a project (404 if it isn't one; 409 `path_taken` or `nested_project`
/// if the new one can't be used).
pub(crate) async fn move_project(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(req): ApiJson<MoveProjectRequest>,
) -> ApiResult<Json<Project>> {
    let project = state.store().move_project(
        id,
        &req.machine,
        &req.from.to_string_lossy(),
        &req.to.to_string_lossy(),
    )?;
    state.emit(Event::ProjectUpdated {
        project: project.clone(),
    });
    Ok(Json(project))
}

/// Changes a project's name (400 for the inbox or an invalid name).
pub(crate) async fn rename_project(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(req): ApiJson<RenameProjectRequest>,
) -> ApiResult<Json<Project>> {
    let project = state.store().rename_project(id, &req.name)?;
    state.emit(Event::ProjectUpdated {
        project: project.clone(),
    });
    Ok(Json(project))
}

/// Removes a project and all its tasks for good (400 for the inbox).
pub(crate) async fn delete_project(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    state.store().delete_project(id)?;
    state.emit(Event::ProjectDeleted { id });
    Ok(StatusCode::NO_CONTENT)
}

/// Paths of every project on a machine. The server can't see that machine's disk: telling
/// which paths are gone is up to the client.
pub(crate) async fn project_paths(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<ProjectPathsQuery>,
) -> ApiResult<Json<Vec<ProjectPath>>> {
    Ok(Json(state.store().project_paths(&query.machine)?))
}
