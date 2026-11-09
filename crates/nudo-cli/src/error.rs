//! The CLI's error type. Each variant carries the stable `code` reported by `--json`.

use std::fmt;

use nudo_core::TextField;

#[derive(Debug)]
pub enum Error {
    /// nudod answered with an error.
    Api {
        code: String,
        message: String,
    },
    /// Nothing answers at the server address: the connection itself failed.
    Unreachable(String),
    /// nudod cannot be started, or was reached but its answer was missing, late or unexpected.
    Transport(String),
    /// The config file: its location, reading, parsing, unknown keys, bad values, writing.
    Config(String),
    /// Stopping the local server failed.
    Stop(String),
    /// The terminal UI could not start or draw.
    Terminal(String),
    /// Other local I/O: the current directory, the notes temp file, the editor.
    Io(String),
    Usage(String),
    Invalid(String),
    Core(nudo_core::Error),
}

impl Error {
    pub fn code(&self) -> &str {
        match self {
            Error::Api { code, .. } => code,
            Error::Unreachable(_) | Error::Transport(_) => "transport",
            Error::Config(_) => "config",
            Error::Stop(_) => "stop",
            Error::Terminal(_) => "tui",
            Error::Io(_) => "io",
            Error::Usage(_) => "usage",
            Error::Invalid(_) => "invalid",
            Error::Core(err) => err.code(),
        }
    }

    /// The text to show a person: a catalog message for the frequent errors with a
    /// fixed wording (found by `code`), the server's own text for any other.
    ///
    /// `Display` stays the server's English text, which `--json` reports.
    pub fn localized(&self) -> String {
        let (code, text) = match self {
            Error::Api { code, message } => (code.as_str(), message.clone()),
            Error::Core(err) => (err.code(), err.to_string()),
            _ => return self.to_string(),
        };
        localize(code, &text).unwrap_or(text)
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

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api { message, .. }
            | Error::Unreachable(message)
            | Error::Transport(message)
            | Error::Config(message)
            | Error::Stop(message)
            | Error::Terminal(message)
            | Error::Io(message)
            | Error::Usage(message)
            | Error::Invalid(message) => f.write_str(message),
            Error::Core(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<nudo_core::Error> for Error {
    fn from(err: nudo_core::Error) -> Self {
        Error::Core(err)
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[cfg(test)]
mod tests {
    use nudo_core::TextField;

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
}
