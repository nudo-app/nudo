//! Device routes (ADR 0048): listing and revoking devices, creating a pairing code, and
//! redeeming one for a session.
//!
//! None announces anything on `/events`: a pairing, a new session or a revocation is not
//! something a client shows. A revocation ends the event streams of the session instead,
//! and the first pairing ends those opened without a session.

use axum::Json;
use axum::extract::{Extension, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use chrono::Utc;
use nudo_core::api::{CreatePairing, Device, PairRequest, Paired, Pairing};
use nudo_core::store::hash_token;
use uuid::Uuid;

use crate::AppState;
use crate::attempts::Surface;
use crate::client_ip::Client;
use crate::error::{ApiError, ApiResult};
use crate::extract::{Actor, ApiJson, ApiPath, CallingDevice};

/// The devices with a session that is not revoked, the one that asks marked as `current`.
/// Refused in open mode (403 `auth_disabled`), where there are no devices.
pub(crate) async fn list_devices(
    State(state): State<AppState>,
    Actor(actor): Actor,
    CallingDevice(device): CallingDevice,
) -> ApiResult<Json<Vec<Device>>> {
    if !state.session_required() {
        return Err(ApiError::AuthDisabled);
    }
    Ok(Json(state.devices(actor, device).await?))
}

/// Revokes a device, given by its ID or a fragment of it, and cuts its `/events` streams.
/// Revoking one twice, or the device that asks, is allowed. A device that is not revoked
/// again keeps the time it was revoked at.
pub(crate) async fn revoke_device(
    State(state): State<AppState>,
    Actor(actor): Actor,
    CallingDevice(device): CallingDevice,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<StatusCode> {
    if !state.session_required() {
        return Err(ApiError::AuthDisabled);
    }
    state.revoke_device(actor, device, &reference).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The code stops working if the session that asked for it is revoked before it is used.
pub(super) fn tie(
    store: &mut nudo_core::Store,
    pairing: &nudo_core::store::NewPairing,
    device: Option<Uuid>,
) -> nudo_core::Result<()> {
    device.map_or(Ok(()), |device| store.tie_pairing(pairing.id, device))
}

/// Creates a code for a new device. It needs a session, so it is refused in open mode
/// (403 `auth_disabled`): sessions are born only on a protected server (R2).
pub(crate) async fn create_pairing(
    State(state): State<AppState>,
    Actor(actor): Actor,
    CallingDevice(device): CallingDevice,
    ApiJson(body): ApiJson<CreatePairing>,
) -> ApiResult<(StatusCode, Json<Pairing>)> {
    if !state.session_required() {
        return Err(ApiError::AuthDisabled);
    }
    let pairing = state
        .write_unannounced(|store| {
            state.check_live(store, device)?;
            let pairing = store.immediate(|store| {
                let pairing = store.create_pairing_for(actor, &body.device_name, Utc::now())?;
                tie(store, &pairing, device)?;
                Ok(pairing)
            })?;
            Ok::<_, ApiError>(pairing)
        })
        .await?;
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
    let Some(paired) = state
        .write_unannounced(|store| {
            let paired =
                store.redeem_pairing_as(&body.code, body.device_name.as_deref(), Utc::now())?;
            if let Some(paired) = &paired {
                state.cache_session(hash_token(&paired.token), paired.session.clone());
                // Under the lock, so that no write let in without a session follows this one.
                state.require_sessions();
                if paired.invited {
                    // Under the store lock, as the rule of the function asks: no event
                    // reaches the new user with a set that does not know them.
                    state.membership_changed(paired.session.user_id);
                }
            }
            Ok::<_, nudo_core::Error>(paired)
        })
        .await?
    else {
        state.note_failure(Surface::Pair, &client, "POST /pair: invalid_code");
        return Err(ApiError::InvalidCode);
    };
    if paired.invited {
        tracing::info!(
            "added the user of the device {:?}",
            paired.session.device_name
        );
    } else {
        tracing::info!("paired the device {:?}", paired.session.device_name);
    }
    // The answer holds a token that is shown once: no cache may keep it.
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(Paired {
            token: paired.token,
            device: paired.session.device_name,
        }),
    ))
}
