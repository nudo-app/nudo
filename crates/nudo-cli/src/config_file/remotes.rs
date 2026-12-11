//! The `[[remote]]` list of the config file: the remote servers and their own tokens
//! (ADR 0124). Each function is one read-modify-write under the lock, like `set_many`.

use std::path::Path;

use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, value};

use super::{lock, path, read, write};
use crate::client_settings::normalize_server_url;
use crate::error::Result;

const SERVER: &str = "server";
const REMOTE_SERVER: &str = "remote_server";
const REMOTE: &str = "remote";

/// Adds the remote server `url` to the list, or updates its entry, and with `make_active`
/// makes it the `server`. A `None` token keeps the one the entry has. The older
/// `remote_server` is folded into the list in the same write.
pub fn save_remote(url: &str, token: Option<&str>, make_active: bool) -> Result<()> {
    save_remote_at(&path()?, url, token, make_active)
}

fn save_remote_at(path: &Path, url: &str, token: Option<&str>, make_active: bool) -> Result<()> {
    let url = normalize_server_url(url)?;
    let _lock = lock(path)?;
    let mut doc = read(path)?;
    fold_legacy(&mut doc)?;
    let entries = entries_mut(&mut doc);
    match find(entries, &url) {
        Some(index) => {
            if let Some(token) = token {
                entries.get_mut(index).expect("found")["token"] = value(token);
            }
        }
        None => {
            let mut entry = Table::new();
            entry["url"] = value(url.as_str());
            if let Some(token) = token {
                entry["token"] = value(token);
            }
            entries.push(entry);
        }
    }
    if make_active {
        doc[SERVER] = value(url.as_str());
    }
    write(path, &doc)
}

/// Adds the remote server `url` to the list without a token, and without making it the
/// `server`, unless the list has it already. Returns whether it was added.
pub fn add_unpaired(url: &str) -> Result<bool> {
    add_unpaired_at(&path()?, url)
}

fn add_unpaired_at(path: &Path, url: &str) -> Result<bool> {
    let url = normalize_server_url(url)?;
    let _lock = lock(path)?;
    let mut doc = read(path)?;
    fold_legacy(&mut doc)?;
    let entries = entries_mut(&mut doc);
    if find(entries, &url).is_some() {
        return Ok(false);
    }
    let mut entry = Table::new();
    entry["url"] = value(url.as_str());
    entries.push(entry);
    write(path, &doc)?;
    Ok(true)
}

/// Removes the remote server `url` from the list, and `server` too if it is that one, which
/// makes the local nudod the server. Returns whether it was there. Only the config file
/// changes: the device stays paired on the server.
pub fn remove_remote(url: &str) -> Result<bool> {
    remove_remote_at(&path()?, url)
}

fn remove_remote_at(path: &Path, url: &str) -> Result<bool> {
    let url = normalize_server_url(url)?;
    let _lock = lock(path)?;
    let mut doc = read(path)?;
    fold_legacy(&mut doc)?;
    let entries = entries_mut(&mut doc);
    let Some(index) = find(entries, &url) else {
        return Ok(false);
    };
    entries.remove(index);
    if entries.is_empty() {
        doc.remove(REMOTE);
    }
    let active = doc.get(SERVER).and_then(Item::as_str);
    if active.is_some_and(|server| same(server, &url)) {
        doc.remove(SERVER);
    }
    write(path, &doc)?;
    Ok(true)
}

/// Makes the local nudod of the default address the server, keeping every remote one in
/// the list.
pub fn use_local() -> Result<()> {
    use_local_at(&path()?, None)
}

/// Makes the local nudod at `url` the server, keeping every remote one in the list.
pub fn set_local_server(url: &str) -> Result<()> {
    use_local_at(&path()?, Some(url))
}

