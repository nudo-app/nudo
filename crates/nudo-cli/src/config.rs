//! Client settings: where the server is and how to authenticate.
//!
//! Precedence: environment (`NUDO_SERVER`, `NUDO_TOKEN`, `NUDO_AUTOSTART`) over the
//! config file shared with nudod (see [`nudo_core::config`]).

use nudo_core::config;

pub const DEFAULT_SERVER: &str = "http://127.0.0.1:7878";

#[derive(Debug)]
pub struct Config {
    pub server: String,
    pub token: Option<String>,
    /// Start a local nudod when the server is on this machine and down (`NUDO_AUTOSTART=0` disables).
    pub autostart: bool,
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let file = config::load().map_err(|e| e.to_string())?;
        let env = |name| std::env::var(name).ok().filter(|v: &String| !v.is_empty());

        let server = env("NUDO_SERVER")
            .or(file.server)
            .unwrap_or_else(|| DEFAULT_SERVER.to_string());
        Ok(Config {
            server: server.trim_end_matches('/').to_string(),
            token: env("NUDO_TOKEN").or(file.token),
            autostart: match env("NUDO_AUTOSTART") {
                Some(v) => !matches!(v.as_str(), "0" | "false" | "no"),
                None => file.autostart.unwrap_or(true),
            },
        })
    }
}
