use thiserror::Error;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, Error)]
pub enum Error {
    #[cfg(feature = "store")]
    #[error("database: {0}")]
    Db(#[from] rusqlite::Error),

    #[cfg(feature = "store")]
    #[error("migrations: {0}")]
    Migration(#[from] refinery::Error),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("prefix '{0}' matches more than one task")]
    Ambiguous(String),

    #[error("{0}")]
    Invalid(String),

    /// A title, notes or a project name with a character that [`crate::text`] refuses there.
    #[error("{} (found {})", .field.rule(), code_point(*.found))]
    ControlCharacter { field: TextField, found: char },

    #[error("'{0}' is not inside a git repo or an initialized project")]
    NoProject(String),

    #[error("'{path}' is inside git repo '{name}' ({ancestor}); a repo cannot contain projects")]
    NestedProject {
        path: String,
        ancestor: String,
        name: String,
    },

    #[error("'{path}' already belongs to project '{name}'")]
    PathTaken { path: String, name: String },

    #[error("a project named '{name}' already has key '{key}' (it has no path on this machine)")]
    ProjectExists { key: String, name: String },

    /// The config file cannot be read or parsed.
    #[error("{0}")]
    Config(String),

    /// A database or snapshot file failed verification.
    #[error("{0}")]
    Corrupt(String),

    /// A snapshot's search index doesn't match its tasks. It can be rebuilt from them.
    #[error("{0}")]
    SearchIndex(String),

    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
}

impl Error {
    /// Stable machine-readable code, used in API error responses.
    pub fn code(&self) -> &'static str {
        match self {
            #[cfg(feature = "store")]
            Error::Db(_) | Error::Migration(_) => "internal",
            Error::Config(_) | Error::Corrupt(_) | Error::SearchIndex(_) | Error::Io(_) => {
                "internal"
            }
            Error::NotFound(_) => "not_found",
            Error::Ambiguous(_) => "ambiguous",
            Error::Invalid(_) => "invalid",
            Error::ControlCharacter { .. } => "control_character",
            Error::NoProject(_) => "no_project",
            Error::NestedProject { .. } => "nested_project",
            Error::PathTaken { .. } => "path_taken",
            Error::ProjectExists { .. } => "project_exists",
        }
    }
}

/// The text that [`Error::ControlCharacter`] is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextField {
    Title,
    Notes,
    ProjectName,
}

impl TextField {
    pub const ALL: [TextField; 3] = [TextField::Title, TextField::Notes, TextField::ProjectName];

    /// The rule this text breaks, which starts the error's English message. Clients find
    /// the field of a `control_character` error by it.
    pub fn rule(self) -> &'static str {
        match self {
            TextField::Title => "a task title can't contain control characters",
            TextField::Notes => {
                "task notes can't contain control characters other than line breaks and tabs"
            }
            TextField::ProjectName => "a project name can't contain control characters",
        }
    }
}

/// A character as `U+001B`.
fn code_point(c: char) -> String {
    format!("U+{:04X}", u32::from(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn environment_failures_are_internal() {
        assert_eq!(Error::Config("x".into()).code(), "internal");
        assert_eq!(Error::Corrupt("x".into()).code(), "internal");
        assert_eq!(Error::SearchIndex("x".into()).code(), "internal");
    }

    #[test]
    fn control_characters_have_their_own_code_and_name_the_field_and_the_character() {
        let err = |field, found| Error::ControlCharacter { field, found };
        assert_eq!(err(TextField::Title, '\u{1b}').code(), "control_character");
        assert_eq!(
            err(TextField::Title, '\u{1b}').to_string(),
            "a task title can't contain control characters (found U+001B)"
        );
        assert_eq!(
            err(TextField::Notes, '\u{7}').to_string(),
            "task notes can't contain control characters other than line breaks and tabs \
             (found U+0007)"
        );
        assert_eq!(
            err(TextField::ProjectName, '\u{202e}').to_string(),
            "a project name can't contain control characters (found U+202E)"
        );
    }
}
