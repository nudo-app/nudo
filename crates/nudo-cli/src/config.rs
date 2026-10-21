//! Client settings: where the server is and how to authenticate.
//!
//! Precedence: environment (`NUDO_SERVER`, `NUDO_TOKEN`, `NUDO_AUTOSTART`) over the
//! config file shared with nudod (see [`nudo_core::config`]).

use nudo_core::config::{self, Setting, resolve, resolve_opt};

use crate::error::{Error, Result};

pub use nudo_core::config::Source;

#[derive(Debug)]
pub struct Config {
    server: Setting<String>,
    token: Setting<Option<String>>,
    /// Start a local nudod when the server is on this machine and down (`NUDO_AUTOSTART=0` disables).
    autostart: Setting<bool>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let file = config::load().map_err(|e| Error::Config(e.to_string()))?;
        let env = |name| {
            let key = config::key(name).expect("known key");
            std::env::var(key.env)
                .ok()
                .filter(|v: &String| !v.is_empty())
        };

        let mut server = resolve(
            env("server"),
            file.server,
            config::DEFAULT_SERVER.to_string(),
        );
        server.value = server.value.trim_end_matches('/').to_string();
        let autostart_env = env("autostart").map(|v| !matches!(v.as_str(), "0" | "false" | "no"));
        Ok(Config {
            server,
            token: resolve_opt(env("token"), file.token),
            autostart: resolve(autostart_env, file.autostart, config::DEFAULT_AUTOSTART),
        })
    }

    pub fn server(&self) -> &str {
        &self.server.value
    }

    pub fn token(&self) -> Option<&str> {
        self.token.value.as_deref()
    }

    pub fn autostart(&self) -> bool {
        self.autostart.value
    }

    /// The value nudo actually uses for a client key, and where it came from;
    /// `None` for keys only nudod reads.
    pub fn effective(&self, key: &str) -> Option<(Option<String>, Source)> {
        match key {
            "server" => Some((Some(self.server.value.clone()), self.server.source)),
            "token" => Some((self.token.value.clone(), self.token.source)),
            "autostart" => Some((
                Some(self.autostart.value.to_string()),
                self.autostart.source,
            )),
            _ => None,
        }
    }
}
