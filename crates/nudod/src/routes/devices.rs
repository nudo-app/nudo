//! Device routes (ADR 0048): creating a pairing code, and redeeming one for a session.
//!
//! Neither announces anything on `/events`: a pairing or a new session is not something
//! a client shows.

use axum::Json;
use axum::extract::{Extension, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use chrono::Utc;
use nudo_core::api::{CreatePairing, PairRequest, Paired, Pairing};

use crate::AppState;
use crate::attempts::Surface;
use crate::client_ip::Client;
use crate::error::{ApiError, ApiResult};
use crate::extract::ApiJson;

/// Creates a code for a new device. It needs a session, so it is refused in open mode
/// (403 `auth_disabled`): sessions are born only on a protected server (R2).
pub(crate) async fn create_pairing(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<CreatePairing>,
) -> ApiResult<(StatusCode, Json<Pairing>)> {
    if !state.session_required() {
        return Err(ApiError::AuthDisabled);
    }
    let pairing =
        state.write_unannounced(|store| store.create_pairing(&body.device_name, Utc::now()))?;
    Ok((
        StatusCode::CREATED,
        Json(Pairing {
            code: pairing.code,
            expires_at: pairing.expires_at,
        }),
    ))
}

/// Redeems a code for a new session and returns its token, once. A code that is wrong,
/// expired or already used is 400 `invalid_code`, whichever it is. The first redemption
/// makes the server require sessions from then on (R1).
pub(crate) async fn pair(
    State(state): State<AppState>,
    Extension(client): Extension<Client>,
    ApiJson(body): ApiJson<PairRequest>,
) -> ApiResult<impl IntoResponse> {
    let Some(paired) =
        state.write_unannounced(|store| store.redeem_pairing(&body.code, Utc::now()))?
    else {
        state.note_failure(Surface::Pair, &client, "POST /pair: invalid_code");
        return Err(ApiError::InvalidCode);
    };
    state.require_sessions();
    tracing::info!("paired the device {:?}", paired.session.device_name);
    // The answer holds a token that is shown once: no cache may keep it.
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(Paired {
            token: paired.token,
            device: paired.session.device_name,
        }),
    ))
}
