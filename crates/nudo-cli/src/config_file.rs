//! `nudo config`: read and change the config file without editing it by hand.
//! Comments and formatting already in the file are preserved.

use std::path::{Path, PathBuf};

use nudo_core::config::{self, KEYS, Kind, Owner};
use toml_edit::{DocumentMut, Item, Table, TableLike, value};

use crate::error::{Error, Result};

mod remotes;

pub use remotes::{add_unpaired, remove_remote, save_remote, set_local_server, use_local};

pub fn path() -> Result<PathBuf> {
    config::path().ok_or_else(|| config_err(fl!("cli-config-no-location")))
}

fn config_err(message: impl Into<String>) -> Error {
    Error::Config(message.into())
}

/// The keys `nudo config` accepts, for help and error messages.
pub fn key_list() -> String {
    KEYS.iter()
        .map(|key| format!("  {:<16} {}", key.name, key.help))
        .collect::<Vec<_>>()
        .join("\n")
}

fn kind(key: &str) -> Result<Kind> {
    // The remote servers are a list of tables, not a key (ADR 0124).
    if key == "remote" || key.starts_with("remote.") {
        return Err(config_err(fl!("cli-config-remote-is-a-list")));
    }
    config::key(key)
        .map(|k| k.kind)
        .ok_or_else(|| config_err(fl!("cli-config-unknown-key", key = key, keys = key_list())))
}

/// The text of the file at `path`; a missing file is an empty one.
fn read_text(path: &Path) -> Result<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(config_err(fl!(
            "cli-config-cannot-read",
            path = path.display().to_string(),
            reason = e.to_string()
        ))),
    }
}

fn read(path: &Path) -> Result<DocumentMut> {
    let text = read_text(path)?;
    text.parse().map_err(|e: toml_edit::TomlError| {
        config_err(fl!(
            "cli-config-invalid-file",
            path = path.display().to_string(),
            reason = config::parse_error(&text, e.message(), e.span())
        ))
    })
}

/// Loads the config file with the CLI's own, translated, messages; a missing file or no
/// location for it is the default configuration.
pub(crate) fn load() -> Result<config::ConfigFile> {
    let Some(path) = config::path() else {
        return Ok(config::ConfigFile::default());
    };
    config::parse(&read_text(&path)?).map_err(|e| {
        config_err(fl!(
            "cli-config-invalid-file",
            path = path.display().to_string(),
            reason = e.to_string()
        ))
    })
}

/// Where a write to `path` must land: the file a symlink points to, so that saving keeps
/// the link (a config linked from a dotfiles repo) instead of replacing it. A dangling
/// link is refused rather than replaced.
fn write_target(path: &Path) -> Result<PathBuf> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            std::fs::canonicalize(path).map_err(|e| cannot_write(path, &e))
        }
        _ => Ok(path.to_path_buf()),
    }
}

fn create_parent(path: &Path) -> Result<()> {
    let Some(dir) = path.parent() else {
        return Ok(());
    };
    std::fs::create_dir_all(dir).map_err(|e| {
        config_err(fl!(
            "cli-config-cannot-create",
            path = dir.display().to_string(),
            reason = e.to_string()
        ))
    })
}

/// Takes an exclusive lock on a sidecar file next to the config, held until the returned
/// handle is dropped, so concurrent read-modify-write cycles run one after the other.
fn lock(path: &Path) -> Result<std::fs::File> {
    let target = write_target(path)?;
    create_parent(&target)?;
    let mut name = std::ffi::OsString::from(".");
    name.push(target.file_name().unwrap_or_default());
    name.push(".lock");
    let lock_path = target.with_file_name(name);
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|e| cannot_write(&lock_path, &e))?;
    file.lock().map_err(|e| cannot_write(&lock_path, &e))?;
    Ok(file)
}

/// Writes atomically (temporary file, `fsync`, rename), through a symlink, after checking
/// the result is a valid config. Callers hold [`lock`] so saves do not overlap.
fn write(path: &Path, doc: &DocumentMut) -> Result<()> {
    let text = doc.to_string();
    config::parse(&text)
        .map_err(|e| config_err(fl!("cli-config-invalid-result", reason = e.to_string())))?;
    let target = write_target(path)?;
    create_parent(&target)?;
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let tmp = target.with_file_name(name);
    // Only a leftover of this same process id can be there.
    let _ = std::fs::remove_file(&tmp);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    // The file may hold the server token: readable by its owner only.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&tmp).map_err(|e| cannot_write(&tmp, &e))?;
    let saved =
        std::io::Write::write_all(&mut file, text.as_bytes()).and_then(|()| file.sync_all());
    if let Err(e) = saved {
        // The half-written file may hold the token: it must not be left behind.
        drop(file);
        return Err(discard(&tmp, cannot_write(&tmp, &e)));
    }
    drop(file);
    std::fs::rename(&tmp, &target).map_err(|e| discard(&tmp, cannot_write(&target, &e)))?;
    #[cfg(unix)]
    sync_dir(&target);
    Ok(())
}

