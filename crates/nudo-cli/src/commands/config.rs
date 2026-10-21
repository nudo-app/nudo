use serde_json::json;

use crate::autostart;
use crate::cli::ConfigAction;
use crate::client::Client;
use crate::config::{Config, Source};
use crate::failure::Result;
use crate::settings;

/// Not a `Ctx` method: settings must be readable and fixable even when the server
/// cannot start (e.g. because of a bad setting).
pub(crate) fn run(
    action: Option<ConfigAction>,
    config: &Config,
    client: &Client,
    json: bool,
) -> Result<()> {
    let changed_key = match action {
        None => {
            let (path, content) = settings::show()?;
            if json {
                println!("{}", json!({ "path": path, "content": content }));
            } else if content.trim().is_empty() {
                println!("{} is empty or missing. Keys:", path.display());
                println!("{}", settings::key_list());
            } else {
                println!("# {}\n{}", path.display(), content.trim_end());
            }
            return Ok(());
        }
        Some(ConfigAction::Get { key }) => {
            let (value, source) = config.effective(&key, settings::get(&key)?);
            if json {
                println!(
                    "{}",
                    json!({ "key": key, "value": value, "source": source.as_str() })
                );
            } else {
                match (value, source) {
                    // Only backup.dir: its default is computed by nudod.
                    (None, Source::Default) if settings::is_server_key(&key) => {
                        println!("(not set; nudod uses backups/ next to its database)")
                    }
                    (None, _) => println!("(not set)"),
                    (Some(value), Source::Env) => {
                        let env = nudo_core::config::key(&key).map_or("environment", |k| k.env);
                        println!("{value} (from {env})")
                    }
                    (Some(value), Source::Default) => println!("{value} (default)"),
                    (Some(value), Source::File) => println!("{value}"),
                }
            }
            return Ok(());
        }
        Some(ConfigAction::Set { key, value }) => {
            settings::set(&key, &value)?;
            key
        }
        Some(ConfigAction::Unset { key }) => {
            settings::unset(&key)?;
            key
        }
    };

    let mut note = None;
    if settings::is_server_key(&changed_key) {
        if autostart::is_local(config.server()) {
            // Restart a running local server so it reads the new setting.
            let was_running = autostart::stop_server(config, client)?;
            if was_running {
                autostart::ensure_server(config, client)?;
                note = Some("Restarted the local nudod to apply it.".to_string());
            }
        } else {
            note = Some(format!(
                "Note: {changed_key} is read by nudod, which runs at {}; set it there.",
                config.server()
            ));
        }
    }
    if json {
        println!("{}", json!({ "key": changed_key, "note": note }));
    } else {
        println!("Saved {changed_key}.");
        if let Some(note) = note {
            println!("{note}");
        }
    }
    Ok(())
}
