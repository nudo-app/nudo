//! Helpers shared by the nudo-core integration tests.

// Each test binary uses only some of these.
#![allow(dead_code)]

use std::path::PathBuf;

use nudo_core::model::ProjectKind;
use nudo_core::project::ProjectIdentity;

pub const MACHINE: &str = "laptop";

pub fn git_identity(key: &str, root: &str) -> ProjectIdentity {
    ProjectIdentity {
        aliases: Vec::new(),
        key: key.into(),
        name: root.rsplit('/').next().unwrap().into(),
        kind: ProjectKind::Git,
        root: PathBuf::from(root),
    }
}

pub fn dir_identity(root: &str) -> ProjectIdentity {
    ProjectIdentity {
        aliases: Vec::new(),
        key: root.into(),
        name: root.rsplit('/').next().unwrap().into(),
        kind: ProjectKind::Dir,
        root: PathBuf::from(root),
    }
}
