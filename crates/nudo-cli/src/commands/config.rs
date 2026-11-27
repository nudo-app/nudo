use std::io::Write;
use std::path::PathBuf;

use serde::Serialize;

use crate::autostart;
use crate::cli::{ConfigAction, ConfigArgs};
use crate::client::Client;
use crate::client_settings::Config;
use crate::config_file;
use crate::error::{Error, Result};
use crate::i18n;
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
    // No usable `lang` without a configuration.
    if !json {
        i18n::init(None);
    }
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
    if !config.autostart() {
        // Nothing would start it again: stopping it would leave the server down.
        return Ok(client
            .health()
            .is_ok()
            .then(|| fl!("cli-config-note-restart-yourself", key = key)));
    }
    let was_running = autostart::stop_server(config, client)?;
    if !was_running {
        return Ok(None);
    }
    autostart::ensure_server(config, client)?;
    Ok(Some(fl!("cli-config-restarted")))
}
