//! Project member routes (ADR 2026-12-20, users join an instance by invitation): who a
//! project is shared with, sharing it and removing a member, or leaving.
//!
//! The change announces the project on `/events` to the members it keeps, and tells the
//! streams of the user it concerns that the projects they reach changed; see
//! [`Writer::add_member`] and [`Writer::remove_member`].

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::api::{AddMember, ProjectMember};
use nudo_core::model::ProjectId;
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::{Actor, ApiJson, ApiPath};
use crate::writes::Writer;

/// The members of a project, the owner first. 404 if the caller can't reach the project.
pub(crate) async fn list_members(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiPath(id): ApiPath<ProjectId>,
) -> ApiResult<Json<Vec<ProjectMember>>> {
    Ok(Json(state.store().await.members(actor, id)?))
}

/// Shares a project as an editor, for its owner only (403 `forbidden` for an editor, 404 for
/// anyone who can't reach it). 404 if the user doesn't exist, 400 for the inbox or a role
/// other than `editor`, 409 `key_taken` if the user reaches a project with its key. 201 with
/// the new member, or 200 if they were one already.
pub(crate) async fn add_member(
    writer: Writer,
    ApiPath(id): ApiPath<ProjectId>,
    ApiJson(body): ApiJson<AddMember>,
) -> ApiResult<(StatusCode, Json<ProjectMember>)> {
    let change = writer.add_member(id, body.user_id, body.role).await?;
    let status = if change.changed {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(change.member)))
}

/// Removes a member: the owner removes anyone, and a member removes themself, which is
/// leaving. 403 `forbidden` for a member who removes another, 400 for the owner, who can't
/// leave without deleting the project, 404 if the user is not a member.
pub(crate) async fn remove_member(
    writer: Writer,
    ApiPath((id, user)): ApiPath<(ProjectId, Uuid)>,
) -> ApiResult<StatusCode> {
    writer.remove_member(id, user).await?;
    Ok(StatusCode::NO_CONTENT)
}
