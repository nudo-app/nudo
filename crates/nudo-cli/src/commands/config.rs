use serde_json::json;

use crate::autostart;
use crate::cli::ConfigAction;
use crate::client::Client;
use crate::config::{Config, Source};
use crate::failure::{Failure, Result};
use crate::settings;

/// Not a `Ctx` method: settings must be readable and fixable even when the server
/// cannot start (e.g. because of a bad setting).
pub(crate) fn run(
    action: Option<ConfigAction>,
    config: &Config,
    client: &Client,
    json: bool,
) -> Result<()> {
    let fail = |e: String| Failure::new("config", e);
    let changed_key = match action {
        None => {
            let (path, content) = settings::show().map_err(fail)?;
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
            // Client keys report what nudo uses, which may come from the environment
            // or a default rather than the file.
            let file_value = settings::get(&key).map_err(fail)?;
            let (value, source) = match config.effective(&key) {
                Some((value, source)) => (value, Some(source)),
                None => (file_value, None),
            };
            if json {
                let source = source.map(Source::as_str);
                println!(
                    "{}",
                    json!({ "key": key, "value": value, "source": source })
                );
            } else {
                match (value, source) {
                    (None, _) => println!("(not set)"),
                    (Some(value), Some(Source::Env)) => {
                        let env = nudo_core::config::key(&key).map_or("environment", |k| k.env);
                        println!("{value} (from {env})")
                    }
                    (Some(value), Some(Source::Default)) => {
                        println!("{value} (default)")
                    }
                    (Some(value), _) => println!("{value}"),
                }
            }
            return Ok(());
        }
        Some(ConfigAction::Set { key, value }) => {
            settings::set(&key, &value).map_err(fail)?;
            key
        }
        Some(ConfigAction::Unset { key }) => {
            settings::unset(&key).map_err(fail)?;
            key
        }
    };

    let mut note = None;
    if settings::is_server_key(&changed_key) {
        if autostart::is_local(config.server()) {
            // Restart a running local server so it reads the new setting.
            let was_running = autostart::stop_server(config, client).map_err(fail)?;
            if was_running {
                autostart::ensure_server(config, client).map_err(fail)?;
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
