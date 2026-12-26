//! Extractors for JSON bodies, queries and paths. axum's own extractors reject with
//! `text/plain`; these answer with an `ApiError` instead.

use std::convert::Infallible;
use std::time::Duration;

use axum::Json;
use axum::extract::{FromRequest, FromRequestParts, OptionalFromRequest, Path, Query, Request};
use axum::http::request::Parts;
use nudo_core::store::Session;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::{ApiError, AppState};

/// The user a request acts for: the owner of its session, and in open mode, where there
/// are no sessions, the admin. Every route that touches data takes it, and the store
/// checks what it may reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Actor(pub(crate) Uuid);

/// The user of the session that [`crate::auth::authorize`] put in the request, or the admin
/// when it put none.
pub(crate) fn acting_user(parts: &Parts, state: &AppState) -> Uuid {
    parts
        .extensions
        .get::<Session>()
        .map_or_else(|| state.admin(), |session| session.user_id)
}

/// The device a request came from: the id of the session that [`crate::auth::authorize`] put
/// in it, `None` in open mode. A route that writes without a [`Writer`](crate::writes::Writer)
/// takes it for [`AppState::check_live`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct CallingDevice(pub(crate) Option<Uuid>);

impl FromRequestParts<AppState> for CallingDevice {
    type Rejection = Infallible;

    /// Ready at once: the session is already in the request.
    fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> impl Future<Output = Result<Self, Infallible>> + Send {
        std::future::ready(Ok(Self(device(parts))))
    }
}

/// What [`CallingDevice`] holds, of the parts of a request.
pub(crate) fn device(parts: &Parts) -> Option<Uuid> {
    parts.extensions.get::<Session>().map(|session| session.id)
}

impl FromRequestParts<AppState> for Actor {
    type Rejection = Infallible;

    /// Ready at once: the session is already in the request.
    fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> impl Future<Output = Result<Self, Infallible>> + Send {
        std::future::ready(Ok(Self(acting_user(parts, state))))
    }
}

/// How long the body of a request may take to arrive, all of it: a client that leaves one
/// half sent, or drips it, would otherwise keep its connection open for as long as it likes.
const BODY_TIMEOUT: Duration = Duration::from_secs(30);

/// Runs `read`, which receives a body, for up to [`BODY_TIMEOUT`]. It runs before the
/// handler, so a request that runs out of time has written nothing.
async fn in_time<T, E: Into<ApiError>>(
    read: impl Future<Output = Result<T, E>>,
) -> Result<T, ApiError> {
    match tokio::time::timeout(BODY_TIMEOUT, read).await {
        Ok(read) => read.map_err(Into::into),
        Err(_) => Err(ApiError::BodyTimeout),
    }
}

pub(crate) struct ApiJson<T>(pub(crate) T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for ApiJson<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = in_time(<Json<T> as FromRequest<S>>::from_request(req, state)).await?;
        Ok(Self(value))
    }
}

/// `Option<ApiJson<T>>` is `None` without a `Content-Type`, like `Option<Json<T>>`.
impl<T: DeserializeOwned, S: Send + Sync> OptionalFromRequest<S> for ApiJson<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Option<Self>, Self::Rejection> {
        let json = in_time(<Json<T> as OptionalFromRequest<S>>::from_request(
            req, state,
        ))
        .await?;
        Ok(json.map(|Json(value)| Self(value)))
    }
}

pub(crate) struct ApiQuery<T>(pub(crate) T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequestParts<S> for ApiQuery<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Query(value) = Query::<T>::from_request_parts(parts, state).await?;
        Ok(Self(value))
    }
}

pub(crate) struct ApiPath<T>(pub(crate) T);

impl<T: DeserializeOwned + Send, S: Send + Sync> FromRequestParts<S> for ApiPath<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Path(value) = Path::<T>::from_request_parts(parts, state).await?;
        Ok(Self(value))
    }
}
