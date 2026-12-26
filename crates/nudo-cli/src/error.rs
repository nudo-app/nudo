//! The CLI's error type, the only one its commands, the client and the TUI return. Each
//! variant carries the stable `code` reported by `--json`; `main` turns it into a
//! [`Report`](crate::report::Report).

use std::collections::BTreeMap;

use nudo_core::model::Task;
use nudo_core::{Rejection, TextField};

/// What a `not_found` or `ambiguous` answer was about, as nudod reports it apart from the
/// text: the kind of thing (`task`, `comment`, ...) and what the lookup named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub entity: String,
    pub reference: String,
}

/// Why nudod refused an `invalid` request, as it reports it apart from the text: a stable
/// name (`title_empty`, ...) and the values its wording needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    pub name: String,
    pub args: BTreeMap<String, String>,
}

impl From<&Rejection> for Reason {
    fn from(rejection: &Rejection) -> Self {
        Self {
            name: rejection.reason().to_string(),
            args: rejection
                .args()
                .into_iter()
                .map(|(name, value)| (name.to_string(), value))
                .collect(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// nudod answered with an error. `subject` is there for `not_found` and `ambiguous`
    /// answers from a server that reports it, and `reason` for `invalid` ones.
    #[error("{message}")]
    Api {
        code: String,
        message: String,
        subject: Option<Subject>,
        reason: Option<Box<Reason>>,
    },
    /// Nothing answers at the server address: the connection itself failed.
    #[error("{0}")]
    Unreachable(String),
    /// nudod was reached but its answer was missing, late or unexpected, or it did not answer after being started.
    #[error("{0}")]
    Transport(String),
    /// The config file: its location, reading, parsing, unknown keys, bad values, writing.
    #[error("{0}")]
    Config(String),
    /// Stopping the local server failed.
    #[error("{0}")]
    Stop(String),
    /// The terminal UI could not start or draw.
    #[error("{0}")]
    Terminal(String),
    /// Other local I/O: the current directory, the notes temp file, the editor, the log folder and the launch of nudod.
    #[error("{0}")]
    Io(String),
    #[error("{0}")]
    Usage(String),
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Core(#[from] nudo_core::Error),
    /// A child process of `nudo upgrade` failed: `nudo` exits with the code the child did.
    #[error("{message}")]
    Child { exit: u8, message: String },
    /// A check made by the CLI itself, reported with a stable `code` and its own text,
    /// already in the user's language.
    #[error("{message}")]
    Refused { code: &'static str, message: String },
    /// `error`, with advice on how to get past it.
    #[error("{error}")]
    Hinted { error: Box<Self>, hint: String },
    /// `error`, met by a command on several tasks after it had changed `applied`.
    #[error("{error}")]
    Partial {
        error: Box<Self>,
        applied: Vec<Task>,
    },
    /// `error`, met by `nudo comment rm` after it had deleted the comments `deleted`,
    /// named as the user named them.
    #[error("{error}")]
    PartialComments {
        error: Box<Self>,
        deleted: Vec<String>,
    },
    /// `error`, met by `nudo remote rm` after it had unlinked the links `detached`,
    /// named as the user named them.
    #[error("{error}")]
    PartialLinks {
        error: Box<Self>,
        detached: Vec<String>,
    },
}

/// The exit code of a usage error (the same as clap's).
pub const EXIT_USAGE: u8 = 2;
/// The exit code of a failure after some changes were already applied.
pub const EXIT_PARTIAL: u8 = 3;

impl Error {
    /// The process exit code: 3 if something was applied before the failure, 2 for a
    /// usage error and 1 for any other failure (ADR 0062).
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Partial { .. } | Self::PartialComments { .. } | Self::PartialLinks { .. } => {
                EXIT_PARTIAL
            }
            Self::Hinted { error, .. } => error.exit_code(),
            Self::Usage(_) => EXIT_USAGE,
            Self::Child { exit, .. } => *exit,
            _ => 1,
        }
    }

    pub fn code(&self) -> &str {
        match self {
            Self::Api { code, .. } => code,
            Self::Unreachable(_) | Self::Transport(_) => "transport",
            Self::Config(_) => "config",
            Self::Stop(_) => "stop",
            Self::Terminal(_) => "tui",
            Self::Io(_) => "io",
            Self::Usage(_) => "usage",
            Self::Invalid(_) => "invalid",
            Self::Core(err) => err.code(),
            Self::Refused { code, .. } => code,
            Self::Child { .. } => "upgrade_failed",
            Self::Hinted { error, .. }
            | Self::Partial { error, .. }
            | Self::PartialComments { error, .. }
            | Self::PartialLinks { error, .. } => error.code(),
        }
    }

    /// The text to show a person: a catalog message for the frequent errors with a
    /// fixed wording (found by `code`), the server's own text for any other.
    ///
    /// `Display` stays the server's English text, which `--json` reports.
    pub fn localized(&self) -> String {
        let (code, text, subject, reason) = match self {
            Self::Api {
                code,
                message,
                subject,
                reason,
            } => (
                code.as_str(),
                message.clone(),
                subject.clone(),
                reason.clone(),
            ),
            Self::Core(err) => (
                err.code(),
                err.to_string(),
                err.subject().map(|(entity, reference)| Subject {
                    entity: entity.as_str().into(),
                    reference: reference.into(),
                }),
                err.reason().map(|r| Box::new(Reason::from(r))),
            ),
            Self::Hinted { error, .. }
            | Self::Partial { error, .. }
            | Self::PartialComments { error, .. }
            | Self::PartialLinks { error, .. } => {
                return error.localized();
            }
            _ => return self.to_string(),
        };
        localize(code, &text, subject.as_ref(), reason.as_deref()).unwrap_or(text)
    }

    /// What a `not_found` or `ambiguous` error was about, if the server or the store said.
    pub fn subject(&self) -> Option<Subject> {
        match self {
            Self::Api { subject, .. } => subject.clone(),
            Self::Core(err) => err.subject().map(|(entity, reference)| Subject {
                entity: entity.as_str().into(),
                reference: reference.into(),
            }),
            Self::Hinted { error, .. }
            | Self::Partial { error, .. }
            | Self::PartialComments { error, .. }
            | Self::PartialLinks { error, .. } => error.subject(),
            _ => None,
        }
    }

    /// The advice on how to get past the error, if it has any.
    pub fn hint(&self) -> Option<&str> {
        match self {
            Self::Hinted { hint, .. } => Some(hint),
            Self::Partial { error, .. }
            | Self::PartialComments { error, .. }
            | Self::PartialLinks { error, .. } => error.hint(),
            _ => None,
        }
    }

    /// The error with `hint`, which replaces the one it had.
    pub fn with_hint(self, hint: impl Into<String>) -> Self {
        let error = match self {
            Self::Hinted { error, .. } => error,
            other => Box::new(other),
        };
        Self::Hinted {
            error,
            hint: hint.into(),
        }
    }

    /// Adds `hint` if the error has this `code` and no hint yet.
    pub fn hint_if(self, code: &str, hint: &str) -> Self {
        if self.code() == code && self.hint().is_none() {
            self.with_hint(hint)
        } else {
            self
        }
    }

    /// The error with the advice that goes with a stage the project does not have or a stage
    /// that still has tasks, if it is one of those and has no hint yet.
    pub fn with_stage_hints(self) -> Self {
        let reason = match &self {
            Self::Api { reason, .. } => reason.as_ref().map(|r| r.name.clone()),
            Self::Core(err) => err.reason().map(|r| r.reason().to_string()),
            _ => None,
        };
        let hint = match (self.code(), reason.as_deref()) {
            ("invalid", Some("stage_not_in_project")) => fl!("cli-hint-stage-not-in-project"),
            ("stage_in_use", _) => fl!("cli-hint-stage-in-use"),
            _ => return self,
        };
        if self.hint().is_some() {
            return self;
        }
        self.with_hint(hint)
    }

    /// Records the tasks changed before the error; nothing when there are none.
    pub fn with_applied(self, tasks: &[Task]) -> Self {
        if tasks.is_empty() {
            return self;
        }
        Self::Partial {
            error: Box::new(self),
            applied: tasks.to_vec(),
        }
    }

    /// Records the links unlinked before the error; nothing when there are none.
    pub fn with_detached_links(self, detached: Vec<String>) -> Self {
        if detached.is_empty() {
            return self;
        }
        Self::PartialLinks {
            error: Box::new(self),
            detached,
        }
    }

    /// Records the comments deleted before the error; nothing when there are none.
    pub fn with_deleted_comments(self, deleted: Vec<String>) -> Self {
        if deleted.is_empty() {
            return self;
        }
        Self::PartialComments {
            error: Box::new(self),
            deleted,
        }
    }
}

/// The catalog message for a known `code`, or `None` when the code has no message or
/// `text` does not have the shape the server gives it (the argument cannot be found).
///
/// A `subject` that names a known entity picks the message for it; without one (an older
/// server, or an entity this build does not know) the argument is cut from the text.
fn localize(
    code: &str,
    text: &str,
    subject: Option<&Subject>,
    reason: Option<&Reason>,
) -> Option<String> {
    match code {
        "not_found" => {
            if let Some(message) = subject.and_then(not_found) {
                return Some(message);
            }
            let what = text.strip_prefix("not found: ")?;
            Some(fl!("error-not-found", what = what))
        }
        "ambiguous" => {
            if let Some(message) = subject.and_then(ambiguous) {
                return Some(message);
            }
            let prefix = quoted(text)?;
            Some(fl!("error-ambiguous", prefix = prefix))
        }
        "no_project" => {
            let path = quoted(text)?;
            Some(fl!("error-no-project", path = path))
        }
        "invalid" => {
            if let Some(message) = reason.and_then(reasoned) {
                return Some(message);
            }
            // An older server only sent the text.
            if text.starts_with("ID '") && text.contains(nudo_core::Error::ID_TOO_SHORT_MARK) {
                let id = quoted(text)?;
                return Some(fl!(
                    "error-id-too-short",
                    id = id,
                    min = nudo_core::model::MIN_ID_FRAGMENT_LEN
                ));
            }
            if text.starts_with(nudo_core::Error::INVALID_ID_PREFIX) {
                return Some(fl!("error-invalid-id", id = quoted(text)?));
            }
            None
        }
        "stage_in_use" => {
            let stage = quoted(text)?;
            let tasks = text.split_once("' has ")?.1.split_once(' ')?.0;
            Some(fl!("error-stage-in-use", stage = stage, tasks = tasks))
        }
        "notes_changed" => {
            let task = text.strip_prefix("the notes of task ")?.split_once(' ')?.0;
            Some(fl!("error-notes-changed", task = task))
        }
        "unauthorized" => Some(fl!("error-unauthorized")),
        "session_revoked" => Some(fl!("error-session-revoked")),
        "invalid_code" => Some(fl!("error-invalid-code")),
        "auth_disabled" => Some(fl!("error-auth-disabled")),
        "too_many_attempts" => Some(fl!("error-too-many-attempts")),
        "payload_too_large" => Some(fl!("error-payload-too-large")),
        "request_timeout" => Some(fl!("error-request-timeout")),
        "control_character" => {
            let (field, rest) = TextField::ALL
                .into_iter()
                .find_map(|field| Some((field, text.strip_prefix(field.rule())?)))?;
            let found = rest.strip_prefix(" (found ")?.strip_suffix(')')?;
            Some(match field {
                TextField::Title => fl!("error-control-character-title", char = found),
                TextField::Notes => fl!("error-control-character-notes", char = found),
                TextField::ProjectName => {
                    fl!("error-control-character-project-name", char = found)
                }
                TextField::Label => fl!("error-control-character-label", char = found),
                TextField::Comment => fl!("error-control-character-comment", char = found),
                TextField::Author => fl!("error-control-character-author", char = found),
                TextField::DeviceName => {
                    fl!("error-control-character-device-name", char = found)
                }
                TextField::StageName => fl!("error-control-character-stage-name", char = found),
                TextField::UserName => fl!("error-control-character-user-name", char = found),
            })
        }
        _ => None,
    }
}

/// The message for a known `reason` an `invalid` error was refused for, or `None` for a
/// reason this build does not know or one without the values its wording needs.
fn reasoned(reason: &Reason) -> Option<String> {
    let arg = |name: &str| reason.args.get(name).map(String::as_str);
    Some(match reason.name.as_str() {
        "id_too_short" => fl!("error-id-too-short", id = arg("id")?, min = arg("min")?),
        "invalid_id" => fl!("error-invalid-id", id = arg("id")?),
        "title_empty" => fl!("error-title-empty"),
        "title_too_long" => fl!(
            "error-title-too-long",
            max = arg("max")?,
            chars = arg("chars")?
        ),
        "parent_in_other_project" => fl!("error-parent-other-project"),
        "subtask_too_deep" => fl!("error-subtask-too-deep"),
        "own_parent" => fl!("error-own-parent"),
        "under_own_subtask" => fl!("error-under-own-subtask"),
        "parent_has_subtasks" => fl!("error-parent-has-subtasks"),
        "comment_empty" => fl!("error-comment-empty"),
        "label_added_and_removed" => fl!("error-label-added-and-removed"),
        "unrecognized_date" => fl!("error-unrecognized-date", input = arg("input")?),
        "unrecognized_time" => fl!("error-unrecognized-time", input = arg("input")?),
        "stage_not_in_project" => fl!(
            "error-stage-not-in-project",
            stage = arg("stage")?,
            valid = arg("valid")?
        ),
        "mandatory_stage" => fl!("error-mandatory-stage", stage = arg("stage")?),
        "invalid_stage_id" => fl!("error-invalid-stage-id", id = arg("id")?),
        "too_many_stages" => fl!("error-too-many-stages", max = arg("max")?),
        _ => return None,
    })
}

/// The message for something of a known entity that was not found.
fn not_found(subject: &Subject) -> Option<String> {
    let reference = subject.reference.as_str();
    Some(match subject.entity.as_str() {
        "task" => fl!("error-not-found-task", reference = reference),
        "project" => fl!("error-not-found-project", reference = reference),
        "comment" => fl!("error-not-found-comment", reference = reference),
        "link" => fl!("error-not-found-link", reference = reference),
        "device" => fl!("error-not-found-device", reference = reference),
        "label" => fl!("error-not-found-label", reference = reference),
        "project_path" => fl!("error-not-found-project-path", reference = reference),
        "dependency" => fl!("error-not-found-dependency", reference = reference),
        _ => return None,
    })
}

/// The message for an ID prefix that matches several things of a known entity.
fn ambiguous(subject: &Subject) -> Option<String> {
    let prefix = subject.reference.as_str();
    Some(match subject.entity.as_str() {
        "task" => fl!("error-ambiguous", prefix = prefix),
        "comment" => fl!("error-ambiguous-comment", prefix = prefix),
        "link" => fl!("error-ambiguous-link", prefix = prefix),
        "device" => fl!("error-ambiguous-device", prefix = prefix),
        _ => return None,
    })
}

/// The text between the first and the last `'`.
fn quoted(text: &str) -> Option<&str> {
    let start = text.find('\'')? + 1;
    let end = text.rfind('\'')?;
    (start <= end).then(|| &text[start..end])
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::Error as Core;
    use nudo_core::model::Task;
    use nudo_core::model::{ProjectId, TaskId};
    use nudo_core::{Entity, TextField};

    use super::{Error, Reason, Subject};

    #[test]
    fn each_variant_keeps_its_code() {
        let text = || "message".to_string();
        let api = Error::Api {
            code: "not_found".into(),
            message: text(),
            subject: None,
            reason: None,
        };
        assert_eq!(api.code(), "not_found");
        assert_eq!(Error::Unreachable(text()).code(), "transport");
        assert_eq!(Error::Transport(text()).code(), "transport");
        assert_eq!(Error::Config(text()).code(), "config");
        assert_eq!(Error::Stop(text()).code(), "stop");
        assert_eq!(Error::Terminal(text()).code(), "tui");
        assert_eq!(Error::Io(text()).code(), "io");
        assert_eq!(Error::Usage(text()).code(), "usage");
        assert_eq!(Error::Invalid(text()).code(), "invalid");
        let core = Error::from(nudo_core::Error::NoProject("no project here".into()));
        assert_eq!(core.code(), "no_project");
    }

    #[test]
    fn exit_codes_tell_usage_and_partial_failures_apart() {
        let usage = Error::Usage("bad".into());
        assert_eq!(usage.exit_code(), 2);
        assert_eq!(usage.with_hint("try this").exit_code(), 2);
        let invalid = || Error::Invalid("bad".into());
        assert_eq!(invalid().exit_code(), 1);
        assert_eq!(invalid().with_applied(&[]).exit_code(), 1);
        let partial = invalid().with_applied(&[task("a")]);
        assert_eq!(partial.exit_code(), 3);
        assert_eq!(partial.with_hint("try this").exit_code(), 3);
        let comments = invalid().with_deleted_comments(vec!["abc123".into()]);
        assert_eq!(comments.exit_code(), 3);
        let links = invalid().with_detached_links(vec!["def456".into()]);
        assert_eq!(links.exit_code(), 3);
    }

    #[test]
    fn display_is_the_message_alone() {
        let api = Error::Api {
            code: "forbidden".into(),
            message: "not allowed".into(),
            subject: None,
            reason: None,
        };
        assert_eq!(api.to_string(), "not allowed");
        assert_eq!(
            Error::Stop("did not stop".into()).to_string(),
            "did not stop"
        );
        let core = nudo_core::Error::Invalid("bad date".into());
        let expected = core.to_string();
        assert_eq!(Error::Core(core).to_string(), expected);
    }

    fn api(code: &str, message: &str) -> Error {
        Error::Api {
            code: code.into(),
            message: message.into(),
            subject: None,
            reason: None,
        }
    }

    fn api_about(code: &str, message: &str, entity: &str, reference: &str) -> Error {
        Error::Api {
            code: code.into(),
            message: message.into(),
            subject: Some(Subject {
                entity: entity.into(),
                reference: reference.into(),
            }),
            reason: None,
        }
    }

    #[test]
    fn known_codes_show_the_catalog_text_with_their_argument() {
        let cases = [
            ("not_found", "not found: task 1a2b", "not found: task 1a2b"),
            (
                "ambiguous",
                "prefix '1a' matches more than one task",
                "prefix '1a' matches more than one task",
            ),
            (
                "no_project",
                "'/tmp/x' is not inside a git repo or an initialized project",
                "'/tmp/x' is not inside a git repo or an initialized project",
            ),
            (
                "control_character",
                "a task title can't contain control characters (found U+001B)",
                "a task title can't contain control characters (found U+001B)",
            ),
            (
                "control_character",
                "task notes can't contain control characters other than line breaks and tabs \
                 (found U+0007)",
                "task notes can't contain control characters other than line breaks and tabs \
                 (found U+0007)",
            ),
            (
                "control_character",
                "a project name can't contain control characters (found U+202E)",
                "a project name can't contain control characters (found U+202E)",
            ),
            (
                "unauthorized",
                "missing or invalid token",
                "this device has no valid session: the token is missing or unknown (run `nudo login`)",
            ),
            (
                "session_revoked",
                "this session was revoked",
                "this device's session was revoked (run `nudo login` to pair it again)",
            ),
            (
                "invalid_code",
                "this pairing code is not valid",
                "this pairing code is not valid: it may be wrong, expired or already used",
            ),
            (
                "auth_disabled",
                "this server requires no session, so it has no devices; set NUDO_TOKEN to pair or list them",
                "this server requires no session, so it has no devices to pair or list (set NUDO_TOKEN on the server)",
            ),
            (
                "too_many_attempts",
                "too many failed attempts; try again later",
                "too many failed attempts from this address: wait a few minutes and try again",
            ),
            (
                "payload_too_large",
                "the request body is too large",
                "the request is too large for the server (the limit is 1 MiB)",
            ),
            (
                "request_timeout",
                "the request body took too long to arrive",
                "the request took too long to reach the server and nothing changed: try again",
            ),
        ];
        for (code, text, shown) in cases {
            assert_eq!(api(code, text).localized(), shown, "{code}");
        }
    }

    #[test]
    fn an_invalid_id_is_told_too_short_or_invalid() {
        let too_short = api(
            "invalid",
            "ID 'd9' is too short: it needs at least 4 characters",
        );
        assert_eq!(
            too_short.localized(),
            "ID 'd9' is too short: use at least 4 characters"
        );
        assert_eq!(
            api("invalid", "invalid ID: 'xyz9'").localized(),
            "invalid ID: 'xyz9'"
        );
        assert_eq!(
            api("invalid", "something else").localized(),
            "something else"
        );
    }

    fn invalid_with(name: &str, args: &[(&str, &str)]) -> Error {
        Error::Api {
            code: "invalid".into(),
            message: "the server's English text".into(),
            subject: None,
            reason: Some(Box::new(Reason {
                name: name.into(),
                args: args
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
            })),
        }
    }

    #[test]
    fn invalid_errors_are_worded_by_their_reason() {
        let cases = [
            (
                "id_too_short",
                vec![("id", "d9"), ("min", "4")],
                "ID 'd9' is too short: use at least 4 characters",
            ),
            ("invalid_id", vec![("id", "xyz9")], "invalid ID: 'xyz9'"),
            ("title_empty", vec![], "a task needs a title"),
            (
                "title_too_long",
                vec![("max", "230"), ("chars", "231")],
                "a task title can have at most 230 characters (this one has 231); put the details in the notes",
            ),
            (
                "parent_in_other_project",
                vec![],
                "a subtask must be in the same project as its parent",
            ),
            (
                "subtask_too_deep",
                vec![],
                "only one level of subtasks is supported",
            ),
            ("own_parent", vec![], "a task cannot be its own parent"),
            (
                "under_own_subtask",
                vec![],
                "a task cannot go under one of its own subtasks",
            ),
            (
                "parent_has_subtasks",
                vec![],
                "a task with subtasks cannot become a subtask",
            ),
            ("comment_empty", vec![], "a comment can't be empty"),
            (
                "label_added_and_removed",
                vec![],
                "a label can't be added and removed at once",
            ),
            (
                "unrecognized_date",
                vec![("input", "soon")],
                "unrecognized date: 'soon'",
            ),
            (
                "unrecognized_time",
                vec![("input", "late")],
                "unrecognized time: 'late'",
            ),
            (
                "stage_not_in_project",
                vec![("stage", "ready"), ("valid", "open, needs-input")],
                "'ready' is not a stage of this project (its stages: open, needs-input)",
            ),
            (
                "mandatory_stage",
                vec![("stage", "open")],
                "the stage 'open' is mandatory: every project has it",
            ),
            (
                "invalid_stage_id",
                vec![("id", "unknown")],
                "invalid stage id: 'unknown'",
            ),
            (
                "too_many_stages",
                vec![("max", "32")],
                "a project has at most 32 stages",
            ),
        ];
        for (name, args, shown) in cases {
            assert_eq!(invalid_with(name, &args).localized(), shown, "{name}");
        }
    }

    #[test]
    fn changed_notes_name_their_task() {
        // Built from the core's own sentence, so rewording it breaks this test.
        let task = nudo_core::model::TaskId::now_v7();
        let expected = format!(
            "the notes of task {} changed since you read them",
            nudo_core::model::short_id(&task)
        );
        let core = Core::NotesChanged { task };
        assert_eq!(api(core.code(), &core.to_string()).localized(), expected);
        assert_eq!(Error::from(core).localized(), expected);
        assert_eq!(api("notes_changed", "odd").localized(), "odd");
    }

    #[test]
    fn a_stage_in_use_names_its_tasks_and_gets_the_advice_on_where_they_go() {
        let core = Core::StageInUse {
            stage: nudo_core::model::StageId::READY,
            tasks: 3,
        };
        let expected = "stage 'ready' still has 3 task(s)";
        let err = api(core.code(), &core.to_string());
        assert_eq!(err.localized(), expected);
        assert_eq!(Error::from(core).localized(), expected);
        let hinted = err.with_stage_hints();
        assert!(hinted.hint().unwrap().contains("--to"));
        // The text of another shape stays as the server worded it.
        assert_eq!(api("stage_in_use", "odd").localized(), "odd");
    }

    #[test]
    fn only_a_missing_stage_or_a_stage_in_use_gets_stage_advice() {
        let missing = invalid_with("stage_not_in_project", &[("stage", "x"), ("valid", "y")])
            .with_stage_hints();
        assert!(missing.hint().unwrap().contains("nudo stage init"));
        let kept = invalid_with("title_empty", &[]).with_stage_hints();
        assert!(kept.hint().is_none());
        let core = Error::from(Core::Rejected(nudo_core::Rejection::StageNotInProject {
            stage: nudo_core::model::StageId::READY,
            valid: "open".into(),
        }))
        .with_stage_hints();
        assert!(core.hint().unwrap().contains("nudo stage ls"));
        // A hint that is there stays.
        let own = invalid_with("stage_not_in_project", &[("stage", "x"), ("valid", "y")])
            .with_hint("mine")
            .with_stage_hints();
        assert_eq!(own.hint(), Some("mine"));
    }

    #[test]
    fn a_core_rejection_is_worded_by_its_reason() {
        let err = Error::from(Core::Rejected(nudo_core::Rejection::TitleEmpty));
        assert_eq!(err.localized(), "a task needs a title");
        assert_eq!(err.code(), "invalid");
    }

    #[test]
    fn an_invalid_error_without_reason_falls_back_to_the_text() {
        // A reason this build does not know, or one missing a value its wording needs.
        assert_eq!(
            invalid_with("from_the_future", &[]).localized(),
            "the server's English text"
        );
        assert_eq!(
            invalid_with("title_too_long", &[("max", "230")]).localized(),
            "the server's English text"
        );
        // An old server's marker text still works.
        assert_eq!(
            api("invalid", "invalid ID: 'xyz9'").localized(),
            "invalid ID: 'xyz9'"
        );
    }

    #[test]
    fn real_core_errors_yield_their_arguments() {
        use nudo_core::Error as Core;
        let cases = [
            Core::not_found(Entity::Task, "1a2b"),
            Core::ambiguous(Entity::Task, "1a"),
            Core::NoProject("/tmp/x".into()),
            Core::ControlCharacter {
                field: TextField::Title,
                found: '\u{1b}',
            },
            Core::ControlCharacter {
                field: TextField::Notes,
                found: '\u{85}',
            },
            Core::ControlCharacter {
                field: TextField::ProjectName,
                found: '\u{2066}',
            },
            Core::ControlCharacter {
                field: TextField::Label,
                found: '\u{7}',
            },
            Core::ControlCharacter {
                field: TextField::Comment,
                found: '\u{1b}',
            },
            Core::ControlCharacter {
                field: TextField::Author,
                found: '\n',
            },
            Core::ControlCharacter {
                field: TextField::DeviceName,
                found: '\u{7}',
            },
            Core::ControlCharacter {
                field: TextField::StageName,
                found: '\u{7}',
            },
            Core::ControlCharacter {
                field: TextField::UserName,
                found: '\u{202e}',
            },
        ];
        for core in cases {
            let argument = match &core {
                Core::NotFound { reference, .. } => reference.clone(),
                Core::Ambiguous { prefix, .. } => prefix.clone(),
                Core::NoProject(path) => path.clone(),
                Core::ControlCharacter { found, .. } => format!("U+{:04X}", u32::from(*found)),
                _ => unreachable!(),
            };
            // The lookup found the argument: the catalog text carries it.
            assert!(Error::Core(core).localized().contains(&argument));
        }
    }

    #[test]
    fn a_not_found_entity_names_its_own_noun() {
        let cases = [
            ("task", "1a2b", "not found: task 1a2b"),
            ("project", "p1", "not found: project p1"),
            ("comment", "c1", "not found: comment c1"),
            ("link", "ab", "not found: link ab"),
            ("device", "d1", "not found: device d1"),
            ("label", "bug", "not found: label 'bug'"),
            ("project_path", "/x", "not found: project path '/x'"),
            ("dependency", "a -> b", "not found: dependency a -> b"),
        ];
        for (entity, reference, shown) in cases {
            let err = api_about(
                "not_found",
                "text the catalog does not use",
                entity,
                reference,
            );
            assert_eq!(err.localized(), shown, "{entity}");
        }
    }

    #[test]
    fn an_ambiguous_entity_names_its_own_noun() {
        let cases = [
            ("task", "prefix 'ab' matches more than one task"),
            ("comment", "prefix 'ab' matches more than one comment"),
            ("link", "prefix 'ab' matches more than one link"),
            ("device", "prefix 'ab' matches more than one device"),
        ];
        for (entity, shown) in cases {
            let err = api_about("ambiguous", "unused", entity, "ab");
            assert_eq!(err.localized(), shown, "{entity}");
        }
    }

    #[test]
    fn an_entity_the_build_does_not_know_falls_back_to_the_text() {
        let err = api_about("not_found", "not found: gadget 7", "gadget", "7");
        assert_eq!(err.localized(), "not found: gadget 7");
    }

    #[test]
    fn a_core_error_names_its_entity_too() {
        let err = Error::from(Core::ambiguous(Entity::Comment, "ab"));
        assert_eq!(err.localized(), "prefix 'ab' matches more than one comment");
    }

    #[test]
    fn unknown_codes_and_unexpected_shapes_keep_the_server_text() {
        assert_eq!(api("invalid", "bad date 'x'").localized(), "bad date 'x'");
        assert_eq!(api("weird_code", "whatever").localized(), "whatever");
        assert_eq!(api("not_found", "gone").localized(), "gone");
        assert_eq!(api("ambiguous", "no quotes").localized(), "no quotes");
        assert_eq!(api("no_project", "nothing").localized(), "nothing");
        for text in [
            "something else (found U+001B)",
            "a task title can't contain control characters",
            "a task title can't contain control characters [found U+001B]",
        ] {
            assert_eq!(api("control_character", text).localized(), text);
        }
    }

    fn task(title: &str) -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::now_v7(),
            project_id: ProjectId::now_v7(),
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    #[test]
    fn hints_and_applied_tasks_keep_the_code_and_the_texts() {
        let wrapped = [
            api("not_found", "not found: task 1a2b").with_hint("see `nudo ls`"),
            api("not_found", "not found: task 1a2b").with_applied(&[task("first")]),
            api("not_found", "not found: task 1a2b")
                .with_hint("see `nudo ls`")
                .with_applied(&[task("first")]),
        ];
        let alone = api("not_found", "not found: task 1a2b");
        for err in wrapped {
            assert_eq!(err.code(), "not_found");
            assert_eq!(err.to_string(), alone.to_string());
            // The wrappers add no text of their own, to `--json` or to a person.
            assert_eq!(err.localized(), alone.localized());
        }
        let core =
            Error::from(Core::ambiguous(Entity::Task, "1a")).with_hint("use more characters");
        assert_eq!(core.code(), "ambiguous");
        assert_eq!(core.hint(), Some("use more characters"));
        assert!(core.localized().contains("'1a'"), "{}", core.localized());
    }

    #[test]
    fn a_hint_is_added_once_and_only_for_its_code() {
        let none = api("no_project", "x").hint_if("not_found", "h");
        assert_eq!(none.hint(), None);
        let added = api("no_project", "x").hint_if("no_project", "first");
        assert_eq!(added.hint(), Some("first"));
        let kept = added.hint_if("no_project", "second");
        assert_eq!(kept.hint(), Some("first"));
        // An explicit hint replaces it, without nesting the error twice.
        let replaced = kept.with_hint("third");
        assert_eq!(replaced.hint(), Some("third"));
        assert!(
            matches!(&replaced, Error::Hinted { error, .. } if matches!(**error, Error::Api { .. }))
        );
        // Through the tasks changed before, the hint is still found.
        let partial = replaced.with_applied(&[task("first")]);
        assert_eq!(partial.hint(), Some("third"));
    }

    #[test]
    fn no_applied_tasks_leave_the_error_as_it_was() {
        let err = Error::Invalid("bad".into()).with_applied(&[]);
        assert!(matches!(err, Error::Invalid(_)), "{err:?}");
        let err = Error::Invalid("bad".into()).with_applied(&[task("a"), task("b")]);
        assert!(
            matches!(&err, Error::Partial { applied, .. } if applied.len() == 2),
            "{err:?}"
        );
        assert_eq!(err.code(), "invalid");
    }

    #[test]
    fn refused_keeps_its_code_and_its_own_text() {
        // Its text is already the user's: not looked up again, even with a known code.
        let err = Error::Refused {
            code: "not_found",
            message: "not found: no project called 'x'".into(),
        };
        assert_eq!(err.code(), "not_found");
        assert_eq!(err.to_string(), "not found: no project called 'x'");
        assert_eq!(err.localized(), "not found: no project called 'x'");
        assert_eq!(err.hint(), None);
    }
}
