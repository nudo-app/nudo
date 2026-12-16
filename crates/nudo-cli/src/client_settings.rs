//! Client settings: where the server is and how to authenticate.
//!
//! Precedence: environment (`NUDO_SERVER`, `NUDO_TOKEN`, `NUDO_AUTOSTART`, `NUDO_LANG`,
//! `NUDO_TUI_ICONS`, `NUDO_TUI_TOP_MARGIN`, `NUDO_TUI_THEME`, `NUDO_TUI_DENSITY`, `NUDO_AUTHOR`) over the config file shared with nudod (see [`nudo_core::config`]).
//!
//! The remote servers are the `[[remote]]` entries, plus the `remote_server` and a remote
//! `server` of older files, in that order and without repeats (ADR 0124). The token in use
//! for a server is `NUDO_TOKEN`, else its entry's token, else the loose `token`.

use std::ffi::OsString;

use nudo_core::config::{self, Background, Density, RemoteEntry, Setting, resolve, resolve_opt};

use crate::error::{Error, Result};

pub use nudo_core::config::Source;

#[derive(Debug)]
pub struct Config {
    server: Setting<String>,
    /// The remote server kept while `server` is a local one (ADR 0122), still read from
    /// older files.
    remote_server: Setting<Option<String>>,
    /// The remote servers with their own tokens, folded and without repeats (ADR 0124).
    remotes: Vec<RemoteEntry>,
    /// `NUDO_TOKEN`, else the loose `token`: what a server with no token of its own gets.
    token: Setting<Option<String>>,
    /// Start a local nudod when the server is on this machine and down (`NUDO_AUTOSTART=0` disables).
    autostart: Setting<bool>,
    /// Whether the TUI asks GitHub for the latest release (`NUDO_UPDATE_CHECK=0` disables).
    update_check: Setting<bool>,
    /// Language of nudo's text; `None` means resolve it from the locale.
    lang: Setting<Option<String>>,
    /// Show Nerd Font icons in the TUI.
    tui_icons: Setting<Option<bool>>,
    /// The default of `tui.icons` when nothing sets it (ADR 0109); a field so tests can fix it.
    detect_icons: fn() -> bool,
    /// Leave an empty row at the top of the TUI (ADR 0175).
    tui_top_margin: Setting<Option<bool>>,
    /// The default of `tui.top_margin` when nothing sets it; a field so tests can fix it.
    detect_top_margin: fn() -> bool,
    tui_key_hints: Setting<bool>,
    /// Name of the TUI's theme (ADR 0045).
    tui_theme: Setting<String>,
    /// Room between the rows of the TUI's list, as written: an unknown word in
    /// `NUDO_TUI_DENSITY` stops only the TUI, when it reads it.
    tui_density: Setting<String>,
    /// The background the TUI is drawn on, as written, like `tui_density`.
    tui_background: Setting<String>,
    /// The name comments are written under, before the system user's name (ADR 0040).
    author: Setting<Option<String>>,
}

/// The server URL as every request is built on it: without trailing slashes, so that a
/// server published under a path (`https://host/nudo/`) gets `https://host/nudo/pair`
/// and never `https://host/nudo//pair`. A query or a fragment cannot go before a route, so
/// they are refused. This is the only place that normalizes it (ADR 0051).
pub fn normalize_server_url(raw: &str) -> Result<String> {
    if raw.contains(['?', '#']) {
        return Err(Error::Config(fl!("cli-err-server-url", url = raw)));
    }
    Ok(raw.trim_end_matches('/').to_string())
}

/// `url` as it is compared with the others: normalized, or as written when it cannot be.
fn comparable(url: &str) -> String {
    normalize_server_url(url).unwrap_or_else(|_| url.trim_end_matches('/').to_string())
}

fn same_url_entry<'a>(remotes: &'a [RemoteEntry], url: &str) -> Option<&'a RemoteEntry> {
    let url = comparable(url);
    remotes.iter().find(|e| e.url == url)
}

