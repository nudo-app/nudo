//! `ApiError`: every failure as a status and a JSON `{"error", "code"}` body with a stable
//! code, including the 404/405 fallbacks.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use nudo_core::Error;
use nudo_core::api::ErrorBody;

use crate::BackupError;

pub enum ApiError {
    Core(Error),
    Unauthorized,
    Forbidden(&'static str),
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
        ApiError::Core(err)
    }
}

impl From<BackupError> for ApiError {
    fn from(err: BackupError) -> Self {
        ApiError::Backup(err)
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        ApiError::BadRequest(rejection.body_text())
    }
}

impl From<QueryRejection> for ApiError {
    fn from(rejection: QueryRejection) -> Self {
        ApiError::BadRequest(rejection.body_text())
    }
}

impl From<PathRejection> for ApiError {
    fn from(rejection: PathRejection) -> Self {
        ApiError::BadRequest(rejection.body_text())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "missing or invalid token".into(),
            ),
            ApiError::Forbidden(message) => (StatusCode::FORBIDDEN, "forbidden", message.into()),
            ApiError::CrossSite(message) => (StatusCode::FORBIDDEN, "cross_site", message),
            ApiError::Backup(err @ BackupError::Disabled) => {
                (StatusCode::BAD_REQUEST, "invalid", err.to_string())
            }
            ApiError::Backup(err) => {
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
            ApiError::BadRequest(message) => (StatusCode::BAD_REQUEST, "invalid", message),
            ApiError::NoRoute => (StatusCode::NOT_FOUND, "not_found", "no such route".into()),
            ApiError::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                "method_not_allowed",
                "method not allowed".into(),
            ),
            ApiError::Core(err) => {
                let status = match &err {
                    Error::NotFound(_) | Error::NoProject(_) => StatusCode::NOT_FOUND,
                    Error::Ambiguous(_)
                    | Error::NestedProject { .. }
                    | Error::PathTaken { .. }
                    | Error::ProjectExists { .. } => StatusCode::CONFLICT,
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
                (status, err.code(), err.to_string())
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
