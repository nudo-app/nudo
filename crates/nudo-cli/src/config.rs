//! Where the server is and how to authenticate.
//!
//! Precedence: environment (`NUDO_SERVER`, `NUDO_TOKEN`) over the config file
//! (`$NUDO_CONFIG`, else `$XDG_CONFIG_HOME/nudo/config.toml`, else `~/.config/nudo/config.toml`).

use std::path::PathBuf;

use serde::Deserialize;

pub const DEFAULT_SERVER: &str = "http://127.0.0.1:7878";

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    server: Option<String>,
    token: Option<String>,
}

#[derive(Debug)]
pub struct Config {
    pub server: String,
    pub token: Option<String>,
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let file = match path() {
            Some(path) if path.exists() => {
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
                toml::from_str(&text).map_err(|e| format!("invalid {}: {e}", path.display()))?
            }
            _ => File::default(),
        };
        let env = |name| std::env::var(name).ok().filter(|v: &String| !v.is_empty());

        let server = env("NUDO_SERVER")
            .or(file.server)
            .unwrap_or_else(|| DEFAULT_SERVER.to_string());
        Ok(Config {
            server: server.trim_end_matches('/').to_string(),
            token: env("NUDO_TOKEN").or(file.token),
        })
    }
}

fn path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("NUDO_CONFIG") {
        return Some(path.into());
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("nudo/config.toml"))
}
