//! Project routes: list, create, resolve, init, the inbox, paths, move, rename and delete.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::api::{
    CompletionHistory, CompletionsQuery, CreateProject, LinkPathRequest, MoveProjectRequest,
    ProjectPathsQuery, ProjectsQuery, RekeyProjectRequest, RenameProjectRequest, ResolveRequest,
    SetStages,
};
use nudo_core::model::{InitOutcome, Project, ProjectId, ProjectPath, ProjectSummary};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::extract::{Actor, ApiJson, ApiPath, ApiQuery, CallingDevice};
use crate::writes::Writer;

pub(crate) async fn list_projects(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiQuery(query): ApiQuery<ProjectsQuery>,
) -> ApiResult<Json<Vec<ProjectSummary>>> {
    Ok(Json(
        state.store().await.list_projects_for(actor, query.today)?,
    ))
}

/// Creates a project without a directory, with the id the client chose: 201 when it is new,
/// 200 with the project as it is when the id already is one of the user's (ADR 0068).
pub(crate) async fn create_project(
    writer: Writer,
    ApiJson(req): ApiJson<CreateProject>,
) -> ApiResult<(StatusCode, Json<Project>)> {
    let (project, created) = writer.create_project(&req).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(project)))
}

/// Project for an identity resolved by a client. Git repos are created on demand, unless
/// the request says otherwise; plain directories must have been initialized
/// (404 `no_project` otherwise). Not announced on `/events`, even when it creates a project
/// or adds a path alias: other clients see them at their next reload.
pub(crate) async fn resolve_project(
    State(state): State<AppState>,
    Actor(actor): Actor,
    CallingDevice(device): CallingDevice,
    ApiJson(req): ApiJson<ResolveRequest>,
) -> ApiResult<Json<Project>> {
    let project = state
        .write_unannounced(|store| {
            state.check_live(store, device)?;
            let mut project = if req.create {
                store.resolve_project_for(actor, &req.identity, &req.machine)
            } else {
                store.resolve_existing_project_for(actor, &req.identity, &req.machine)
            }?;
            project.role = store.check_access(actor, project.id)?;
            Ok::<_, ApiError>(project)
        })
        .await?;
    Ok(Json(project))
}

/// Turns a directory into a project (409 `nested_project` if a git repo contains it,
/// `project_exists` if its key belongs to a project that has no path here).
pub(crate) async fn init_project(
    writer: Writer,
    ApiJson(req): ApiJson<ResolveRequest>,
) -> ApiResult<Json<InitOutcome>> {
    let outcome = writer
        .write_project(|store, actor| store.init_project_for(actor, &req.identity, &req.machine))
        .await?;
    Ok(Json(outcome))
}

/// The inbox, created the first time it is asked for. That creation is not announced on
/// `/events`.
pub(crate) async fn inbox(
    State(state): State<AppState>,
    Actor(actor): Actor,
    CallingDevice(device): CallingDevice,
) -> ApiResult<Json<Project>> {
    let inbox = state
        .write_unannounced(|store| {
            state.check_live(store, device)?;
            Ok::<_, ApiError>(store.inbox_for(actor)?)
        })
        .await?;
    Ok(Json(inbox))
}

