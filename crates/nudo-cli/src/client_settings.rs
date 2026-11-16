//! Client settings: where the server is and how to authenticate.
//!
//! Precedence: environment (`NUDO_SERVER`, `NUDO_TOKEN`, `NUDO_AUTOSTART`, `NUDO_LANG`,
//! `NUDO_TUI_ICONS`, `NUDO_TUI_THEME`, `NUDO_AUTHOR`) over the config file shared with nudod (see [`nudo_core::config`]).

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
    /// Name of the TUI's theme (ADR 0045).
    tui_theme: Setting<String>,
    /// The name comments are written under, before the system user's name (ADR 0040).
    author: Setting<Option<String>>,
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
        Ok(Self {
            server,
            token: resolve_opt(env("token"), file.token),
            autostart: resolve(flag("autostart"), file.autostart, config::DEFAULT_AUTOSTART),
            lang: resolve_opt(env("lang"), file.lang),
            tui_icons: resolve(flag("tui.icons"), file.tui.icons, config::DEFAULT_TUI_ICONS),
            tui_theme: resolve(
                env("tui.theme"),
                file.tui.theme,
                config::DEFAULT_TUI_THEME.to_string(),
            ),
            author: author_setting(env("author"), file.author),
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

    /// The name of the theme the TUI is drawn with.
    pub fn tui_theme(&self) -> &str {
        &self.tui_theme.value
    }

    /// Where [`Config::tui_theme`] came from.
    pub fn tui_theme_source(&self) -> Source {
        self.tui_theme.source
    }

    /// The `NUDO_AUTHOR` or `author` setting, if there is one.
    pub fn author(&self) -> Option<&str> {
        self.author.value.as_deref()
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
            "author" => (self.author.value.clone(), self.author.source),
            "tui.icons" => (
                Some(self.tui_icons.value.to_string()),
                self.tui_icons.source,
            ),
            "tui.theme" => (Some(self.tui_theme.value.clone()), self.tui_theme.source),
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

/// The author setting: a blank `NUDO_AUTHOR` counts as unset, so the file's `author`
/// still applies (ADR 0040).
fn author_setting(env: Option<String>, file: Option<String>) -> Setting<Option<String>> {
    resolve_opt(env.filter(|v| !v.trim().is_empty()), file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_author_in_the_environment_leaves_the_files_one_in_use() {
        let from_file = |env: &str| author_setting(Some(env.into()), Some("From file".into()));
        for blank in ["", "  ", "\t"] {
            let setting = from_file(blank);
            assert_eq!(setting.value.as_deref(), Some("From file"), "{blank:?}");
            assert_eq!(setting.source, Source::File);
        }
        let setting = from_file("From env");
        assert_eq!(setting.value.as_deref(), Some("From env"));
        assert_eq!(setting.source, Source::Env);
    }

    fn config() -> Config {
        Config {
            server: resolve(None, None, config::DEFAULT_SERVER.to_string()),
            token: resolve_opt(None, None),
            autostart: resolve(None, None, config::DEFAULT_AUTOSTART),
            lang: resolve_opt(None, None),
            tui_icons: resolve(None, None, config::DEFAULT_TUI_ICONS),
            tui_theme: resolve(None, None, config::DEFAULT_TUI_THEME.to_string()),
            author: resolve_opt(None, None),
        }
    }

    #[test]
    fn the_theme_is_reported_with_its_source() {
        // The precedence itself is checked end to end by `tests/cli.rs`.
        assert_eq!(
            config().effective("tui.theme", None),
            (Some("default".to_string()), Source::Default)
        );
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