/// The `[[remote]]` entries with their URLs normalized, the first of each URL winning,
/// followed by `remote_server` and `server` when they are remote and not there yet, with
/// no token of their own.
fn fold_remotes(
    entries: Vec<RemoteEntry>,
    remote_server: Option<&str>,
    server: Option<&str>,
) -> Result<Vec<RemoteEntry>> {
    let mut remotes: Vec<RemoteEntry> = Vec::new();
    let legacy = [remote_server, server]
        .into_iter()
        .flatten()
        .filter(|url| !crate::autostart::is_local(url))
        .map(|url| RemoteEntry {
            url: url.to_string(),
            token: None,
        });
    for mut entry in entries.into_iter().chain(legacy) {
        entry.url = normalize_server_url(&entry.url)?;
        if remotes.iter().all(|e| e.url != entry.url) {
            remotes.push(entry);
        }
    }
    Ok(remotes)
}

/// How a loopback host is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoopbackHost {
    /// A loopback IP address.
    Ip(std::net::IpAddr),
    /// Exactly `localhost` (any case).
    Localhost,
    /// `localhost.` or `*.localhost`: loopback for the resolver, but not for nudod's `Host`
    /// check without a token.
    LocalhostAlias,
}

/// The loopback host of `server` (a URL, with any scheme) and its port as written, if the
/// host is on this machine's loopback: `localhost`, or a loopback IP address, written with
/// or without brackets. Another device cannot reach it there.
pub(crate) fn loopback_host(server: &str) -> Option<(LoopbackHost, Option<&str>)> {
    let rest = server.split_once("://").map_or(server, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    // A bare IPv6 address has colons of its own, so it is tried before a port is cut off.
    if let Ok(ip) = authority.parse::<std::net::IpAddr>() {
        return ip.is_loopback().then_some((LoopbackHost::Ip(ip), None));
    }
    let (host, port) = match authority.strip_prefix('[') {
        Some(inside) => {
            let (host, after) = inside.split_once(']').unwrap_or((inside, ""));
            (host, after.strip_prefix(':'))
        }
        None => match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        },
    };
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return ip.is_loopback().then_some((LoopbackHost::Ip(ip), port));
    }
    if host.eq_ignore_ascii_case("localhost") {
        return Some((LoopbackHost::Localhost, port));
    }
    let lower = host.trim_end_matches('.').to_ascii_lowercase();
    (lower == "localhost" || lower.ends_with(".localhost"))
        .then_some((LoopbackHost::LocalhostAlias, port))
}

/// Whether `server` (a URL, with any scheme) is on this machine's loopback. See
/// [`loopback_host`].
pub fn is_loopback(server: &str) -> bool {
    loopback_host(server).is_some()
}

/// The default of `tui.top_margin` when nothing sets it, from `env`: on in Warp, which draws
/// a full-screen program right against its tab bar (ADR 0175). Inside tmux `TERM_PROGRAM` is
/// tmux's, and there is no margin; a host that keeps Warp's (zellij, screen) gets one.
pub fn top_margin_by_default(env: impl Fn(&str) -> Option<OsString>) -> bool {
    env("TERM_PROGRAM").as_deref() == Some("WarpTerminal".as_ref())
}

impl Config {
    pub fn load() -> Result<Self> {
        let file = crate::config_file::load()?;
        let env = |name| {
            let key = config::key(name).expect("known key");
            std::env::var(key.env)
                .ok()
                .filter(|v: &String| !v.is_empty())
        };

        let mut server = resolve(
            env("server"),
            file.server.clone(),
            config::DEFAULT_SERVER.to_string(),
        );
        server.value = normalize_server_url(&server.value)?;
        let flag = |name| {
            let key = config::key(name).expect("known key");
            env(name).map(|v| flag(&v, key.env)).transpose()
        };
        let remote_server = resolve_opt(env("remote_server"), file.remote_server.clone());
        let remotes = fold_remotes(
            file.remote,
            remote_server.value.as_deref(),
            file.server.as_deref(),
        )?;
        Ok(Self {
            server,
            remote_server,
            remotes,
            token: resolve_opt(env("token"), file.token),
            autostart: resolve(
                flag("autostart")?,
                file.autostart,
                config::DEFAULT_AUTOSTART,
            ),
            update_check: resolve(
                flag("update_check")?,
                file.update_check,
                config::DEFAULT_UPDATE_CHECK,
            ),
            lang: resolve_opt(env("lang"), file.lang),
            tui_icons: resolve_opt(flag("tui.icons")?, file.tui.icons),
            detect_icons: crate::terminal_font::icons_by_default_cached,
            tui_top_margin: resolve_opt(flag("tui.top_margin")?, file.tui.top_margin),
            detect_top_margin: || top_margin_by_default(|name| std::env::var_os(name)),
            tui_key_hints: resolve(
                flag("tui.key_hints")?,
                file.tui.key_hints,
                config::DEFAULT_TUI_KEY_HINTS,
            ),
            tui_theme: resolve(
                env("tui.theme"),
                file.tui.theme,
                config::DEFAULT_TUI_THEME.to_string(),
            ),
            tui_density: resolve(
                env("tui.density"),
                file.tui.density.map(|d| d.as_str().to_string()),
                config::DEFAULT_TUI_DENSITY.as_str().to_string(),
            ),
            tui_background: resolve(
                env("tui.background"),
                file.tui.background.map(|b| b.as_str().to_string()),
                config::DEFAULT_TUI_BACKGROUND.as_str().to_string(),
            ),
            author: author_setting(env("author"), file.author),
        })
    }

