//! Sets `NUDO_VERSION`, which becomes `nudo_core::VERSION`: the workspace's semver plus
//! the short commit hash when it is known. The commit comes from `NUDO_COMMIT`, for
//! builds without the repo such as the Docker image, or else from git.

use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=NUDO_COMMIT");
    // HEAD moves on a checkout, and its reflog on anything that changes the commit.
    for path in ["HEAD", "logs/HEAD"] {
        // Cargo rebuilds every time for a path that does not exist, as logs/HEAD may not.
        if let Some(path) = git(&["rev-parse", "--git-path", path])
            && Path::new(&path).exists()
        {
            println!("cargo:rerun-if-changed={path}");
        }
    }

    let semver = env!("CARGO_PKG_VERSION");
    let commit = std::env::var("NUDO_COMMIT")
        .ok()
        .map(|commit| commit.trim().to_string())
        .filter(|commit| !commit.is_empty())
        .or_else(|| git(&["rev-parse", "--short", "HEAD"]));
    let version = match commit {
        Some(commit) => format!("{semver}+{commit}"),
        None => semver.to_string(),
    };
    println!("cargo:rustc-env=NUDO_VERSION={version}");
}

/// Output of a git command, or `None` when it fails: no git, or not in a repo.
fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.trim().to_string()).filter(|text| !text.is_empty())
}
