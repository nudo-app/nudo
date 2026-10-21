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

    #[error("'{path}' is inside project '{name}' ({ancestor}); projects cannot be nested")]
    NestedProject {
        path: String,
        ancestor: String,
        name: String,
    },

    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
}

impl Error {
    /// Stable machine-readable code, used in API error responses.
    pub fn code(&self) -> &'static str {
        match self {
            #[cfg(feature = "store")]
            Error::Db(_) | Error::Migration(_) => "internal",
            Error::Io(_) => "internal",
            Error::NotFound(_) => "not_found",
            Error::Ambiguous(_) => "ambiguous",
            Error::Invalid(_) => "invalid",
            Error::NoProject(_) => "no_project",
            Error::NestedProject { .. } => "nested_project",
        }
    }
}
