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
            Error::NoProject(_) => "no_project",
            Error::NestedProject { .. } => "nested_project",
            Error::PathTaken { .. } => "path_taken",
            Error::ProjectExists { .. } => "project_exists",
        }
    }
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
}
