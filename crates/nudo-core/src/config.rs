//! The config file shared by `nudo` and `nudod`, and the standard locations.
//!
//! File: `$NUDO_CONFIG`, else `$XDG_CONFIG_HOME/nudo/config.toml`, else
//! `~/.config/nudo/config.toml`. Each program reads its own keys; environment
//! variables and command-line flags take precedence over the file.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{Error, Result};

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    /// Client: server URL.
    pub server: Option<String>,
    /// Client: bearer token sent to the server.
    pub token: Option<String>,
    /// Client: start a local server on demand.
    pub autostart: Option<bool>,
    /// Server: database snapshots.
    #[serde(default)]
    pub backup: BackupFile,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupFile {
    pub enabled: Option<bool>,
    /// Folder for snapshots; `~` is expanded.
    pub dir: Option<String>,
    /// How many of the most recent snapshots to keep.
    pub keep: Option<usize>,
    /// Also keep the newest snapshot of each of the last `days` days.
    pub days: Option<u32>,
    /// Seconds to wait after the last change before taking a snapshot.
    pub delay: Option<u64>,
}

/// Path of the config file (it may not exist).
pub fn path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("NUDO_CONFIG").filter(|p| !p.is_empty()) {
        return Some(path.into());
    }
    Some(xdg_dir("XDG_CONFIG_HOME", ".config")?.join("nudo/config.toml"))
}

/// Reads the config file; a missing file is an empty config.
pub fn load() -> Result<File> {
    let Some(path) = path() else {
        return Ok(File::default());
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(File::default()),
        Err(e) => {
            return Err(Error::Invalid(format!(
                "cannot read {}: {e}",
                path.display()
            )));
        }
    };
    parse(&text).map_err(|e| Error::Invalid(format!("invalid {}: {e}", path.display())))
}

/// Parses config text, rejecting unknown keys.
pub fn parse(text: &str) -> std::result::Result<File, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}

/// `$XDG_DATA_HOME/nudo`, usually `~/.local/share/nudo`.
pub fn data_dir() -> Option<PathBuf> {
    Some(xdg_dir("XDG_DATA_HOME", ".local/share")?.join("nudo"))
}

/// `$XDG_STATE_HOME/nudo`, usually `~/.local/state/nudo`.
pub fn state_dir() -> Option<PathBuf> {
    Some(xdg_dir("XDG_STATE_HOME", ".local/state")?.join("nudo"))
}

/// Expands a leading `~` to the home directory.
pub fn expand_tilde(path: &str) -> PathBuf {
    match (path.strip_prefix('~'), home()) {
        (Some(""), Some(home)) => home,
        (Some(rest), Some(home)) if rest.starts_with('/') => home.join(&rest[1..]),
        _ => PathBuf::from(path),
    }
}

/// Replaces the home directory with `~` for display. Also matches the home directory's
/// resolved path, since servers log canonical paths (e.g. `/private/var` on macOS).
pub fn tilde(path: &Path) -> String {
    let Some(home) = home() else {
        return path.display().to_string();
    };
    let homes = [Some(home.clone()), home.canonicalize().ok()];
    for home in homes.iter().flatten() {
        if let Ok(rest) = path.strip_prefix(home) {
            return match rest.as_os_str().is_empty() {
                true => "~".into(),
                false => format!("~/{}", rest.display()),
            };
        }
    }
    path.display().to_string()
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
}

fn xdg_dir(var: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(home()?.join(fallback)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_client_and_backup_keys() {
        let file: File = toml::from_str(
            r#"
            server = "http://127.0.0.1:7878"
            [backup]
            dir = "~/Dropbox/nudo"
            keep = 5
            "#,
        )
        .unwrap();
        assert_eq!(file.server.as_deref(), Some("http://127.0.0.1:7878"));
        assert_eq!(file.backup.dir.as_deref(), Some("~/Dropbox/nudo"));
        assert_eq!(file.backup.keep, Some(5));
    }

    #[test]
    fn rejects_typos() {
        assert!(toml::from_str::<File>("sever = \"x\"").is_err());
        assert!(toml::from_str::<File>("[backup]\ndri = \"x\"").is_err());
    }
}
