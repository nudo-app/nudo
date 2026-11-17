//! Routes about the server itself rather than the data: health, shutdown and backups.

use std::net::SocketAddr;

use axum::Json;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use nudo_core::api::{API_VERSION, Health};

use crate::error::{ApiError, ApiResult};
use crate::{AppState, BackupError, BackupStatus};

pub(crate) async fn health() -> Json<Health> {
    Json(Health {
        status: "ok".into(),
        version: nudo_core::VERSION.into(),
        api_version: API_VERSION,
    })
}

/// Stops the server. Only accepted from this machine: a remote server is stopped
/// where it runs (e.g. `docker stop`).
pub(crate) async fn shutdown(State(state): State<AppState>, req: Request) -> ApiResult<StatusCode> {
    // Present when served by `nudod`; absent only when the router is called directly (tests).
    if let Some(ConnectInfo(peer)) = req.extensions().get::<ConnectInfo<SocketAddr>>()
        && !peer.ip().is_loopback()
    {
        return Err(ApiError::Forbidden(
            "the server can only be stopped from its own machine",
        ));
    }
    tracing::info!("shutdown requested");
    state.shutdown();
    Ok(StatusCode::ACCEPTED)
}

pub(crate) async fn backup_status(State(state): State<AppState>) -> Json<BackupStatus> {
    Json(state.backup_status())
}

/// Takes a snapshot right away, whether or not there are changes.
pub(crate) async fn backup_now(
    State(state): State<AppState>,
) -> ApiResult<Json<nudo_core::backup::Snapshot>> {
    let snapshot = tokio::task::spawn_blocking(move || state.backup_now())
        .await
        .map_err(|e| BackupError::Join(e.to_string()))??;
    Ok(Json(snapshot))
}
