//! The backups directory row of the settings tab (ADR 0091): the check of a directory typed
//! for it, and the save. The worker runs it, since it touches the disk.

use std::path::PathBuf;

use nudo_core::config::expand_tilde;

use super::effect::EffectResult;
use crate::config_file;
use crate::error::{Error, Result};
use crate::tui::shared::settings::Setting;

/// The folder `raw` names, made and tried, or why it can't hold backups: it must be
/// absolute (after `~`) and UTF-8, be a folder or become one, and take a file written and
/// removed. `None` for an empty text, which goes back to the default.
pub fn check(raw: &str) -> Result<Option<PathBuf>> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    let path = expand_tilde(raw);
    if path.to_str().is_none() {
        return Err(Error::Config(fl!(
            "tui-settings-backup-dir-not-utf8",
            dir = raw
        )));
    }
    if !path.is_absolute() {
        return Err(Error::Config(fl!(
            "tui-settings-backup-dir-relative",
            dir = raw
        )));
    }
    if let Err(err) = std::fs::create_dir_all(&path) {
        return Err(Error::Config(fl!(
            "tui-settings-backup-dir-create",
            dir = raw,
            error = err.to_string()
        )));
    }
    let probe = path.join(format!(".nudo-write-test-{}", uuid::Uuid::now_v7()));
    let wrote = std::fs::write(&probe, b"").and_then(|()| std::fs::remove_file(&probe));
    if let Err(err) = wrote {
        let _ = std::fs::remove_file(&probe);
        return Err(Error::Config(fl!(
            "tui-settings-backup-dir-write",
            dir = raw,
            error = err.to_string()
        )));
    }
    Ok(Some(path))
}

/// Saves what was typed as `backup.dir` once [`check`] passes (an empty text unsets it).
/// The local nudod restarts later, once for every server setting saved close together.
pub fn save(raw: &str) -> Result<EffectResult> {
    let key = Setting::BackupDir.key();
    if check(raw)?.is_some() {
        config_file::set(key, raw.trim())?;
    } else {
        config_file::unset(key)?;
    }
    Ok(EffectResult {
        server_saved: true,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nudo-backup-dir-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn an_empty_text_goes_back_to_the_default() {
        assert_eq!(check("").unwrap(), None);
        assert_eq!(check("   ").unwrap(), None);
    }

    #[test]
    fn a_relative_path_is_refused() {
        let err = check("backups/here").unwrap_err();
        assert!(matches!(err, Error::Config(_)), "{err:?}");
        assert!(err.localized().contains("backups/here"));
    }

    #[test]
    fn a_file_where_the_folder_should_be_is_refused() {
        let dir = temp_dir();
        let file = dir.join("file");
        std::fs::write(&file, "x").unwrap();
        let err = check(file.to_str().unwrap()).unwrap_err();
        assert!(matches!(err, Error::Config(_)), "{err:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_without_write_permission_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir();
        let locked = dir.join("locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o500)).unwrap();
        // Root writes anywhere, so there is nothing to refuse then.
        let writable = std::fs::write(locked.join("probe"), b"").is_ok();
        let result = check(locked.to_str().unwrap());
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        if !writable {
            assert!(matches!(result, Err(Error::Config(_))), "{result:?}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_valid_folder_is_made_and_left_empty() {
        let dir = temp_dir();
        let nested = dir.join("a/b");
        assert_eq!(
            check(nested.to_str().unwrap()).unwrap(),
            Some(nested.clone())
        );
        assert!(nested.is_dir());
        assert_eq!(std::fs::read_dir(&nested).unwrap().count(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
