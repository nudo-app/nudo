//! Project identity: which project a directory belongs to.
//!
//! Runs on the client (CLI/TUI), which is the side that sees the file system;
//! the server only receives the resolved identity.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::model::ProjectKind;
use crate::remote::repo_key;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectIdentity {
    /// Stable key: normalized remote (`forgejo.example.com/xleon/foo`) or absolute path.
    pub key: String,
    /// More keys of the same repo: the key a known forge's remote had before ADR 0095 wrote
    /// it as the forge's repo path, so that a project created by an older client is found,
    /// and its other remotes, when none is called `origin`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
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
    let dir = canonicalize(dir).map_err(crate::Error::io(dir))?;
    // The key and `root` travel as JSON, which cannot hold anything else.
    crate::utf8_path(&dir)?;

    let Some(root) = git_main_root(&dir) else {
        return Ok(ProjectIdentity {
            key: path_key(&dir),
            aliases: Vec::new(),
            name: dir_name(&dir),
            kind: ProjectKind::Dir,
            root: dir,
        });
    };

    let mut keys = remote_keys(&root, &ssh_host).into_iter();
    let key = keys.next().unwrap_or_else(|| path_key(&root));

    Ok(ProjectIdentity {
        key,
        aliases: keys.collect(),
        name: dir_name(&root),
        kind: ProjectKind::Git,
        root,
    })
}

/// Keys of the remotes that identify the repo, whatever they are called: `origin` alone if
/// it has one, as the name says it is the repo's home, and otherwise all of them, so that
/// a clone with other remote names on another machine still shares one. `upstream` only
/// counts when there is nothing else: it names someone else's repo, and a fork would end
/// up in that project.
fn remote_keys(root: &Path, ssh_host: &impl Fn(&str) -> Option<String>) -> Vec<String> {
    let names = git(root, &["remote"]).unwrap_or_default();
    let mut remotes: Vec<(&str, String, Option<String>)> = names
        .lines()
        .filter_map(|name| {
            let url = git(root, &["config", "--get", &format!("remote.{name}.url")])?;
            let remote = parse_remote(&url)?;
            let host = if remote.ssh {
                ssh_host(&remote.host).unwrap_or(remote.host)
            } else {
                remote.host
            };
            let legacy = format!("{}/{}", host.to_lowercase(), remote.path.to_lowercase());
            let key = repo_key(&host, &remote.path).unwrap_or_else(|| legacy.clone());
            let legacy = (legacy != key).then_some(legacy);
            Some((name, key, legacy))
        })
        .collect();
    if let Some(origin) = remotes.iter().position(|(name, ..)| *name == "origin") {
        let (_, key, legacy) = remotes.swap_remove(origin);
        return std::iter::once(key).chain(legacy).collect();
    }
    if remotes.len() > 1 {
        remotes.retain(|(name, ..)| *name != "upstream");
    }
    // The keys first, so that the first of them is the project's key; then the legacy ones.
    let mut keys: Vec<String> = Vec::new();
    let legacies: Vec<Option<String>> = remotes.iter().map(|r| r.2.clone()).collect();
    for key in remotes
        .into_iter()
        .map(|r| r.1)
        .chain(legacies.into_iter().flatten())
    {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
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
    canonicalize(&root).ok()
}

/// `Path::canonicalize` without the `\\?\` prefix Windows adds, which would make the
/// same directory a different project key than the path the user types or git prints.
pub fn canonicalize(path: &Path) -> std::io::Result<PathBuf> {
    let canonical = path.canonicalize()?;
    Ok(strip_verbatim_prefix(&canonical).unwrap_or(canonical))
}

/// The path without its Windows verbatim prefix: `\\?\C:\x` becomes `C:\x` and
/// `\\?\UNC\host\share` becomes `\\host\share`. `None` when there is no prefix to
/// strip, or when the rest is not a plain drive or UNC path (a verbatim path may hold
/// names the plain form cannot).
fn strip_verbatim_prefix(path: &Path) -> Option<PathBuf> {
    let text = path.to_str()?;
    let rest = text.strip_prefix(r"\\?\")?;
    if let Some(unc) = rest.strip_prefix(r"UNC\") {
        return Some(PathBuf::from(format!(r"\\{unc}")));
    }
    starts_with_drive(rest).then(|| PathBuf::from(rest))
}

/// Whether `text` starts with a drive letter and a separator: `C:/…` or `C:\…`.
fn starts_with_drive(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\')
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
    let out = Command::new("ssh")
        .args(["-G", "--"])
        .arg(alias)
        .output()
        .ok()?;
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
        .map_or_else(|| path_key(path), |n| n.to_string_lossy().into_owned())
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
        // A drive letter (`C:/repos/x`) is a local Windows path, not scp with host `C`.
        if starts_with_drive(url) {
            return None;
        }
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
    // A host that looks like an option is never valid (git refuses it too).
    if host.is_empty() || host.starts_with('-') || path.is_empty() {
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

    #[cfg(target_os = "linux")]
    #[test]
    fn resolve_refuses_a_non_utf8_dir() {
        use std::os::unix::ffi::OsStrExt;

        let tmp = tempfile::TempDir::new().unwrap();
        let dir = tmp.path().join(std::ffi::OsStr::from_bytes(b"proj-\xff"));
        std::fs::create_dir(&dir).unwrap();
        let err = resolve_with(&dir, |_| None).unwrap_err();
        assert!(matches!(err, crate::Error::Io { .. }), "{err}");
    }

    #[test]
    fn drive_letter_remotes_are_local() {
        assert_eq!(remote("C:/repos/x"), None);
        assert_eq!(remote(r"C:\repos\x"), None);
        assert_eq!(remote("d:/x.git"), None);
        // Longer hosts and non-separator paths stay scp.
        assert!(remote("cc:o/r").is_some());
        assert!(remote("c:o/r").is_some());
    }

    #[test]
    fn verbatim_prefix_is_stripped_from_drive_and_unc_paths() {
        let strip = |s: &str| strip_verbatim_prefix(Path::new(s));
        assert_eq!(strip(r"\\?\C:\repos\x"), Some(PathBuf::from(r"C:\repos\x")));
        assert_eq!(
            strip(r"\\?\UNC\host\share\x"),
            Some(PathBuf::from(r"\\host\share\x"))
        );
        assert_eq!(strip(r"C:\repos\x"), None);
        assert_eq!(strip("/usr/bin"), None);
        assert_eq!(strip(r"\\?\Volume{1234}\x"), None);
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
    fn option_like_hosts_are_ignored() {
        assert_eq!(remote("-Fx:o/r"), None);
        assert_eq!(remote("git@-oProxyCommand=x:o/r"), None);
        assert_eq!(remote("ssh://git@-oX/o/r"), None);
        assert_eq!(remote("https://-x/o/r"), None);
    }

    #[test]
    fn local_remotes_are_ignored() {
        assert_eq!(remote("/srv/git/foo.git"), None);
        assert_eq!(remote("./foo"), None);
        assert_eq!(remote("file:///srv/git/foo.git"), None);
        assert_eq!(remote(""), None);
    }
}
