//! `ApiError`: every failure as a status and a JSON `{"error", "code"}` body with a stable
//! code, including the 404/405 fallbacks.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::StatusCode;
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
    /// A request axum could not extract (bad path, query or body).
    BadRequest(String),
    /// No route matches the path.
    NoRoute,
    /// The path exists, but not for this method.
    MethodNotAllowed,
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
        Self::BadRequest(rejection.body_text())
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

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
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
                "this server requires no session; set NUDO_TOKEN to pair devices".into(),
            ),
            Self::InvalidCode => (
                StatusCode::BAD_REQUEST,
                "invalid_code",
                "this pairing code is not valid".into(),
            ),
            Self::CrossSite(message) => (StatusCode::FORBIDDEN, "cross_site", message),
            Self::Backup(err @ BackupError::Disabled) => {
                (StatusCode::BAD_REQUEST, "invalid", err.to_string())
            }
            Self::Backup(err) => {
                // `backup_now` already logs snapshot failures.
                if matches!(err, BackupError::Join(_)) {
                    tracing::error!("backup: {err}");
                }
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "backup_failed",
                    err.to_string(),
                )
            }
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, "invalid", message),
            Self::NoRoute => (StatusCode::NOT_FOUND, "not_found", "no such route".into()),
            Self::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                "method_not_allowed",
                "method not allowed".into(),
            ),
            Self::Core(err) => {
                let status = match &err {
                    Error::NotFound(_) | Error::NoProject(_) => StatusCode::NOT_FOUND,
                    Error::Ambiguous(_)
                    | Error::NestedProject { .. }
                    | Error::PathTaken { .. }
                    | Error::ProjectExists { .. }
                    | Error::LinkTaken { .. } => StatusCode::CONFLICT,
                    Error::Invalid(_) | Error::ControlCharacter { .. } => StatusCode::BAD_REQUEST,
                    Error::Db(_)
                    | Error::Migration(_)
                    | Error::Config(_)
                    | Error::Corrupt(_)
                    | Error::SearchIndex(_)
                    | Error::Io(_) => {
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
        };
        let body = ErrorBody {
            error: message,
            code: code.to_string(),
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
