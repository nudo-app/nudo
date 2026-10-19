//! Client settings: where the server is and how to authenticate.
//!
//! Precedence: environment (`NUDO_SERVER`, `NUDO_TOKEN`, `NUDO_AUTOSTART`) over the
//! config file shared with nudod (see [`nudo_core::config`]).

use nudo_core::config;

pub const DEFAULT_SERVER: &str = "http://127.0.0.1:7878";

/// Where a client setting's value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Env,
    File,
    Default,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Env => "env",
            Source::File => "file",
            Source::Default => "default",
        }
    }
}

#[derive(Debug)]
pub struct Config {
    pub server: String,
    pub token: Option<String>,
    /// Start a local nudod when the server is on this machine and down (`NUDO_AUTOSTART=0` disables).
    pub autostart: bool,
    /// Where `server`, `token` and `autostart` came from, in that order.
    sources: [Source; 3],
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let file = config::load().map_err(|e| e.to_string())?;
        let env = |name| std::env::var(name).ok().filter(|v: &String| !v.is_empty());
        let source = |env_set: bool, file_set: bool| match (env_set, file_set) {
            (true, _) => Source::Env,
            (false, true) => Source::File,
            (false, false) => Source::Default,
        };

        let server_env = env("NUDO_SERVER");
        let token_env = env("NUDO_TOKEN");
        let autostart_env = env("NUDO_AUTOSTART");
        let sources = [
            source(server_env.is_some(), file.server.is_some()),
            source(token_env.is_some(), file.token.is_some()),
            source(autostart_env.is_some(), file.autostart.is_some()),
        ];
        let server = server_env
            .or(file.server)
            .unwrap_or_else(|| DEFAULT_SERVER.to_string());
        Ok(Config {
            server: server.trim_end_matches('/').to_string(),
            token: token_env.or(file.token),
            autostart: match autostart_env {
                Some(v) => !matches!(v.as_str(), "0" | "false" | "no"),
                None => file.autostart.unwrap_or(true),
            },
            sources,
        })
    }

    /// The value nudo actually uses for a client key, and where it came from;
    /// `None` for keys only nudod reads.
    pub fn effective(&self, key: &str) -> Option<(Option<String>, Source)> {
        match key {
            "server" => Some((Some(self.server.clone()), self.sources[0])),
            "token" => Some((self.token.clone(), self.sources[1])),
            "autostart" => Some((Some(self.autostart.to_string()), self.sources[2])),
            _ => None,
        }
    }
}
