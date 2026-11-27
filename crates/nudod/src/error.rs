//! `ApiError`: every failure as a status and a JSON `{"error", "code"}` body with a stable
//! code, including the 404/405 fallbacks.

use std::collections::BTreeMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use nudo_core::Error;
use nudo_core::api::ErrorBody;

use crate::BackupError;

/// What a client gets for an internal error instead of its text, which only the log gets.
const INTERNAL_MESSAGE: &str = "internal server error; see the server log";

#[derive(Debug)]
pub enum ApiError {
    Core(Error),
    Unauthorized,
    /// The token is a known one whose session was revoked.
    SessionRevoked,
    Forbidden(&'static str),
    /// The route needs a server that requires sessions, and this one is in open mode.
    AuthDisabled,
    /// A pairing code that is wrong, expired or already used.
    InvalidCode,
    /// A request to a server without a token that a web page could have made.
    CrossSite(String),
    Backup(BackupError),
    /// The client failed too often to give a valid token or code; it may try again after
    /// this long.
    TooManyAttempts(std::time::Duration),
    /// The request body is over the limit.
    PayloadTooLarge,
    /// A request axum could not extract (bad path, query or body).
    BadRequest(String),
    /// No route matches the path.
    NoRoute,
    /// The path exists, but not for this method.
    MethodNotAllowed,
    /// A handler panicked; the payload is only in the log.
    Panicked,
}

impl From<Error> for ApiError {
    fn from(err: Error) -> Self {
        Self::Core(err)
    }
}

impl From<BackupError> for ApiError {
    fn from(err: BackupError) -> Self {
        Self::Backup(err)
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            Self::PayloadTooLarge
        } else {
            Self::BadRequest(rejection.body_text())
        }
    }
}

impl From<QueryRejection> for ApiError {
    fn from(rejection: QueryRejection) -> Self {
        Self::BadRequest(rejection.body_text())
    }
}

impl From<PathRejection> for ApiError {
    fn from(rejection: PathRejection) -> Self {
        Self::BadRequest(rejection.body_text())
    }
}

/// The status, code and text of an error of the store.
fn core_parts(err: &Error) -> (StatusCode, &'static str, String) {
    let status = match err {
        Error::NotFound { .. } | Error::NoProject(_) => StatusCode::NOT_FOUND,
        Error::Ambiguous { .. }
        | Error::NestedProject { .. }
        | Error::PathTaken { .. }
        | Error::ProjectExists { .. }
        | Error::LinkTaken { .. }
        | Error::DependencyCycle { .. } => StatusCode::CONFLICT,
        Error::Invalid(_) | Error::Rejected(_) | Error::ControlCharacter { .. } => {
            StatusCode::BAD_REQUEST
        }
        Error::Db(_)
        | Error::Migration(_)
        | Error::Config(_)
        | Error::Corrupt(_)
        | Error::SearchIndex(_)
        | Error::SchemaVersion { .. }
        | Error::Io { .. } => {
            tracing::error!("{err}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };
    // An internal error's text (SQLite's, a path) stays in the log.
    let message = if status == StatusCode::INTERNAL_SERVER_ERROR {
        INTERNAL_MESSAGE.to_string()
    } else {
        err.to_string()
    };
    (status, err.code(), message)
}

/// The `reason` and `args` of an `invalid` error that has a named reason, for the client to
/// word it.
fn reason_parts(err: &ApiError) -> (Option<String>, BTreeMap<String, String>) {
    let ApiError::Core(err) = err else {
        return (None, BTreeMap::new());
    };
    let Some(rejection) = err.reason() else {
        return (None, BTreeMap::new());
    };
    let args = rejection
        .args()
        .into_iter()
        .map(|(name, value)| (name.to_string(), value))
        .collect();
    (Some(rejection.reason().to_string()), args)
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        // What a `not_found` or `ambiguous` error was about, for the client to word it.
        let subject = match &self {
            Self::Core(err) => err
                .subject()
                .map(|(entity, reference)| (entity.as_str().to_string(), reference.to_string())),
            _ => None,
        };
        let (reason, args) = reason_parts(&self);
        let (status, code, message) = match self {
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "missing or invalid token".into(),
            ),
            Self::SessionRevoked => (
                StatusCode::UNAUTHORIZED,
                "session_revoked",
                "this session was revoked".into(),
            ),
            Self::Forbidden(message) => (StatusCode::FORBIDDEN, "forbidden", message.into()),
            Self::AuthDisabled => (
                StatusCode::FORBIDDEN,
                "auth_disabled",
                "this server requires no session, so it has no devices; set NUDO_TOKEN to pair or list them".into(),
            ),
            Self::InvalidCode => (
                StatusCode::BAD_REQUEST,
                "invalid_code",
                "this pairing code is not valid".into(),
            ),
            Self::TooManyAttempts(wait) => {
                let body = ErrorBody {
                    error: "too many failed attempts; try again later".into(),
                    code: "too_many_attempts".into(),
                    entity: None,
                    reference: None,
                    reason: None,
                    args: BTreeMap::new(),
                };
                let mut response = (StatusCode::TOO_MANY_REQUESTS, Json(body)).into_response();
                // Rounded up, so that a client that waits that long is not refused again.
                let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
                response
                    .headers_mut()
                    .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
                return response;
            }
            Self::PayloadTooLarge => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "payload_too_large",
                "the request body is too large".into(),
            ),
            Self::CrossSite(message) => (StatusCode::FORBIDDEN, "cross_site", message),
            Self::Backup(err @ BackupError::Disabled) => {
                (StatusCode::BAD_REQUEST, "invalid", err.client_message().into())
            }
            Self::Backup(err) => {
                // `backup_now` already logs snapshot failures.
                if matches!(err, BackupError::Join(_)) {
                    tracing::error!("backup: {err}");
                }
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "backup_failed",
                    err.client_message().into(),
                )
            }
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, "invalid", message),
            Self::NoRoute => (StatusCode::NOT_FOUND, "not_found", "no such route".into()),
            Self::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                "method_not_allowed",
                "method not allowed".into(),
            ),
            Self::Panicked => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                INTERNAL_MESSAGE.into(),
            ),
            Self::Core(err) => core_parts(&err),
        };
        let (entity, reference) = subject.unzip();
        let body = ErrorBody {
            error: message,
            code: code.to_string(),
            entity,
            reference,
            reason,
            args,
        };
        (status, Json(body)).into_response()
    }
}

pub(crate) async fn no_route() -> ApiError {
    ApiError::NoRoute
}

pub(crate) async fn wrong_method() -> ApiError {
    ApiError::MethodNotAllowed
}

pub(crate) type ApiResult<T> = Result<T, ApiError>;
