//! The settings of the settings tab that `nudod` reads (ADR 0093): what the config and the
//! environment say about each, and the restart of the local nudod that makes it read them
//! again. `Config::effective` knows nothing of the environment for these keys, so it is
//! read here.

use nudo_core::config::Source;

use super::effect::{EffectResult, Feedback};
use crate::autostart;
use crate::client::Client;
use crate::client_settings::{self, Config};
use crate::config_file;
use crate::error::Result;
use crate::tui::shared::settings::{Entry, Setting};

/// What `setting` says here: the environment over the file over the default. A switch is
/// written `true` or `false` whatever the variable says, and a number or a folder that nothing
/// sets is the default of the key (empty for the folder: `backups/` next to the database).
pub fn entry(setting: Setting) -> Entry {
    let key = setting.key();
    let descriptor = nudo_core::config::key(key);
    let env = descriptor
        .and_then(|k| std::env::var(k.env).ok())
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty());
    if let Some(value) = env {
        let value = if setting == Setting::BackupEnabled {
            client_settings::flag(&value, key).map_or(value, |on| on.to_string())
        } else {
            value
        };
        return Entry {
            value,
            source: Source::Env,
        };
    }
    match config_file::get(key).ok().flatten() {
        Some(value) if !value.trim().is_empty() => Entry {
            value,
            source: Source::File,
        },
        _ => Entry {
            value: descriptor
                .and_then(|k| k.default)
                .unwrap_or_default()
                .to_owned(),
            source: Source::Default,
        },
    }
}

/// Restarts the local nudod so it reads the config file as it is now.
pub fn restart(client: &Client) -> Result<EffectResult> {
    let restart = Config::load()
        .and_then(|config| autostart::restart_local(&config, client))
        .map_err(|err| err.with_hint(fl!("tui-settings-backup-not-applied")))?;
    Ok(EffectResult {
        feedback: Some(Feedback::ServerRestarted(restart)),
        ..Default::default()
    })
}