    pub fn server(&self) -> &str {
        &self.server.value
    }

    /// The token in use for the server.
    pub fn token(&self) -> Option<&str> {
        self.token_for(self.server())
    }

    /// The remote servers kept, each with the token of its own if it has one.
    pub fn remotes(&self) -> &[RemoteEntry] {
        &self.remotes
    }

    /// The token to send to `url`: `NUDO_TOKEN`, else the token of its `[[remote]]` entry,
    /// else the loose `token`.
    pub fn token_for(&self, url: &str) -> Option<&str> {
        self.token_in_use(url).0
    }

    fn token_in_use(&self, url: &str) -> (Option<&str>, Source) {
        if self.token.source == Source::Env {
            return (self.token.value.as_deref(), Source::Env);
        }
        let own = same_url_entry(&self.remotes, url).and_then(|e| e.token.as_deref());
        match own {
            Some(token) => (Some(token), Source::File),
            None => (self.token.value.as_deref(), self.token.source),
        }
    }

    pub fn autostart(&self) -> bool {
        self.autostart.value
    }

    /// Whether the TUI may look for a newer version (ADR 0161).
    pub fn update_check(&self) -> bool {
        self.update_check.value
    }

    pub fn lang(&self) -> Option<&str> {
        self.lang.value.as_deref()
    }

    pub fn tui_icons(&self) -> bool {
        self.tui_icons.value.unwrap_or_else(self.detect_icons)
    }

    /// What the detection says about icons, whatever sets `tui.icons` (ADR 0127).
    pub fn tui_icons_detected(&self) -> bool {
        (self.detect_icons)()
    }

    pub fn tui_top_margin(&self) -> bool {
        self.tui_top_margin
            .value
            .unwrap_or_else(self.detect_top_margin)
    }

    /// What the detection says about the top margin, whatever sets `tui.top_margin`.
    pub fn tui_top_margin_detected(&self) -> bool {
        (self.detect_top_margin)()
    }

    pub fn tui_key_hints(&self) -> bool {
        self.tui_key_hints.value
    }

    /// The name of the theme the TUI is drawn with.
    pub fn tui_theme(&self) -> &str {
        &self.tui_theme.value
    }

    /// Where [`Config::tui_theme`] came from.
    pub fn tui_theme_source(&self) -> Source {
        self.tui_theme.source
    }

    /// How much room the TUI's list leaves between rows; an error names
    /// `NUDO_TUI_DENSITY` when it holds a word that is not a density (the file's is
    /// checked when it is read).
    pub fn tui_density(&self) -> Result<Density> {
        let key = match self.tui_density.source {
            Source::Env => config::key("tui.density").expect("known key").env,
            _ => "tui.density",
        };
        density(&self.tui_density.value, key)
    }