/// Adds a path to a project (409 `path_taken` if another project has it, `nested_project`
/// if that puts a directory inside a repo).
pub(crate) async fn link_path(
    writer: Writer,
    ApiPath(id): ApiPath<ProjectId>,
    ApiJson(req): ApiJson<LinkPathRequest>,
) -> ApiResult<StatusCode> {
    let path = req.path.to_string_lossy();
    writer
        .write_project(|store, actor| store.link_path_for(actor, id, &req.machine, &path))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Replaces a path of a project (404 if it isn't one; 409 `path_taken` or `nested_project`
/// if the new one can't be used).
pub(crate) async fn move_project(
    writer: Writer,
    ApiPath(id): ApiPath<ProjectId>,
    ApiJson(req): ApiJson<MoveProjectRequest>,
) -> ApiResult<Json<Project>> {
    let (from, to) = (req.from.to_string_lossy(), req.to.to_string_lossy());
    let project = writer
        .write_project(|store, actor| store.move_project_for(actor, id, &req.machine, &from, &to))
        .await?;
    Ok(Json(project))
}

/// Gives a repo project the keys of the clone that sends them (409 `project_exists` or
/// `path_taken` if they or its path belong to another project, 404 if `from` isn't a path of
/// the project, 400 for the inbox and directory projects).
pub(crate) async fn rekey_project(
    writer: Writer,
    ApiPath(id): ApiPath<ProjectId>,
    ApiJson(req): ApiJson<RekeyProjectRequest>,
) -> ApiResult<Json<Project>> {
    let from = req.from.as_ref().map(|p| p.to_string_lossy());
    writer
        .require_owner(id, "only the owner of a project can change its key")
        .await?;
    let project = writer
        .write_project(|store, actor| {
            store.rekey_project_for(actor, id, &req.identity, &req.machine, from.as_deref())
        })
        .await?;
    Ok(Json(project))
}

/// Changes a project's name (400 for the inbox or an invalid name).
pub(crate) async fn rename_project(
    writer: Writer,
    ApiPath(id): ApiPath<ProjectId>,
    ApiJson(req): ApiJson<RenameProjectRequest>,
) -> ApiResult<Json<Project>> {
    writer
        .require_owner(id, "only the owner of a project can rename it")
        .await?;
    let project = writer
        .write_project(|store, actor| {
            store.check_access(actor, id)?;
            store.rename_project(id, &req.name)
        })
        .await?;
    Ok(Json(project))
}

/// Sets the stages of a project (ADR 0112). 400 for a list without `open` or `needs-input`,
/// with a repeated, `unknown` or too long id or name, or with more than 32 stages, or for a
/// move that does not go from a stage that disappears to one that stays; 409 `stage_in_use`
/// if a stage that disappears has live tasks and no move. Announces the project and each
/// task it moved.
pub(crate) async fn set_stages(
    writer: Writer,
    ApiPath(id): ApiPath<ProjectId>,
    ApiJson(req): ApiJson<SetStages>,
) -> ApiResult<Json<Project>> {
    writer
        .require_owner(id, "only the owner of a project can change its stages")
        .await?;
    let set = writer.set_stages(id, &req).await?;
    Ok(Json(set.project))
}

/// Removes a project and all its tasks for good (400 for the inbox).
pub(crate) async fn delete_project(
    writer: Writer,
    ApiPath(id): ApiPath<ProjectId>,
) -> ApiResult<StatusCode> {
    writer
        .require_owner(id, "only the owner of a project can delete it")
        .await?;
    writer.delete_project(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A project's completions in UTC quarter hours (404 if it does not exist, ADR 0088).
pub(crate) async fn completions(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiPath(id): ApiPath<ProjectId>,
    ApiQuery(query): ApiQuery<CompletionsQuery>,
) -> ApiResult<Json<CompletionHistory>> {
    let store = state.store().await;
    store.check_access(actor, id)?;
    Ok(Json(store.completion_history(id, query.since)?))
}

/// The completions of every project together, in UTC quarter hours (ADR 0123).
pub(crate) async fn all_completions(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiQuery(query): ApiQuery<CompletionsQuery>,
) -> ApiResult<Json<CompletionHistory>> {
    Ok(Json(
        state
            .store()
            .await
            .all_completion_history_for(actor, query.since)?,
    ))
}

/// Paths of every project on a machine. The server can't see that machine's disk: telling
/// which paths are gone is up to the client.
pub(crate) async fn project_paths(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiQuery(query): ApiQuery<ProjectPathsQuery>,
) -> ApiResult<Json<Vec<ProjectPath>>> {
    Ok(Json(
        state
            .store()
            .await
            .project_paths_for(actor, &query.machine)?,
    ))
}