fn use_local_at(path: &Path, url: Option<&str>) -> Result<()> {
    let _lock = lock(path)?;
    let mut doc = read(path)?;
    fold_legacy(&mut doc)?;
    match url {
        Some(url) => doc[SERVER] = value(url),
        None => {
            doc.remove(SERVER);
        }
    }
    write(path, &doc)
}

fn same(a: &str, b: &str) -> bool {
    a.trim_end_matches('/') == b.trim_end_matches('/')
}

/// The `[[remote]]` array of the document, created if there is none. A list written inline
/// (`remote = [{ url = "…" }]`) becomes a list of tables.
fn entries_mut(doc: &mut DocumentMut) -> &mut ArrayOfTables {
    let item = doc.remove(REMOTE).unwrap_or(Item::None);
    let array = match item.into_array_of_tables() {
        Ok(array) => array,
        Err(_) => ArrayOfTables::new(),
    };
    doc[REMOTE] = Item::ArrayOfTables(array);
    doc[REMOTE].as_array_of_tables_mut().expect("just set")
}

fn find(entries: &ArrayOfTables, url: &str) -> Option<usize> {
    entries.iter().position(|e| {
        e.get("url")
            .and_then(Item::as_str)
            .is_some_and(|u| same(u, url))
    })
}

/// Materializes the `remote_server` and a remote `server` of an older file as entries of
/// the list, and removes `remote_server`.
fn fold_legacy(doc: &mut DocumentMut) -> Result<()> {
    let legacy: Vec<String> = [REMOTE_SERVER, SERVER]
        .into_iter()
        .filter_map(|key| doc.get(key).and_then(Item::as_str))
        .filter(|url| !crate::autostart::is_local(url))
        .map(str::to_string)
        .collect();
    doc.remove(REMOTE_SERVER);
    if legacy.is_empty() {
        return Ok(());
    }
    let entries = entries_mut(doc);
    for url in legacy {
        let url = normalize_server_url(&url)?;
        if find(entries, &url).is_none() {
            let mut entry = Table::new();
            entry["url"] = value(url);
            entries.push(entry);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `body` on a config file holding `text`, then returns what the file holds.
    fn with_config(text: &str, body: impl FnOnce(&Path)) -> String {
        let dir = tempfile::TempDir::new().unwrap();
        let file = dir.path().join("config.toml");
        std::fs::write(&file, text).unwrap();
        body(&file);
        std::fs::read_to_string(&file).unwrap()
    }

    #[test]
    fn a_remote_added_unpaired_has_no_token_and_is_not_the_server() {
        let text = with_config("server = \"https://a\"\n", |f| {
            assert!(add_unpaired_at(f, "https://b/").unwrap());
            assert!(!add_unpaired_at(f, "https://b").unwrap());
            assert!(!add_unpaired_at(f, "https://a").unwrap());
        });
        let file = nudo_core::config::parse(&text).unwrap();
        assert_eq!(file.server.as_deref(), Some("https://a"));
        let urls: Vec<_> = file.remote.iter().map(|e| e.url.as_str()).collect();
        assert_eq!(urls, ["https://a", "https://b"]);
        assert_eq!(file.remote[1].token, None);
    }

    #[test]
    fn saving_a_remote_creates_its_entry_and_updates_it_without_repeating_it() {
        let text = with_config("# mine\nlang = \"es\"\n", |f| {
            save_remote_at(f, "https://a/", Some("one"), true).unwrap();
            save_remote_at(f, "https://a", Some("two"), true).unwrap();
            save_remote_at(f, "https://b", None, false).unwrap();
        });
        let file = nudo_core::config::parse(&text).unwrap();
        assert_eq!(file.server.as_deref(), Some("https://a"));
        let urls: Vec<_> = file.remote.iter().map(|e| e.url.as_str()).collect();
        assert_eq!(urls, ["https://a", "https://b"]);
        assert_eq!(file.remote[0].token.as_deref(), Some("two"));
        assert_eq!(file.remote[1].token, None);
        assert!(text.contains("# mine"), "{text}");
        assert!(file.token.is_none(), "{text}");
    }

    #[test]
    fn a_save_without_a_token_keeps_the_one_the_entry_has() {
        let text = with_config("[[remote]]\nurl = \"https://a\"\ntoken = \"keep\"\n", |f| {
            save_remote_at(f, "https://a", None, true).unwrap();
        });
        let file = nudo_core::config::parse(&text).unwrap();
        assert_eq!(file.remote.len(), 1);
        assert_eq!(file.remote[0].token.as_deref(), Some("keep"));
    }

    #[test]
    fn saving_keeps_an_inline_list() {
        let text = with_config("remote = [{ url = \"https://a\", token = \"t\" }]\n", |f| {
            save_remote_at(f, "https://b", Some("u"), false).unwrap();
        });
        let file = nudo_core::config::parse(&text).unwrap();
        assert_eq!(file.remote.len(), 2);
        assert_eq!(file.remote[0].token.as_deref(), Some("t"));
    }

    #[test]
    fn saving_folds_the_older_keys_into_the_list() {
        let text = with_config(
            "server = \"http://127.0.0.1:7878\"\nremote_server = \"https://old\"\n",
            |f| save_remote_at(f, "https://new", Some("t"), false).unwrap(),
        );
        let file = nudo_core::config::parse(&text).unwrap();
        assert!(file.remote_server.is_none(), "{text}");
        assert_eq!(file.server.as_deref(), Some("http://127.0.0.1:7878"));
        let urls: Vec<_> = file.remote.iter().map(|e| e.url.as_str()).collect();
        assert_eq!(urls, ["https://old", "https://new"]);
    }

    #[test]
    fn removing_the_active_remote_makes_the_local_nudod_the_server() {
        let text = with_config(
            "server = \"https://a\"\n[[remote]]\nurl = \"https://a\"\n[[remote]]\nurl = \"https://b\"\n",
            |f| {
                assert!(remove_remote_at(f, "https://a/").unwrap());
                assert!(!remove_remote_at(f, "https://a").unwrap());
            },
        );
        let file = nudo_core::config::parse(&text).unwrap();
        assert!(file.server.is_none(), "{text}");
        assert_eq!(file.remote.len(), 1);
        assert_eq!(file.remote[0].url, "https://b");
    }

    #[test]
    fn removing_another_remote_keeps_the_server_and_the_last_one_drops_the_list() {
        let text = with_config(
            "server = \"https://a\"\n[[remote]]\nurl = \"https://a\"\n[[remote]]\nurl = \"https://b\"\n",
            |f| {
                assert!(remove_remote_at(f, "https://b").unwrap());
            },
        );
        assert_eq!(
            nudo_core::config::parse(&text).unwrap().server.as_deref(),
            Some("https://a")
        );
        let text = with_config("[[remote]]\nurl = \"https://a\"\n", |f| {
            assert!(remove_remote_at(f, "https://a").unwrap());
        });
        assert!(!text.contains("remote"), "{text}");
    }

    #[test]
    fn a_local_server_at_another_address_keeps_the_remote_one() {
        let text = with_config("server = \"https://a\"\n", |f| {
            use_local_at(f, Some("http://127.0.0.1:9000")).unwrap();
        });
        let file = nudo_core::config::parse(&text).unwrap();
        assert_eq!(file.server.as_deref(), Some("http://127.0.0.1:9000"));
        assert_eq!(file.remote[0].url, "https://a");
    }

    #[test]
    fn going_local_folds_the_remote_server_and_keeps_the_remote() {
        let text = with_config(
            "server = \"https://a\"\nremote_server = \"https://a\"\n",
            |f| {
                use_local_at(f, None).unwrap();
            },
        );
        let file = nudo_core::config::parse(&text).unwrap();
        assert!(
            file.server.is_none() && file.remote_server.is_none(),
            "{text}"
        );
        assert_eq!(file.remote.len(), 1);
        assert_eq!(file.remote[0].url, "https://a");
    }
}
