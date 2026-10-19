//! `nudo config`: read and change the config file without editing it by hand.
//! Comments and formatting already in the file are preserved.

use std::path::{Path, PathBuf};

use nudo_core::config;
use toml_edit::{DocumentMut, Item, Table, value};

#[derive(Clone, Copy)]
enum Kind {
    Text,
    Bool,
    Number,
}

/// Every key `nudo config` knows, with its type and what it does.
const KEYS: &[(&str, Kind, &str)] = &[
    ("server", Kind::Text, "URL of nudod"),
    ("token", Kind::Text, "token sent to nudod"),
    ("autostart", Kind::Bool, "start a local nudod on demand"),
    ("backup.enabled", Kind::Bool, "take automatic snapshots"),
    ("backup.dir", Kind::Text, "folder for snapshots"),
    ("backup.keep", Kind::Number, "most recent snapshots to keep"),
    (
        "backup.days",
        Kind::Number,
        "also keep one snapshot a day for this many days",
    ),
    (
        "backup.delay",
        Kind::Number,
        "seconds without changes before a snapshot",
    ),
];

pub fn path() -> Result<PathBuf, String> {
    config::path()
        .ok_or_else(|| "cannot find the config file location; set HOME or NUDO_CONFIG".into())
}

/// The keys `nudo config` accepts, for help and error messages.
pub fn key_list() -> String {
    KEYS.iter()
        .map(|(key, _, help)| format!("  {key:<16} {help}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn kind(key: &str) -> Result<Kind, String> {
    KEYS.iter()
        .find(|(k, _, _)| *k == key)
        .map(|(_, kind, _)| *kind)
        .ok_or_else(|| format!("unknown key '{key}'. Known keys:\n{}", key_list()))
}

fn read(path: &Path) -> Result<DocumentMut, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    text.parse()
        .map_err(|e| format!("invalid {}: {e}", path.display()))
}

/// Writes atomically, after checking the result is a valid config.
fn write(path: &Path, doc: &DocumentMut) -> Result<(), String> {
    let text = doc.to_string();
    config::parse(&text).map_err(|e| format!("invalid result: {e}"))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let tmp = path.with_extension("toml.tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    // The file may hold the server token: readable by its owner only.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options
        .open(&tmp)
        .map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    std::io::Write::write_all(&mut file, text.as_bytes())
        .map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    drop(file);
    std::fs::rename(&tmp, path).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// `server` → (None, "server"); `backup.dir` → (Some("backup"), "dir").
fn split(key: &str) -> (Option<&str>, &str) {
    match key.split_once('.') {
        Some((table, name)) => (Some(table), name),
        None => (None, key),
    }
}

pub fn get(key: &str) -> Result<Option<String>, String> {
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

pub fn set(key: &str, raw: &str) -> Result<(), String> {
    let item = match kind(key)? {
        Kind::Text => value(raw),
        Kind::Bool => match raw.to_lowercase().as_str() {
            "true" | "yes" | "on" | "1" => value(true),
            "false" | "no" | "off" | "0" => value(false),
            _ => return Err(format!("'{key}' takes true or false, not '{raw}'")),
        },
        Kind::Number => match raw.parse::<u32>() {
            Ok(n) => value(i64::from(n)),
            Err(_) => return Err(format!("'{key}' takes a whole number, not '{raw}'")),
        },
    };
    let path = path()?;
    let mut doc = read(&path)?;
    match split(key) {
        (Some(table), name) => {
            if !doc.contains_table(table) {
                doc.insert(table, Item::Table(Table::new()));
            }
            doc[table][name] = item;
        }
        (None, name) => doc[name] = item,
    }
    write(&path, &doc)
}

/// Removes a key; returns whether it was there.
pub fn unset(key: &str) -> Result<bool, String> {
    kind(key)?;
    let path = path()?;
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
                .is_some_and(|t| t.is_empty())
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
pub fn show() -> Result<(PathBuf, String), String> {
    let path = path()?;
    Ok((path.clone(), read(&path)?.to_string()))
}

/// Whether `key` is read by nudod (and so needs the server restarted to apply).
pub fn is_server_key(key: &str) -> bool {
    key.starts_with("backup.")
}
