//! The CLI's error type, the only one its commands, the client and the TUI return. Each
//! variant carries the stable `code` reported by `--json`; `main` turns it into a
//! [`Report`](crate::report::Report).

use nudo_core::TextField;
use nudo_core::model::Task;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// nudod answered with an error.
    #[error("{message}")]
    Api { code: String, message: String },
    /// Nothing answers at the server address: the connection itself failed.
    #[error("{0}")]
    Unreachable(String),
    /// nudod cannot be started, or was reached but its answer was missing, late or unexpected.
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
    /// Other local I/O: the current directory, the notes temp file, the editor.
    #[error("{0}")]
    Io(String),
    #[error("{0}")]
    Usage(String),
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Core(#[from] nudo_core::Error),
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

impl Error {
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
        let (code, text) = match self {
            Self::Api { code, message } => (code.as_str(), message.clone()),
            Self::Core(err) => (err.code(), err.to_string()),
            Self::Hinted { error, .. }
            | Self::Partial { error, .. }
            | Self::PartialComments { error, .. }
            | Self::PartialLinks { error, .. } => {
                return error.localized();
            }
            _ => return self.to_string(),
        };
        localize(code, &text).unwrap_or(text)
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
fn localize(code: &str, text: &str) -> Option<String> {
    match code {
        "not_found" => {
            let what = text.strip_prefix("not found: ")?;
            Some(fl!("error-not-found", what = what))
        }
        "ambiguous" => {
            let prefix = quoted(text)?;
            Some(fl!("error-ambiguous", prefix = prefix))
        }
        "no_project" => {
            let path = quoted(text)?;
            Some(fl!("error-no-project", path = path))
        }
        "unauthorized" => Some(fl!("error-unauthorized")),
        "session_revoked" => Some(fl!("error-session-revoked")),
        "invalid_code" => Some(fl!("error-invalid-code")),
        "auth_disabled" => Some(fl!("error-auth-disabled")),
        "too_many_attempts" => Some(fl!("error-too-many-attempts")),
        "payload_too_large" => Some(fl!("error-payload-too-large")),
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
            })
        }
        _ => None,
    }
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
    use nudo_core::TextField;
    use nudo_core::model::Task;
    use nudo_core::model::{ProjectId, TaskId};

    use super::Error;

    #[test]
    fn each_variant_keeps_its_code() {
        let text = || "message".to_string();
        let api = Error::Api {
            code: "not_found".into(),
            message: text(),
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
    fn display_is_the_message_alone() {
        let api = Error::Api {
            code: "forbidden".into(),
            message: "not allowed".into(),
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
        ];
        for (code, text, shown) in cases {
            assert_eq!(api(code, text).localized(), shown, "{code}");
        }
    }

    #[test]
    fn real_core_errors_yield_their_arguments() {
        use nudo_core::Error as Core;
        let cases = [
            Core::NotFound("task 1a2b".into()),
            Core::Ambiguous("1a".into()),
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
        ];
        for core in cases {
            let argument = match &core {
                Core::NotFound(what) => what.clone(),
                Core::Ambiguous(prefix) => prefix.clone(),
                Core::NoProject(path) => path.clone(),
                Core::ControlCharacter { found, .. } => format!("U+{:04X}", u32::from(*found)),
                _ => unreachable!(),
            };
            // The lookup found the argument: the catalog text carries it.
            assert!(Error::Core(core).localized().contains(&argument));
        }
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
        let core = Error::from(Core::Ambiguous("1a".into())).with_hint("use more characters");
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
