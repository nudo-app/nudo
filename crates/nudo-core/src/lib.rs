//! nudo core: data model, project identity and task logic. The SQLite store,
//! its migrations and taking backups live behind the `store` feature, which only
//! nudod enables.
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/nudo-app/nudo/main/art/nudo-256.png",
    html_favicon_url = "https://raw.githubusercontent.com/nudo-app/nudo/main/art/nudo-256.png"
)]

pub mod api;
pub mod backup;
pub mod color;
pub mod config;
pub mod due;
mod error;
pub mod model;
#[cfg(feature = "store")]
pub mod private_files;
pub mod project;
pub mod remote;
#[cfg(feature = "json-schema")]
mod schema;
#[cfg(feature = "store")]
pub mod store;
pub mod text;

pub use error::{Entity, Error, Rejection, Result, TextField, utf8_path};
#[cfg(feature = "store")]
pub use store::Store;

/// Version of this build: the workspace's semver plus the short commit hash when the
/// build knows it, like `0.1.0+8eb107d`. See `build.rs`.
pub const VERSION: &str = env!("NUDO_VERSION");

/// The workspace's semver, without the commit: `0.1.0`, or `0.1.0-rc.1` for a pre-release.
/// What the TUI shows as the version of this build.
pub const SEMVER: &str = env!("CARGO_PKG_VERSION");

/// Name of this machine, used to record where each project lives on disk.
pub fn machine_name() -> String {
    gethostname::gethostname().to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::{SEMVER, VERSION};

    #[test]
    fn the_semver_is_the_version_without_its_build() {
        assert!(VERSION.starts_with(SEMVER), "{VERSION} {SEMVER}");
        assert!(!SEMVER.contains('+'), "{SEMVER}");
    }
}
