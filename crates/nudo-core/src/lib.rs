//! nudo core: data model, migrations, project identity and task logic.

pub mod backup;
pub mod config;
pub mod due;
mod error;
pub mod model;
pub mod project;
pub mod store;

pub use error::{Error, Result};
pub use store::Store;

/// Name of this machine, used to record where each project lives on disk.
pub fn machine_name() -> String {
    gethostname::gethostname().to_string_lossy().into_owned()
}
