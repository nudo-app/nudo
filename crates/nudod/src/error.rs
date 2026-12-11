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
        | Error::DependencyCycle { .. }
        | Error::OpenQuestions { .. }
        | Error::StageInUse { .. }
        | Error::NotesChanged { .. } => StatusCode::CONFLICT,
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

#[cfg(test)]
mod tests {
    use nudo_core::model::TaskId;
    use nudo_core::{Entity, Rejection, Store, TextField};

    use super::*;

    /// A store error whose variant is `Migration`: a database whose history disagrees with
    /// the migrations of this build.
    fn migration_error() -> Error {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("nudo.db");
        let conn = rusqlite::Connection::open(&path).expect("open");
        conn.execute_batch(
            "CREATE TABLE refinery_schema_history (version INT4 PRIMARY KEY, name VARCHAR(255), \
             applied_on VARCHAR(255), checksum VARCHAR(255)); \
             INSERT INTO refinery_schema_history VALUES (1, 'other', '2026-01-01T00:00:00Z', '1');",
        )
        .expect("history");
        drop(conn);
        match Store::open(&path) {
            Err(err @ Error::Migration(_)) => err,
            other => panic!("expected a migration error, got {:?}", other.err()),
        }
    }

    /// The status and code each variant of `Error` must get. The `match` has no wildcard, so
    /// a new variant breaks the build here until it is added.
    fn expected(err: &Error) -> (StatusCode, &'static str) {
        match err {
            Error::NotFound { .. } => (StatusCode::NOT_FOUND, "not_found"),
            Error::NoProject(_) => (StatusCode::NOT_FOUND, "no_project"),
            Error::Ambiguous { .. } => (StatusCode::CONFLICT, "ambiguous"),
            Error::NestedProject { .. } => (StatusCode::CONFLICT, "nested_project"),
            Error::PathTaken { .. } => (StatusCode::CONFLICT, "path_taken"),
            Error::ProjectExists { .. } => (StatusCode::CONFLICT, "project_exists"),
            Error::DependencyCycle { .. } => (StatusCode::CONFLICT, "dependency_cycle"),
            Error::OpenQuestions { .. } => (StatusCode::CONFLICT, "open_questions"),
            Error::StageInUse { .. } => (StatusCode::CONFLICT, "stage_in_use"),
            Error::NotesChanged { .. } => (StatusCode::CONFLICT, "notes_changed"),
            Error::Invalid(_) | Error::Rejected(_) => (StatusCode::BAD_REQUEST, "invalid"),
            Error::ControlCharacter { .. } => (StatusCode::BAD_REQUEST, "control_character"),
            Error::Db(_)
            | Error::Migration(_)
            | Error::Config(_)
            | Error::Corrupt(_)
            | Error::SearchIndex(_)
            | Error::SchemaVersion { .. }
            | Error::Io { .. } => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        }
    }

    /// One error of every variant of `Error`.
    fn every_variant() -> Vec<Error> {
        vec![
            Error::Db(rusqlite::Error::QueryReturnedNoRows),
            migration_error(),
            Error::SchemaVersion {
                database: Some(1),
                expected: 2,
            },
            Error::not_found(Entity::Task, "abc"),
            Error::ambiguous(Entity::Project, "ab"),
            Error::Invalid("bad".into()),
            Error::Rejected(Rejection::TitleEmpty),
            Error::ControlCharacter {
                field: TextField::Title,
                found: '\u{7}',
            },
            Error::NoProject("/tmp".into()),
            Error::NestedProject {
                path: "/a/b".into(),
                ancestor: "/a".into(),
                name: "a".into(),
            },
            Error::PathTaken {
                path: "/a".into(),
                name: "a".into(),
            },
            Error::ProjectExists {
                key: "k".into(),
                name: "n".into(),
            },
            Error::DependencyCycle {
                task: TaskId::now_v7(),
                depends_on: TaskId::now_v7(),
            },
            Error::OpenQuestions {
                task: TaskId::now_v7(),
                questions: vec![nudo_core::model::CommentId::now_v7()],
            },
            Error::StageInUse {
                stage: nudo_core::model::StageId::READY,
                tasks: 1,
            },
            Error::NotesChanged {
                task: TaskId::now_v7(),
            },
            Error::Config("bad".into()),
            Error::Corrupt("bad".into()),
            Error::SearchIndex("bad".into()),
            Error::io("/x")(std::io::Error::other("disk")),
        ]
    }

    #[test]
    fn every_store_error_gets_its_status_and_code() {
        for err in every_variant() {
            let (status, code, _) = core_parts(&err);
            assert_eq!((status, code), expected(&err), "{err:?}");
        }
    }

    #[test]
    fn an_internal_error_keeps_its_text_out_of_the_response() {
        let (status, code, message) = core_parts(&Error::Corrupt("/secret/path".into()));
        assert_eq!(
            (status, code),
            (StatusCode::INTERNAL_SERVER_ERROR, "internal")
        );
        assert_eq!(message, INTERNAL_MESSAGE);
        let (_, _, message) = core_parts(&Error::Invalid("visible".into()));
        assert_eq!(message, "visible");
    }
}
