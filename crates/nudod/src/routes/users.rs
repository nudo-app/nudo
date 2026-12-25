//! User routes (ADR 2026-12-20, users join an instance by invitation): who the caller is,
//! who is on the instance, and the invitation that adds someone.
//!
//! None announces anything on `/events`: a user is born when their invitation is redeemed
//! (`POST /pair`), and a new user reaches nothing yet.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use chrono::Utc;
use nudo_core::api::{CreateInvitation, Pairing, User};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::extract::{Actor, ApiJson, ApiPath, CallingDevice};
use crate::routes::devices::tie;
use crate::routes::server::require_admin;
use crate::writes::Writer;

/// The user of the session that asks. In open mode that is the admin.
pub(crate) async fn me(
    State(state): State<AppState>,
    Actor(actor): Actor,
) -> ApiResult<Json<User>> {
    // A user who is no longer there has no use for the session that is left.
    let user = state.store().await.user(actor)?;
    user.map(Json).ok_or(ApiError::Unauthorized)
}

/// Every user who is not removed, the admin first: whoever shares a project needs the names.
pub(crate) async fn list_users(
    State(state): State<AppState>,
    Actor(_): Actor,
) -> ApiResult<Json<Vec<User>>> {
    Ok(Json(state.store().await.users()?))
}

/// Creates the code that makes a new user, for the admin only. 409 `name_taken` if a user has
/// the name; a pending invitation for the same name is replaced. Refused in open mode (403
/// `auth_disabled`): there is no session for the new user to have.
pub(crate) async fn invite_user(
    State(state): State<AppState>,
    Actor(actor): Actor,
    CallingDevice(device): CallingDevice,
    ApiJson(body): ApiJson<CreateInvitation>,
) -> ApiResult<(StatusCode, Json<Pairing>)> {
    if !state.session_required() {
        return Err(ApiError::AuthDisabled);
    }
    require_admin(&state, actor)?;
    let invitation = state
        .write_unannounced(|store| {
            state.check_live(store, device)?;
            let invitation = store.immediate(|store| {
                let invitation = store.create_invitation(&body.name, Utc::now())?;
                tie(store, &invitation, device)?;
                Ok(invitation)
            })?;
            Ok::<_, ApiError>(invitation)
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(Pairing {
            code: invitation.code,
            expires_at: invitation.expires_at,
        }),
    ))
}

/// Removes a user, for the admin only (403 `forbidden` for another user). 404 if the user
/// does not exist or was removed already, 400 if the admin removes themself. Their sessions
/// are revoked, the shared projects they owned pass to the oldest other member and the
/// private ones go to the trash, and their name is free (see `Store::remove_user`). 204.
pub(crate) async fn remove_user(
    State(state): State<AppState>,
    writer: Writer,
    ApiPath(id): ApiPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    require_admin(&state, writer.actor())?;
    writer.remove_user(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