/// The directory a file name lives in; `.` for a bare name.
#[cfg(unix)]
fn dir_of(file: &Path) -> &Path {
    file.parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

/// Flushes the directory entry of a renamed file, so that a power cut right after a save
/// does not bring the old file back. Best-effort: the file is already in place, and some
/// file systems refuse to sync a directory (`EINVAL`).
#[cfg(unix)]
fn sync_dir(file: &Path) {
    if let Ok(dir) = std::fs::File::open(dir_of(file)) {
        let _ = dir.sync_all();
    }
}

fn cannot_write(path: &Path, reason: &std::io::Error) -> Error {
    config_err(fl!(
        "cli-config-cannot-write",
        path = path.display().to_string(),
        reason = reason.to_string()
    ))
}

/// Removes the temporary file after a failed save, since it may hold the token.
/// If it cannot be removed either, the returned error says so, so the user can delete it.
fn discard(tmp: &Path, error: Error) -> Error {
    match std::fs::remove_file(tmp) {
        Ok(()) => error,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => error,
        Err(e) => config_err(fl!(
            "cli-config-tmp-left",
            message = error.to_string(),
            path = tmp.display().to_string(),
            reason = e.to_string()
        )),
    }
}

/// `server` → (None, "server"); `backup.dir` → (Some("backup"), "dir").
fn split(key: &str) -> (Option<&str>, &str) {
    match key.split_once('.') {
        Some((table, name)) => (Some(table), name),
        None => (None, key),
    }
}

pub fn get(key: &str) -> Result<Option<String>> {
    kind(key)?;
    let doc = read(&path()?)?;
    let item = match split(key) {
        (Some(table), name) => doc.get(table).and_then(|t| t.get(name)),
        (None, name) => doc.get(name),
    };
    Ok(item.and_then(Item::as_value).map(|v| match v.as_str() {
        Some(s) => s.to_string(),
        None => v.to_string().trim().to_string(),
    }))
}

pub fn set(key: &str, raw: &str) -> Result<()> {
    set_many(&[(key, raw)])
}

/// Sets several keys in one read-modify-write of the file: either all of them are saved
/// or, if a value is refused or the file cannot be written, none is.
pub fn set_many(pairs: &[(&str, &str)]) -> Result<()> {
    let items = pairs
        .iter()
        .map(|(key, raw)| Ok((*key, item_for(key, raw)?)))
        .collect::<Result<Vec<_>>>()?;
    let path = path()?;
    let _lock = lock(&path)?;
    let mut doc = read(&path)?;
    for (key, item) in items {
        put(&mut doc, key, item);
    }
    write(&path, &doc)
}

/// Stores `item` under `key`, keeping the section it goes in however the user wrote it
/// (a `[table]`, dotted keys or an inline table).
fn put(doc: &mut DocumentMut, key: &str, item: Item) {
    match split(key) {
        (Some(table), name) => {
            if !doc.get(table).is_some_and(Item::is_table_like) {
                doc.insert(table, Item::Table(Table::new()));
            }
            doc[table][name] = item;
        }
        (None, name) => doc[name] = item,
    }
}

/// The TOML value that `raw` is for `key`, or the error that says why it is not one.
fn item_for(key: &str, raw: &str) -> Result<Item> {
    Ok(match kind(key)? {
        Kind::Text if key == "tui.density" => {
            value(crate::client_settings::density(raw, key)?.as_str())
        }
        Kind::Text if key == "tui.background" => {
            value(crate::client_settings::background(raw, key)?.as_str())
        }
        Kind::Text if key == "server" => {
            // Only checked: the URL is normalized where it is read, not where it is saved.
            crate::client_settings::normalize_server_url(raw)?;
            value(raw)
        }
        Kind::Text => value(raw),
        Kind::Bool => value(crate::client_settings::flag(raw, key)?),
        Kind::Number => match raw.parse::<u32>() {
            Ok(n) => value(i64::from(n)),
            Err(_) => {
                return Err(config_err(fl!(
                    "cli-config-needs-number",
                    key = key,
                    value = raw
                )));
            }
        },
    })
}

/// Removes a key; returns whether it was there.
pub fn unset(key: &str) -> Result<bool> {
    kind(key)?;
    let path = path()?;
    let _lock = lock(&path)?;
    let mut doc = read(&path)?;
    let removed = match split(key) {
        (Some(table), name) => {
            let removed = doc
                .get_mut(table)
                .and_then(Item::as_table_like_mut)
                .and_then(|t| t.remove(name))
                .is_some();
            if doc
                .get(table)
                .and_then(Item::as_table_like)
                .is_some_and(TableLike::is_empty)
            {
                doc.remove(table);
            }
            removed
        }
        (None, name) => doc.remove(name).is_some(),
    };
    if removed {
        write(&path, &doc)?;
    }
    Ok(removed)
}

/// The file's path and contents, for `nudo config` with no arguments.
pub fn show() -> Result<(PathBuf, DocumentMut)> {
    let path = path()?;
    Ok((path.clone(), read(&path)?))
}

/// Whether `key` is read by nudod (and so needs the server restarted to apply).
pub fn is_server_key(key: &str) -> bool {
    config::key(key).is_some_and(|k| k.owner == Owner::Server)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreadable_file_error_names_the_path_not_the_token() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "\"token\" = \"secret\" x\n").unwrap();
        let message = read(&path).unwrap_err().to_string();
        assert!(message.contains("config.toml"), "{message}");
        assert!(message.contains("line 1"), "{message}");
        assert!(!message.contains("secret"), "{message}");
    }

    #[cfg(unix)]
    #[test]
    fn the_directory_of_a_bare_file_name_is_the_current_one() {
        assert_eq!(dir_of(Path::new("config.toml")), Path::new("."));
        assert_eq!(dir_of(Path::new("a/config.toml")), Path::new("a"));
    }

    /// A config path inside `dir`, with a directory where the file should be: the
    /// rename over it fails, as it does over a directory on every platform.
    fn blocked_config_path(dir: &Path) -> PathBuf {
        let path = dir.join("config.toml");
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("inside"), "x").unwrap();
        path
    }

    fn put_into(text: &str, key: &str, item: Item) -> DocumentMut {
        let mut doc: DocumentMut = text.parse().unwrap();
        put(&mut doc, key, item);
        config::parse(&doc.to_string()).unwrap();
        doc
    }

    #[test]
    fn setting_a_key_keeps_an_inline_table() {
        let doc = put_into(
            "tui = { theme = \"mono\", density = \"compact\" }\n",
            "tui.icons",
            value(true),
        );
        let text = doc.to_string();
        assert!(!text.contains("[tui]"), "{text}");
        assert_eq!(doc["tui"]["theme"].as_str(), Some("mono"));
        assert_eq!(doc["tui"]["density"].as_str(), Some("compact"));
        assert_eq!(doc["tui"]["icons"].as_bool(), Some(true));
    }

    #[test]
    fn setting_a_key_keeps_dotted_keys() {
        let doc = put_into("tui.theme = \"mono\"\n", "tui.icons", value(true));
        assert_eq!(doc["tui"]["theme"].as_str(), Some("mono"));
        assert_eq!(doc["tui"]["icons"].as_bool(), Some(true));
    }

    #[test]
    fn setting_a_key_creates_its_table() {
        let doc = put_into("", "tui.icons", value(true));
        assert_eq!(doc.to_string(), "[tui]\nicons = true\n");
    }

    #[test]
    fn the_remote_servers_are_not_a_key() {
        for key in ["remote", "remote.url", "remote.0.token"] {
            let error = kind(key).unwrap_err();
            assert_eq!(error.code(), "config", "{key}");
            assert!(error.to_string().contains("nudo login"), "{error}");
        }
        assert!(kind("remote_server").is_ok());
    }

    #[test]
    fn item_for_refuses_a_server_url_with_a_query() {
        let error = item_for("server", "https://h/x?y").unwrap_err();
        assert_eq!(error.code(), "config");
    }

    #[test]
    fn item_for_keeps_a_server_url_as_written() {
        let item = item_for("server", "https://h/nudo/").unwrap();
        assert_eq!(item.as_str(), Some("https://h/nudo/"));
    }

    #[test]
    fn a_failed_rename_removes_the_temporary_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = blocked_config_path(dir.path());
        let mut doc = DocumentMut::new();
        doc["lang"] = value("en");
        let error = write(&path, &doc).unwrap_err();
        assert_eq!(error.code(), "config");
        let leftovers = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "tmp"))
            .count();
        assert_eq!(leftovers, 0);
    }

    #[cfg(unix)]
    #[test]
    fn writing_through_a_symlink_keeps_the_link() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::create_dir(dir.path().join("dotfiles")).unwrap();
        let real = dir.path().join("dotfiles/config.toml");
        std::fs::write(&real, "").unwrap();
        let link = dir.path().join("config.toml");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let mut doc = DocumentMut::new();
        doc["lang"] = value("en");
        write(&link, &doc).unwrap();
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "lang = \"en\"\n");
    }

    #[cfg(unix)]
    #[test]
    fn a_dangling_symlink_is_not_replaced() {
        let dir = tempfile::TempDir::new().unwrap();
        let link = dir.path().join("config.toml");
        std::os::unix::fs::symlink(dir.path().join("missing.toml"), &link).unwrap();
        let mut doc = DocumentMut::new();
        doc["lang"] = value("en");
        assert_eq!(write(&link, &doc).unwrap_err().code(), "config");
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
    }

    #[test]
    fn a_temporary_file_that_cannot_be_removed_is_reported() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = blocked_config_path(dir.path());
        let error = discard(&path, Error::Config("boom".into()));
        let message = error.to_string();
        assert_eq!(error.code(), "config");
        assert!(message.starts_with("boom"), "{message}");
        assert!(message.contains(&path.display().to_string()), "{message}");
    }

    #[test]
    fn a_missing_temporary_file_keeps_the_error() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("config.toml.tmp");
        let error = discard(&path, Error::Config("boom".into()));
        assert_eq!(error.to_string(), "boom");
    }
}
