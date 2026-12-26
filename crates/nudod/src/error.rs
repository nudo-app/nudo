//! `ApiError`: every failure as a status and a JSON `{"error", "code"}` body with a stable
//! code, including the 404/405 fallbacks.

use std::collections::BTreeMap;
use std::time::Duration;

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
    TooManyAttempts(Duration),
    /// The request body is over the limit.
    PayloadTooLarge,
    /// The request body did not arrive in time.
    BodyTimeout,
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

/// Everything a response carries, before it is turned into one.
struct Parts {
    status: StatusCode,
    code: &'static str,
    message: String,
    /// What a `not_found` or `ambiguous` error was about, as entity and reference, for the
    /// client to word it.
    subject: Option<(String, String)>,
    /// The named reason of an `invalid` error, with its `args`, for the client to word it.
    reason: Option<String>,
    args: BTreeMap<String, String>,
    /// How long the client should wait before trying again, sent as `Retry-After`.
    retry_after: Option<Duration>,
}

impl Parts {
    fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            subject: None,
            reason: None,
            args: BTreeMap::new(),
            retry_after: None,
        }
    }
}

/// The parts of an error of the store.
fn core_parts(err: &Error) -> Parts {
    let status = match err {
        Error::NotFound { .. } | Error::NoProject(_) => StatusCode::NOT_FOUND,
        Error::Ambiguous { .. }
        | Error::NestedProject { .. }
        | Error::PathTaken { .. }
        | Error::ProjectExists { .. }
        | Error::KeyTaken { .. }
        | Error::LabelExists { .. }
        | Error::UserNameTaken { .. }
        | Error::DependencyCycle { .. }
        | Error::OpenQuestions { .. }
        | Error::StageInUse { .. }
        | Error::NotesChanged { .. } => StatusCode::CONFLICT,
        Error::Forbidden(_) => StatusCode::FORBIDDEN,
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
    let (reason, args) = match err.reason() {
        Some(rejection) => (
            Some(rejection.reason().to_string()),
            rejection
                .args()
                .into_iter()
                .map(|(name, value)| (name.to_string(), value))
                .collect(),
        ),
        None => (None, BTreeMap::new()),
    };
    Parts {
        subject: err
            .subject()
            .map(|(entity, reference)| (entity.as_str().to_string(), reference.to_string())),
        reason,
        args,
        ..Parts::new(status, err.code(), message)
    }
}

/// Whole seconds for `Retry-After`, rounded up so that a client that waits that long is not
/// refused again.
fn retry_after_secs(wait: Duration) -> u64 {
    wait.as_secs() + u64::from(wait.subsec_nanos() > 0)
}

impl ApiError {
    fn parts(self) -> Parts {
        match self {
            Self::Unauthorized => Parts::new(
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "missing or invalid token",
            ),
            Self::SessionRevoked => Parts::new(
                StatusCode::UNAUTHORIZED,
                "session_revoked",
                "this session was revoked",
            ),
            Self::Forbidden(message) => Parts::new(StatusCode::FORBIDDEN, "forbidden", message),
            Self::AuthDisabled => Parts::new(
                StatusCode::FORBIDDEN,
                "auth_disabled",
                "this server requires no session, so it has no devices; set NUDO_TOKEN to pair or list them",
            ),
            Self::InvalidCode => Parts::new(
                StatusCode::BAD_REQUEST,
                "invalid_code",
                "this pairing code is not valid",
            ),
            Self::TooManyAttempts(wait) => Parts {
                retry_after: Some(wait),
                ..Parts::new(
                    StatusCode::TOO_MANY_REQUESTS,
                    "too_many_attempts",
                    "too many failed attempts; try again later",
                )
            },
            Self::PayloadTooLarge => Parts::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "payload_too_large",
                "the request body is too large",
            ),
            Self::BodyTimeout => Parts::new(
                StatusCode::REQUEST_TIMEOUT,
                "request_timeout",
                "the request body took too long to arrive",
            ),
            Self::CrossSite(message) => Parts::new(StatusCode::FORBIDDEN, "cross_site", message),
            Self::Backup(err @ BackupError::Disabled) => {
                Parts::new(StatusCode::BAD_REQUEST, "invalid", err.client_message())
            }
            Self::Backup(err) => {
                // `backup_now` already logs snapshot failures.
                if matches!(err, BackupError::Join(_)) {
                    tracing::error!("backup: {err}");
                }
                Parts::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "backup_failed",
                    err.client_message(),
                )
            }
            Self::BadRequest(message) => Parts::new(StatusCode::BAD_REQUEST, "invalid", message),
            Self::NoRoute => Parts::new(StatusCode::NOT_FOUND, "not_found", "no such route"),
            Self::MethodNotAllowed => Parts::new(
                StatusCode::METHOD_NOT_ALLOWED,
                "method_not_allowed",
                "method not allowed",
            ),
            Self::Panicked => Parts::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                INTERNAL_MESSAGE,
            ),
            Self::Core(err) => core_parts(&err),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let parts = self.parts();
        let (entity, reference) = parts.subject.unzip();
        let body = ErrorBody {
            error: parts.message,
            code: parts.code.to_string(),
            entity,
            reference,
            reason: parts.reason,
            args: parts.args,
        };
        let mut response = (parts.status, Json(body)).into_response();
        if let Some(wait) = parts.retry_after {
            response.headers_mut().insert(
                header::RETRY_AFTER,
                HeaderValue::from(retry_after_secs(wait)),
            );
        }
        response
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
            Error::KeyTaken { .. } => (StatusCode::CONFLICT, "key_taken"),
            Error::Forbidden(_) => (StatusCode::FORBIDDEN, "forbidden"),
            Error::LabelExists { .. } => (StatusCode::CONFLICT, "label_exists"),
            Error::UserNameTaken { .. } => (StatusCode::CONFLICT, "name_taken"),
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
            Error::KeyTaken { key: "k".into() },
            Error::Forbidden("only the owner can".into()),
            Error::LabelExists { name: "n".into() },
            Error::UserNameTaken { name: "n".into() },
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
            let parts = core_parts(&err);
            assert_eq!((parts.status, parts.code), expected(&err), "{err:?}");
        }
    }

    #[test]
    fn an_internal_error_keeps_its_text_out_of_the_response() {
        let parts = core_parts(&Error::Corrupt("/secret/path".into()));
        assert_eq!(
            (parts.status, parts.code),
            (StatusCode::INTERNAL_SERVER_ERROR, "internal")
        );
        assert_eq!(parts.message, INTERNAL_MESSAGE);
        assert_eq!(
            core_parts(&Error::Invalid("visible".into())).message,
            "visible"
        );
    }

    #[test]
    fn a_lookup_or_a_rejection_carries_its_subject_or_reason() {
        let lookup = core_parts(&Error::not_found(Entity::Task, "abc"));
        assert_eq!(
            lookup.subject,
            Some(("task".to_string(), "abc".to_string()))
        );
        assert_eq!(lookup.reason, None);

        let rejected = core_parts(&Error::Rejected(Rejection::IdTooShort { id: "ab".into() }));
        assert_eq!(rejected.subject, None);
        assert_eq!(rejected.reason.as_deref(), Some("id_too_short"));
        assert_eq!(rejected.args.get("id").map(String::as_str), Some("ab"));
        assert!(rejected.args.contains_key("min"));

        let internal = core_parts(&Error::Corrupt("x".into()));
        assert_eq!((internal.subject, internal.reason), (None, None));
        assert!(internal.args.is_empty());
    }

    #[test]
    fn a_wait_is_rounded_up_to_whole_seconds() {
        assert_eq!(retry_after_secs(Duration::from_millis(1200)), 2);
        assert_eq!(retry_after_secs(Duration::from_secs(3)), 3);
        let parts = ApiError::TooManyAttempts(Duration::from_secs(3)).parts();
        assert_eq!(parts.retry_after, Some(Duration::from_secs(3)));
    }
}
