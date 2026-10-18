use thiserror::Error;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("database: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("migrations: {0}")]
    Migration(#[from] refinery::Error),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("prefix '{0}' matches more than one task")]
    Ambiguous(String),

    #[error("{0}")]
    Invalid(String),

    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
}
