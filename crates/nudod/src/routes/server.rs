//! Routes about the server itself rather than the data: health, shutdown and backups.

use axum::Json;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use nudo_core::api::{API_VERSION, Health};

use crate::client_ip::Client;
use crate::error::{ApiError, ApiResult};
use crate::extract::Actor;
use crate::{AppState, BackupError, BackupStatus};

pub(crate) async fn health() -> Json<Health> {
    Json(Health {
        status: "ok".into(),
        version: nudo_core::VERSION.into(),
        api_version: API_VERSION,
    })
}

/// Stops the server. Only accepted from this machine: a remote server is stopped
/// where it runs (e.g. `docker stop`). A request that went through a proxy carries
/// `X-Forwarded-For` and is refused even if the proxy runs here, so that whoever reaches the
/// server through one cannot stop it (ADR 0050).
pub(crate) async fn shutdown(
    State(state): State<AppState>,
    Actor(actor): Actor,
    Extension(client): Extension<Client>,
) -> ApiResult<StatusCode> {
    require_admin(&state, actor)?;
    if !client.ip.is_loopback() || client.forwarded {
        return Err(ApiError::Forbidden(
            "the server can only be stopped from its own machine",
        ));
    }
    tracing::info!("shutdown requested");
    state.shutdown();
    Ok(StatusCode::ACCEPTED)
}

/// What only the admin does: the server and its backups are the instance's, not a user's.
pub(crate) fn require_admin(state: &AppState, actor: uuid::Uuid) -> ApiResult<()> {
    if actor == state.admin() {
        Ok(())
    } else {
        Err(ApiError::Forbidden("only the admin can do this"))
    }
}

pub(crate) async fn backup_status(
    State(state): State<AppState>,
    Actor(actor): Actor,
) -> ApiResult<Json<BackupStatus>> {
    require_admin(&state, actor)?;
    // It reads the backup folder, so it runs on a blocking thread.
    let status = tokio::task::spawn_blocking(move || state.backup_status())
        .await
        .map_err(|e| BackupError::Join(e.to_string()))?;
    Ok(Json(status))
}

/// Takes a snapshot right away, whether or not there are changes.
pub(crate) async fn backup_now(
    State(state): State<AppState>,
    Actor(actor): Actor,
) -> ApiResult<Json<nudo_core::backup::Snapshot>> {
    require_admin(&state, actor)?;
    let snapshot = tokio::task::spawn_blocking(move || state.backup_now())
        .await
        .map_err(|e| BackupError::Join(e.to_string()))??;
    Ok(Json(snapshot))
}
