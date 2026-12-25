//! Project member routes (ADR 2026-12-20, users join an instance by invitation): who a
//! project is shared with, sharing it and removing a member, or leaving.
//!
//! The change announces the project on `/events` to the members it keeps, and tells the
//! streams of the user it concerns that the projects they reach changed; see
//! [`Writer::add_member`] and [`Writer::remove_member`].

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::api::{AcceptInvitation, AddMember, ProjectInvitation, ProjectMember};
use nudo_core::model::{Project, ProjectId};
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

/// Invites a user to a project as an editor, for its owner only (403 `forbidden` for an editor, 404 for
/// anyone who can't reach it). 404 if the user doesn't exist, 400 for the inbox or a role
/// other than `editor`. 201 with the `pending` member, or 200 if they were a member or invited
/// already.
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

/// The pending invitations of the caller, the oldest first.
pub(crate) async fn list_invitations(
    State(state): State<AppState>,
    Actor(actor): Actor,
) -> ApiResult<Json<Vec<ProjectInvitation>>> {
    Ok(Json(state.store().await.invitations_of(actor)?))
}

/// Accepts an invitation of the caller and answers the project. 404 without one, 409
/// `key_taken` if a key they accept already leads them to another project.
pub(crate) async fn accept_invitation(
    writer: Writer,
    ApiPath(id): ApiPath<ProjectId>,
    ApiJson(body): ApiJson<AcceptInvitation>,
) -> ApiResult<Json<Project>> {
    let change = writer.accept_invitation(id, &body.keys).await?;
    Ok(Json(change.project))
}

/// Declines an invitation of the caller (404 without one).
pub(crate) async fn decline_invitation(
    writer: Writer,
    ApiPath(id): ApiPath<ProjectId>,
) -> ApiResult<StatusCode> {
    writer.decline_invitation(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
