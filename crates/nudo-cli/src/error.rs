//! The CLI's error type. Each variant carries the stable `code` reported by `--json`.

use std::fmt;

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
}
