//! Client settings: where the server is and how to authenticate.
//!
//! Precedence: environment (`NUDO_SERVER`, `NUDO_TOKEN`, `NUDO_AUTOSTART`, `NUDO_LANG`,
//! `NUDO_TUI_ICONS`) over the config file shared with nudod (see [`nudo_core::config`]).

use nudo_core::config::{self, Setting, resolve, resolve_opt};

use crate::error::{Error, Result};

pub use nudo_core::config::Source;

#[derive(Debug)]
pub struct Config {
    server: Setting<String>,
    token: Setting<Option<String>>,
    /// Start a local nudod when the server is on this machine and down (`NUDO_AUTOSTART=0` disables).
    autostart: Setting<bool>,
    /// Language of nudo's text; `None` means resolve it from the locale.
    lang: Setting<Option<String>>,
    /// Show Nerd Font icons in the TUI.
    tui_icons: Setting<bool>,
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
        let flag = |name| env(name).map(|v| !matches!(v.as_str(), "0" | "false" | "no"));
        Ok(Config {
            server,
            token: resolve_opt(env("token"), file.token),
            autostart: resolve(flag("autostart"), file.autostart, config::DEFAULT_AUTOSTART),
            lang: resolve_opt(env("lang"), file.lang),
            tui_icons: resolve(flag("tui.icons"), file.tui.icons, config::DEFAULT_TUI_ICONS),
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

    pub fn lang(&self) -> Option<&str> {
        self.lang.value.as_deref()
    }

    pub fn tui_icons(&self) -> bool {
        self.tui_icons.value
    }

    /// The value in use for `key`, and where it came from. Client keys report what
    /// nudo uses; nudod's keys report `file_value` (the file as the user wrote it)
    /// or nudod's default, which its own flags or environment may override.
    pub fn effective(&self, key: &str, file_value: Option<String>) -> (Option<String>, Source) {
        match key {
            "server" => (Some(self.server.value.clone()), self.server.source),
            "token" => (self.token.value.clone(), self.token.source),
            "autostart" => (
                Some(self.autostart.value.to_string()),
                self.autostart.source,
            ),
            "lang" => (self.lang.value.clone(), self.lang.source),
            "tui.icons" => (
                Some(self.tui_icons.value.to_string()),
                self.tui_icons.source,
            ),
            _ => match file_value {
                Some(value) => (Some(value), Source::File),
                None => (
                    config::key(key).and_then(|k| k.default).map(str::to_string),
                    Source::Default,
                ),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config {
            server: resolve(None, None, config::DEFAULT_SERVER.to_string()),
            token: resolve_opt(None, None),
            autostart: resolve(None, None, config::DEFAULT_AUTOSTART),
            lang: resolve_opt(None, None),
            tui_icons: resolve(None, None, config::DEFAULT_TUI_ICONS),
        }
    }

    #[test]
    fn server_keys_report_the_file_over_nudods_default() {
        let config = config();
        assert_eq!(
            config.effective("backup.keep", Some("5".to_string())),
            (Some("5".to_string()), Source::File)
        );
        assert_eq!(
            config.effective("backup.keep", None),
            (Some("10".to_string()), Source::Default)
        );
        assert_eq!(
            config.effective("backup.dir", None),
            (None, Source::Default)
        );
    }
}