    /// The background the TUI is drawn on; an error names `NUDO_TUI_BACKGROUND` when it
    /// holds a word that is not a background (the file's is checked when it is read).
    pub fn tui_background(&self) -> Result<Background> {
        let key = match self.tui_background.source {
            Source::Env => config::key("tui.background").expect("known key").env,
            _ => "tui.background",
        };
        background(&self.tui_background.value, key)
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
            "remote_server" => (self.remote_server.value.clone(), self.remote_server.source),
            "token" => {
                let (token, source) = self.token_in_use(self.server());
                (token.map(str::to_string), source)
            }
            "autostart" => (
                Some(self.autostart.value.to_string()),
                self.autostart.source,
            ),
            "update_check" => (
                Some(self.update_check.value.to_string()),
                self.update_check.source,
            ),
            "lang" => (self.lang.value.clone(), self.lang.source),
            "author" => (self.author.value.clone(), self.author.source),
            "tui.icons" => (Some(self.tui_icons().to_string()), self.tui_icons.source),
            "tui.top_margin" => (
                Some(self.tui_top_margin().to_string()),
                self.tui_top_margin.source,
            ),
            "tui.key_hints" => (
                Some(self.tui_key_hints.value.to_string()),
                self.tui_key_hints.source,
            ),
            "tui.theme" => (Some(self.tui_theme.value.clone()), self.tui_theme.source),
            "tui.density" => (
                Some(self.tui_density.value.clone()),
                self.tui_density.source,
            ),
            "tui.background" => (
                Some(self.tui_background.value.clone()),
                self.tui_background.source,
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

/// The density named `value`, or an error naming `key` (a config key or an environment
/// variable) and the words it takes.
pub fn density(value: &str, key: &str) -> Result<Density> {
    Density::parse(value).ok_or_else(|| {
        let values: Vec<&str> = Density::ALL.iter().map(|d| d.as_str()).collect();
        Error::Config(fl!(
            "cli-config-needs-one-of",
            key = key,
            values = values.join(", "),
            value = value
        ))
    })
}

/// The background named `value`, or an error naming `key` (a config key or an environment
/// variable) and the words it takes.
pub fn background(value: &str, key: &str) -> Result<Background> {
    Background::parse(value).ok_or_else(|| {
        let values: Vec<&str> = Background::ALL.iter().map(|b| b.as_str()).collect();
        Error::Config(fl!(
            "cli-config-needs-one-of",
            key = key,
            values = values.join(", "),
            value = value
        ))
    })
}

/// The yes/no word `value` (`true|yes|on|1|false|no|off|0`, in any case), or an error
/// naming `key` (a config key or an environment variable).
pub fn flag(value: &str, key: &str) -> Result<bool> {
    const YES: [&str; 4] = ["true", "yes", "on", "1"];
    const NO: [&str; 4] = ["false", "no", "off", "0"];
    let is = |words: &[&str]| words.iter().any(|w| value.eq_ignore_ascii_case(w));
    if is(&YES) {
        Ok(true)
    } else if is(&NO) {
        Ok(false)
    } else {
        Err(Error::Config(fl!(
            "cli-config-needs-bool",
            key = key,
            value = value
        )))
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
    fn flags_take_the_words_of_the_config_file() {
        for yes in ["TRUE", "Yes", "on", "1"] {
            assert!(flag(yes, "k").unwrap(), "{yes}");
        }
        for no in ["OFF", "False", "no", "0"] {
            assert!(!flag(no, "k").unwrap(), "{no}");
        }
        for bad in ["maybe", " true", "2"] {
            let err = flag(bad, "NUDO_X").unwrap_err();
            assert_eq!(err.code(), "config", "{bad}");
            assert!(err.to_string().contains("NUDO_X"), "{err}");
        }
    }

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
            remote_server: resolve_opt(None, None),
            remotes: Vec::new(),
            token: resolve_opt(None, None),
            autostart: resolve(None, None, config::DEFAULT_AUTOSTART),
            update_check: resolve(None, None, config::DEFAULT_UPDATE_CHECK),
            lang: resolve_opt(None, None),
            tui_icons: resolve_opt(None, None),
            detect_icons: || true,
            tui_top_margin: resolve_opt(None, None),
            detect_top_margin: || false,
            tui_key_hints: resolve(None, None, config::DEFAULT_TUI_KEY_HINTS),
            tui_theme: resolve(None, None, config::DEFAULT_TUI_THEME.to_string()),
            tui_density: resolve(None, None, "compact".to_string()),
            tui_background: resolve(None, None, "terminal".to_string()),
            author: resolve_opt(None, None),
        }
    }

    fn entry(url: &str, token: Option<&str>) -> RemoteEntry {
        RemoteEntry {
            url: url.into(),
            token: token.map(Into::into),
        }
    }

    #[test]
    fn the_token_in_use_is_the_environments_then_the_entrys_then_the_loose_one() {
        let mut config = config();
        config.server = resolve(None, Some("https://a".to_string()), String::new());
        config.remotes = vec![entry("https://a", Some("own")), entry("https://b", None)];
        config.token = resolve_opt(None, Some("loose".to_string()));
        assert_eq!(config.token(), Some("own"));
        assert_eq!(
            config.effective("token", None),
            (Some("own".to_string()), Source::File)
        );
        assert_eq!(config.token_for("https://b"), Some("loose"));
        assert_eq!(config.token_for("https://unknown"), Some("loose"));
        config.token = resolve_opt(Some("env".to_string()), Some("loose".to_string()));
        assert_eq!(config.token(), Some("env"));
        assert_eq!(config.token_for("https://b"), Some("env"));
        assert_eq!(config.effective("token", None).1, Source::Env);
        config.token = resolve_opt(None, None);
        config.remotes = vec![entry("https://b", None)];
        assert_eq!(config.token_for("https://b"), None);
    }

    #[test]
    fn a_url_with_a_trailing_slash_finds_its_entry() {
        let mut config = config();
        config.remotes = vec![entry("https://a", Some("own"))];
        assert_eq!(config.token_for("https://a/"), Some("own"));
    }

    #[test]
    fn the_remotes_fold_the_older_keys_without_repeats() {
        let folded = fold_remotes(
            vec![
                entry("https://a/", Some("first")),
                entry("https://a", Some("second")),
            ],
            Some("https://b"),
            Some("https://a"),
        )
        .unwrap();
        assert_eq!(
            folded,
            [entry("https://a", Some("first")), entry("https://b", None)]
        );
        // A local server is not a remote one.
        let folded = fold_remotes(vec![], Some("https://b"), Some("http://127.0.0.1:7878"));
        assert_eq!(folded.unwrap(), [entry("https://b", None)]);
        let folded = fold_remotes(vec![], None, Some("https://c")).unwrap();
        assert_eq!(folded, [entry("https://c", None)]);
        assert!(fold_remotes(vec![entry("https://a?x", None)], None, None).is_err());
    }

    #[test]
    fn the_detected_icons_default_loses_to_an_explicit_value() {
        let mut config = config();
        config.detect_icons = || false;
        assert!(!config.tui_icons());
        assert_eq!(
            config.effective("tui.icons", None),
            (Some("false".to_string()), Source::Default)
        );
        config.tui_icons = resolve_opt(Some(true), None);
        assert!(config.tui_icons());
        assert_eq!(
            config.effective("tui.icons", None),
            (Some("true".to_string()), Source::Env)
        );
        config.tui_icons = resolve_opt(None, Some(true));
        assert!(config.tui_icons());
        assert!(!config.tui_icons_detected());
        assert_eq!(config.effective("tui.icons", None).1, Source::File);
    }

    #[test]
    fn the_top_margin_is_on_by_default_only_in_warp() {
        let term = |program: &'static str| {
            move |name: &str| (name == "TERM_PROGRAM").then(|| OsString::from(program))
        };
        assert!(top_margin_by_default(term("WarpTerminal")));
        assert!(!top_margin_by_default(term("iTerm.app")));
        assert!(!top_margin_by_default(term("tmux")));
        assert!(!top_margin_by_default(|_| None));
    }

    #[test]
    fn the_detected_top_margin_loses_to_an_explicit_value() {
        let mut config = config();
        config.detect_top_margin = || true;
        assert!(config.tui_top_margin());
        assert_eq!(
            config.effective("tui.top_margin", None),
            (Some("true".to_string()), Source::Default)
        );
        config.tui_top_margin = resolve_opt(Some(false), None);
        assert!(!config.tui_top_margin());
        assert!(config.tui_top_margin_detected());
        assert_eq!(
            config.effective("tui.top_margin", None),
            (Some("false".to_string()), Source::Env)
        );
    }

    #[test]
    fn the_key_hints_are_on_by_default_and_report_their_source() {
        let mut config = config();
        assert!(config.tui_key_hints());
        assert_eq!(
            config.effective("tui.key_hints", None),
            (Some("true".to_string()), Source::Default)
        );
        config.tui_key_hints = resolve(Some(false), None, true);
        assert!(!config.tui_key_hints());
        assert_eq!(
            config.effective("tui.key_hints", None),
            (Some("false".to_string()), Source::Env)
        );
        config.tui_key_hints = resolve(None, Some(false), true);
        assert_eq!(
            config.effective("tui.key_hints", None),
            (Some("false".to_string()), Source::File)
        );
    }

    #[test]
    fn the_density_is_reported_with_its_source_and_checked() {
        assert_eq!(
            config().effective("tui.density", None),
            (Some("compact".to_string()), Source::Default)
        );
        assert_eq!(density("comfortable", "k").unwrap(), Density::Comfortable);
        let err = density("cozy", "NUDO_TUI_DENSITY").unwrap_err().to_string();
        assert!(err.contains("NUDO_TUI_DENSITY"), "{err}");
        assert!(err.contains("compact, comfortable"), "{err}");
    }

    #[test]
    fn the_background_is_reported_with_its_source_and_checked() {
        assert_eq!(
            config().effective("tui.background", None),
            (Some("terminal".to_string()), Source::Default)
        );
        assert_eq!(background("theme", "k").unwrap(), Background::Theme);
        let err = background("window", "NUDO_TUI_BACKGROUND")
            .unwrap_err()
            .to_string();
        assert!(err.contains("NUDO_TUI_BACKGROUND"), "{err}");
        assert!(err.contains("terminal, theme"), "{err}");
        let mut config = config();
        assert_eq!(config.tui_background().unwrap(), Background::Terminal);
        config.tui_background = resolve(Some("window".to_string()), None, String::new());
        let err = config.tui_background().unwrap_err().to_string();
        assert!(err.contains("NUDO_TUI_BACKGROUND"), "{err}");
    }

    #[test]
    fn a_wrong_density_in_the_environment_is_an_error_only_when_read() {
        let mut config = config();
        assert_eq!(config.tui_density().unwrap(), Density::Compact);
        config.tui_density = resolve(Some("cozy".to_string()), None, String::new());
        let err = config.tui_density().unwrap_err().to_string();
        assert!(err.contains("NUDO_TUI_DENSITY"), "{err}");
        assert_eq!(
            config.effective("tui.density", None),
            (Some("cozy".to_string()), Source::Env)
        );
    }

    #[test]
    fn the_server_url_loses_its_trailing_slashes_and_keeps_its_path() {
        for (raw, url) in [
            ("http://h:1", "http://h:1"),
            ("http://h:1/", "http://h:1"),
            ("https://host/nudo/", "https://host/nudo"),
            ("https://host/nudo//", "https://host/nudo"),
            ("https://host/a/b", "https://host/a/b"),
        ] {
            assert_eq!(normalize_server_url(raw).unwrap(), url, "{raw}");
        }
    }

    #[test]
    fn a_server_url_with_a_query_or_a_fragment_is_refused() {
        for raw in ["https://host/nudo?x=1", "https://host/nudo#top"] {
            let err = normalize_server_url(raw).unwrap_err();
            assert_eq!(err.code(), "config", "{raw}");
            assert!(err.to_string().contains(raw), "{err}");
        }
    }

    #[test]
    fn a_loopback_server_is_one_another_device_cannot_reach() {
        for loopback in [
            "http://127.0.0.1:7878",
            "http://127.0.0.2",
            "https://localhost/nudo",
            "http://LOCALHOST.:80",
            "http://nudo.localhost",
            "http://[::1]:7878/x",
            "http://::1",
            "::1",
            "localhost:7878",
            "http://user:pw@localhost:1/",
        ] {
            assert!(is_loopback(loopback), "{loopback}");
        }
        for beyond in [
            "https://nudo.example",
            "http://100.64.0.1:7878",
            "http://192.168.1.5",
            "http://[2001:db8::1]:80",
            "https://localhost.example.com",
            "http://0.0.0.0:7878",
            "https://example.com/127.0.0.1",
            "",
        ] {
            assert!(!is_loopback(beyond), "{beyond}");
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
