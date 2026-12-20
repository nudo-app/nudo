use std::io::Write;
use std::path::PathBuf;

use serde::Serialize;

use crate::autostart::{self, Applied};
use crate::cli::{ConfigAction, ConfigArgs};
use crate::client::Client;
use crate::client_settings::Config;
use crate::config_file;
use crate::error::{Error, Result};
use crate::output::{self, JsonLayout, JsonOutput};

/// `nudo config`: the config file as it is.
#[derive(Serialize)]
pub(crate) struct ConfigFile {
    pub(crate) content: String,
    pub(crate) path: PathBuf,
    /// Keys of the file this version ignores, e.g. written by a newer `nudo`.
    pub(crate) unknown_keys: Vec<String>,
}

/// `nudo config get`: a key's value in use and where it comes from.
#[derive(Serialize)]
pub(crate) struct ConfigValue<'a> {
    pub(crate) key: &'a str,
    /// `env`, `file` or `default`.
    pub(crate) source: &'static str,
    pub(crate) value: Option<String>,
}

/// `nudo config set` and `unset`: the key changed, and what that means for the server.
#[derive(Serialize)]
pub(crate) struct ConfigChanged<'a> {
    pub(crate) key: &'a str,
    pub(crate) note: Option<String>,
}

impl JsonOutput for ConfigFile {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

impl JsonOutput for ConfigValue<'_> {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

impl JsonOutput for ConfigChanged<'_> {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

/// Not a `Ctx` method: settings must be readable and fixable even when the server
/// cannot start (e.g. because of a bad setting). See `run_unloaded` for a configuration
/// that does not load at all.
pub(crate) fn run(args: &ConfigArgs, config: &Config, client: &Client, json: bool) -> Result<()> {
    match &args.action {
        None => show_file(json),
        Some(ConfigAction::Get { key }) => get(key, config, json),
        Some(ConfigAction::Set { key, value }) => {
            config_file::set(key, value)?;
            saved(key, config, client, json)
        }
        Some(ConfigAction::Unset { key }) => {
            config_file::unset(key)?;
            saved(key, config, client, json)
        }
    }
}

/// `nudo config` when `Config::load` failed with `err`: the file can still be shown,
/// changed and unset, so a setting that does not load can be repaired. `get` needs a
/// loaded configuration and returns `err`; so does a change that leaves the file unloadable.
pub(crate) fn run_unloaded(args: &ConfigArgs, err: Error, json: bool) -> Result<()> {
    match &args.action {
        None => show_file(json),
        Some(ConfigAction::Get { .. }) => Err(err),
        Some(ConfigAction::Set { key, value }) => {
            config_file::set(key, value)?;
            saved_reloaded(key, json)
        }
        Some(ConfigAction::Unset { key }) => {
            config_file::unset(key)?;
            saved_reloaded(key, json)
        }
    }
}

/// Reports `key` as saved once the configuration loads again; otherwise says what is
/// still wrong.
fn saved_reloaded(key: &str, json: bool) -> Result<()> {
    let config = Config::load()?;
    saved(key, &config, &Client::new(&config), json)
}

/// `nudo config`: the file as it is.
fn show_file(json: bool) -> Result<()> {
    let (path, content) = config_file::show()?;
    let unknown_keys = nudo_core::config::unknown_keys(&content);
    let content = mask_secrets(&content);
    let file = ConfigFile {
        content,
        path,
        unknown_keys,
    };
    output::emit(json, &file, || output::config_contents(&file))?;
    if !json && !file.unknown_keys.is_empty() {
        let note = fl!(
            "cli-config-unknown-keys-ignored",
            keys = file.unknown_keys.join(", ")
        );
        let _ = writeln!(std::io::stderr().lock(), "{note}");
    }
    Ok(())
}

/// What replaces a token in `nudo config`; `nudo config get` still shows the real one.
const MASK: &str = "••••";

/// `content` with every `token` value shown as [`MASK`], comments and layout kept. A
/// file that is not valid TOML is masked line by line, so it never leaks either.
pub(crate) fn mask_secrets(content: &str) -> String {
    let Ok(mut doc) = content.parse::<toml_edit::DocumentMut>() else {
        return mask_lines(content);
    };
    mask_table(doc.as_table_mut());
    doc.to_string()
}

fn mask_table(table: &mut toml_edit::Table) {
    for (key, item) in table.iter_mut() {
        if key == "token" {
            mask_item(item);
        } else {
            mask_nested(item);
        }
    }
}

fn mask_nested(item: &mut toml_edit::Item) {
    match item {
        toml_edit::Item::Table(table) => mask_table(table),
        toml_edit::Item::ArrayOfTables(tables) => tables.iter_mut().for_each(mask_table),
        toml_edit::Item::Value(value) => mask_value(value),
        toml_edit::Item::None => {}
    }
}

fn mask_value(value: &mut toml_edit::Value) {
    match value {
        toml_edit::Value::InlineTable(table) => {
            for (key, inner) in table.iter_mut() {
                if key == "token" {
                    replace_value(inner);
                } else {
                    mask_value(inner);
                }
            }
        }
        toml_edit::Value::Array(array) => array.iter_mut().for_each(mask_value),
        _ => {}
    }
}

fn mask_item(item: &mut toml_edit::Item) {
    if let toml_edit::Item::Value(value) = item {
        replace_value(value);
    }
}

fn replace_value(value: &mut toml_edit::Value) {
    let decor = value.decor().clone();
    *value = toml_edit::Value::from(MASK);
    *value.decor_mut() = decor;
}

fn mask_lines(content: &str) -> String {
    let masked: Vec<String> = content
        .lines()
        .map(|line| match line.split_once('=') {
            Some((key, _)) if key.trim() == "token" => format!("{key}= \"{MASK}\""),
            _ => line.to_string(),
        })
        .collect();
    let mut out = masked.join("\n");
    if content.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// `nudo config get`: the value of `key` in use, and where it comes from.
fn get(key: &str, config: &Config, json: bool) -> Result<()> {
    let (value, source) = config.effective(key, config_file::get(key)?);
    let shown = ConfigValue {
        key,
        source: source.as_str(),
        value,
    };
    output::emit(json, &shown, || {
        output::config_value(key, shown.value.as_deref(), source)
    })
}

/// Tells that `key` was saved in the file, once the server that reads it, if any, has it.
fn saved(key: &str, config: &Config, client: &Client, json: bool) -> Result<()> {
    let changed = ConfigChanged {
        key,
        note: restart_note(key, config, client)
            .map_err(|err| err.with_hint(fl!("cli-config-saved-not-applied", key = key)))?,
    };
    output::emit(json, &changed, || {
        output::config_changed(key, changed.note.as_deref())
    })
}

/// What a new value of `key` takes on the server, said in a note: none for a key only
/// nudo reads; a running local nudod is restarted so it reads the new value, unless
/// autostart is off, when it is left running and the note asks for the restart; a remote
/// one has to be set where it runs.
fn restart_note(key: &str, config: &Config, client: &Client) -> Result<Option<String>> {
    if !config_file::is_server_key(key) {
        return Ok(None);
    }
    if !autostart::is_local(config.server()) {
        let server = config.server();
        return Ok(Some(fl!(
            "cli-config-note-remote",
            key = key,
            server = server
        )));
    }
    Ok(match autostart::restart_local(config, client)? {
        Applied::Restarted => Some(fl!("cli-config-restarted")),
        Applied::RestartYourself => Some(fl!("cli-config-note-restart-yourself", key = key)),
        Applied::NotRunning => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_masked_at_the_top_and_in_remote_entries() {
        let content = "# my file\nserver = \"http://x\"\ntoken = \"secret-1\" # loose\n\n[[remote]]\nurl = \"https://a\"\ntoken = \"secret-2\"\n\n[[remote]]\nurl = \"https://b\"\n";
        let masked = mask_secrets(content);
        assert_eq!(
            masked,
            "# my file\nserver = \"http://x\"\ntoken = \"••••\" # loose\n\n[[remote]]\nurl = \"https://a\"\ntoken = \"••••\"\n\n[[remote]]\nurl = \"https://b\"\n"
        );
        assert!(!masked.contains("secret"));
    }

    #[test]
    fn tokens_in_inline_tables_are_masked() {
        let masked = mask_secrets("remote = [{ url = \"u\", token = \"secret\" }]\n");
        assert!(!masked.contains("secret"), "{masked}");
        assert!(masked.contains("••••"));
    }

    #[test]
    fn a_file_that_is_not_toml_is_masked_by_line() {
        let masked = mask_secrets("token = \"secret\"\nurl = = broken\n  token=secret2\n");
        assert!(!masked.contains("secret"), "{masked}");
        assert_eq!(masked.lines().count(), 3);
        assert!(masked.ends_with('\n'));
    }

    #[test]
    fn a_file_without_tokens_is_unchanged() {
        let content = "server = \"x\"\n[backup]\nkeep = 3\n";
        assert_eq!(mask_secrets(content), content);
    }
}
