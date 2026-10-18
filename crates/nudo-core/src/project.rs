//! Project identity: which project a directory belongs to.
//!
//! Runs on the client (CLI/TUI), which is the side that sees the file system;
//! the server only receives the resolved identity.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::model::ProjectKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectIdentity {
    /// Stable key: normalized remote (`forgejo.example.com/xleon/foo`) or absolute path.
    pub key: String,
    pub name: String,
    pub kind: ProjectKind,
    /// Root on this machine (the main repo root, or the directory itself).
    pub root: PathBuf,
}

/// Resolves the project of `dir`, mapping `~/.ssh/config` aliases to their real host.
pub fn resolve(dir: &Path) -> Result<ProjectIdentity> {
    resolve_with(dir, ssh_hostname)
}

/// Like [`resolve`], with a custom SSH host resolver (tests use a no-op one).
pub fn resolve_with(
    dir: &Path,
    ssh_host: impl Fn(&str) -> Option<String>,
) -> Result<ProjectIdentity> {
    let dir = dir.canonicalize()?;

    let Some(root) = git_main_root(&dir) else {
        return Ok(ProjectIdentity {
            key: path_key(&dir),
            name: dir_name(&dir),
            kind: ProjectKind::Dir,
            root: dir,
        });
    };

    let remote = git(&root, &["config", "--get", "remote.origin.url"]);
    let parsed = remote.as_deref().and_then(parse_remote);
    let key = match parsed {
        Some(remote) => {
            let host = if remote.ssh {
                ssh_host(&remote.host).unwrap_or(remote.host)
            } else {
                remote.host
            };
            format!("{}/{}", host.to_lowercase(), remote.path.to_lowercase())
        }
        None => path_key(&root),
    };

    Ok(ProjectIdentity {
        key,
        name: dir_name(&root),
        kind: ProjectKind::Git,
        root,
    })
}

/// Root of the *main* repo: from a subdirectory it goes up to the root, and from a worktree
/// it jumps to the repo the worktree belongs to. `None` if `dir` is not inside a git repo.
fn git_main_root(dir: &Path) -> Option<PathBuf> {
    let out = git(
        dir,
        &[
            "rev-parse",
            "--path-format=absolute",
            "--show-toplevel",
            "--git-common-dir",
        ],
    )?;
    let mut lines = out.lines();
    let toplevel = PathBuf::from(lines.next()?);
    let common_dir = PathBuf::from(lines.next()?);

    // In a regular repo or a worktree, the common dir is `<main repo>/.git`.
    // For submodules (`.git/modules/x`) and similar setups, use git's own toplevel.
    let root = match common_dir.file_name() {
        Some(name) if name == ".git" => common_dir.parent()?.to_path_buf(),
        _ => toplevel,
    };
    root.canonicalize().ok()
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (!s.is_empty()).then_some(s)
}

/// Real host of an SSH alias, from `ssh -G` (only reads the config, never connects).
fn ssh_hostname(alias: &str) -> Option<String> {
    let out = Command::new("ssh").arg("-G").arg(alias).output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout)
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("hostname ").map(str::to_string))
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn dir_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path_key(path))
}

#[derive(Debug, PartialEq, Eq)]
struct Remote {
    host: String,
    /// `owner/repo`, without `.git` or stray slashes.
    path: String,
    /// For SSH, the host may be an alias from `~/.ssh/config`.
    ssh: bool,
}

/// Splits a remote URL into host and path. User, port and scheme are ignored, so
/// `git@host:o/r.git`, `ssh://git@host:2222/o/r` and `https://host/o/r` are equal.
/// Local remotes (`/path`, `file://`) identify nothing outside this machine: `None`.
fn parse_remote(url: &str) -> Option<Remote> {
    let url = url.trim();
    let (ssh, host, path) = if let Some((scheme, rest)) = url.split_once("://") {
        let ssh = match scheme {
            "ssh" | "git+ssh" | "ssh+git" => true,
            "http" | "https" | "git" => false,
            _ => return None,
        };
        let (authority, path) = rest.split_once('/')?;
        let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
        let host = host.split_once(':').map_or(host, |(h, _)| h);
        (ssh, host, path)
    } else {
        // scp-like syntax: [user@]host:path. No ':' before the first '/' means a local path.
        let (authority, path) = url.split_once(':')?;
        if authority.contains('/') {
            return None;
        }
        let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
        (true, host, path)
    };

    let path = path.trim_matches('/');
    let path = path
        .strip_suffix(".git")
        .unwrap_or(path)
        .trim_end_matches('/');
    if host.is_empty() || path.is_empty() {
        return None;
    }
    Some(Remote {
        host: host.to_string(),
        path: path.to_string(),
        ssh,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn remote(url: &str) -> Option<(String, String, bool)> {
        parse_remote(url).map(|r| (r.host, r.path, r.ssh))
    }

    #[test]
    fn remote_forms_normalize_to_the_same_thing() {
        let expected = Some(("forgejo".into(), "xleon/foo".into(), true));
        assert_eq!(remote("git@forgejo:xleon/foo.git"), expected);
        assert_eq!(remote("forgejo:xleon/foo"), expected);
        assert_eq!(remote("ssh://git@forgejo:2222/xleon/foo.git"), expected);
        assert_eq!(remote("ssh://forgejo/xleon/foo/"), expected);

        let https = Some(("forgejo".into(), "xleon/foo".into(), false));
        assert_eq!(remote("https://forgejo/xleon/foo.git"), https);
        assert_eq!(remote("https://user:token@forgejo:443/xleon/foo"), https);
    }

    #[test]
    fn nested_paths_are_kept() {
        assert_eq!(
            remote("https://gitlab.com/group/sub/repo.git"),
            Some(("gitlab.com".into(), "group/sub/repo".into(), false))
        );
    }

    #[test]
    fn local_remotes_are_ignored() {
        assert_eq!(remote("/srv/git/foo.git"), None);
        assert_eq!(remote("./foo"), None);
        assert_eq!(remote("file:///srv/git/foo.git"), None);
        assert_eq!(remote(""), None);
    }
}
