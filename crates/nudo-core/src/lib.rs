//! nudo core: data model, project identity and task logic. The SQLite store,
//! its migrations and backups live behind the `store` feature, which only
//! nudod enables.

#[cfg(feature = "store")]
pub mod backup;
pub mod config;
pub mod due;
mod error;
pub mod model;
pub mod project;
#[cfg(feature = "store")]
pub mod store;

pub use error::{Error, Result};
#[cfg(feature = "store")]
pub use store::Store;

/// Name of this machine, used to record where each project lives on disk.
pub fn machine_name() -> String {
    gethostname::gethostname().to_string_lossy().into_owned()
}
