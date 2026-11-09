use std::path::PathBuf;

use serde::Serialize;

use crate::autostart;
use crate::cli::{ConfigAction, ConfigArgs};
use crate::client::Client;
use crate::client_settings::Config;
use crate::config_file;
use crate::error::Result;
use crate::output::{self, JsonLayout, JsonOutput};

/// `nudo config`: the config file as it is.
#[derive(Serialize)]
pub(crate) struct ConfigFile {
    pub(crate) content: String,
    pub(crate) path: PathBuf,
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
/// cannot start (e.g. because of a bad setting).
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

/// `nudo config`: the file as it is.
fn show_file(json: bool) -> Result<()> {
    let (path, content) = config_file::show()?;
    let file = ConfigFile { content, path };
    output::emit(json, &file, || output::config_contents(&file));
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
    });
    Ok(())
}

/// Tells that `key` was saved in the file, once the server that reads it, if any, has it.
fn saved(key: &str, config: &Config, client: &Client, json: bool) -> Result<()> {
    let changed = ConfigChanged {
        key,
        note: restart_note(key, config, client)?,
    };
    output::emit(json, &changed, || {
        output::config_changed(key, changed.note.as_deref())
    });
    Ok(())
}

/// What a new value of `key` takes on the server, said in a note: none for a key only
/// nudo reads; a running local nudod is restarted so it reads the new value; a remote one
/// has to be set where it runs.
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
    let was_running = autostart::stop_server(config, client)?;
    if !was_running {
        return Ok(None);
    }
    autostart::ensure_server(config, client)?;
    Ok(Some(fl!("cli-config-restarted")))
}
