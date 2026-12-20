//! The config file shared by `nudo` and `nudod`, and the standard locations.
//!
//! File: `$NUDO_CONFIG`, else `$XDG_CONFIG_HOME/nudo/config.toml`, else
//! `~/.config/nudo/config.toml` (on Windows, `%APPDATA%\nudo\config.toml`). Each program reads its own keys; environment
//! variables and command-line flags take precedence over the file.
//!
//! Keys this version does not know are ignored, so a file written by a newer `nudo` still
//! loads; [`unknown_keys`] reports them.
//!
//! [`KEYS`] describes every key once; `nudo config` and the precedence helpers
//! below derive from it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{Error, Result};

pub const DEFAULT_SERVER: &str = "http://127.0.0.1:7878";
pub const DEFAULT_AUTOSTART: bool = true;
pub const DEFAULT_UPDATE_CHECK: bool = true;
pub const DEFAULT_TUI_ICONS: bool = true;
/// Whether the footer shows the keys that do something now when none is chosen.
pub const DEFAULT_TUI_KEY_HINTS: bool = true;
/// The embedded theme the TUI uses when none is chosen.
pub const DEFAULT_TUI_THEME: &str = "default";
/// How much room the TUI's list leaves between rows when none is chosen.
pub const DEFAULT_TUI_DENSITY: Density = Density::Compact;
/// The background the TUI is drawn on when none is chosen.
pub const DEFAULT_TUI_BACKGROUND: Background = Background::Terminal;
pub const DEFAULT_BACKUP_ENABLED: bool = true;
pub const DEFAULT_BACKUP_KEEP: usize = 10;
pub const DEFAULT_BACKUP_DAYS: u32 = 30;
pub const DEFAULT_BACKUP_DELAY_SECS: u64 = 300;

/// The type of a key's value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Bool,
    Number,
}

/// Which program reads a key from the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Client,
    Server,
}

/// A config key: its name in the file, its environment variable and its default.
#[derive(Debug)]
pub struct Key {
    /// Dotted for keys in a table: `backup.keep` is `keep` under `[backup]`.
    pub name: &'static str,
    pub kind: Kind,
    pub owner: Owner,
    pub env: &'static str,
    /// The default, for display; `None` when there is none or it is computed.
    pub default: Option<&'static str>,
    pub help: &'static str,
}

/// Every key of the config file. A new key also needs a field in [`ConfigFile`], and
/// a flag in nudod if the server reads it; tests check they agree.
pub const KEYS: &[Key] = &[
    Key {
        name: "server",
        kind: Kind::Text,
        owner: Owner::Client,
        env: "NUDO_SERVER",
        default: Some(DEFAULT_SERVER),
        help: "URL of nudod",
    },
    Key {
        name: "remote_server",
        kind: Kind::Text,
        owner: Owner::Client,
        env: "NUDO_REMOTE_SERVER",
        default: None,
        help: "kept for older configs; the remote servers are `[[remote]]`",
    },
    // nudod also reads NUDO_TOKEN, but only from its flag or the environment.
    Key {
        name: "token",
        kind: Kind::Text,
        owner: Owner::Client,
        env: "NUDO_TOKEN",
        default: None,
        help: "token sent to nudod",
    },
    Key {
        name: "autostart",
        kind: Kind::Bool,
        owner: Owner::Client,
        env: "NUDO_AUTOSTART",
        default: Some("true"),
        help: "start a local nudod on demand",
    },
    Key {
        name: "update_check",
        kind: Kind::Bool,
        owner: Owner::Client,
        env: "NUDO_UPDATE_CHECK",
        default: Some("true"),
        help: "let the TUI ask GitHub, at most every two hours, whether there is a newer version",
    },
    Key {
        name: "lang",
        kind: Kind::Text,
        owner: Owner::Client,
        env: "NUDO_LANG",
        default: None,
        help: "language of nudo's text (e.g. es, pt-BR); default: from the locale",
    },
    Key {
        name: "author",
        kind: Kind::Text,
        owner: Owner::Client,
        env: "NUDO_AUTHOR",
        default: None,
        help: "name your comments carry; default: the system user's full name",
    },
    Key {
        name: "tui.icons",
        kind: Kind::Bool,
        owner: Owner::Client,
        env: "NUDO_TUI_ICONS",
        default: Some("true"),
        help: "show Nerd Font icons in the TUI; set it to false if they show as boxes",
    },
    Key {
        name: "tui.key_hints",
        kind: Kind::Bool,
        owner: Owner::Client,
        env: "NUDO_TUI_KEY_HINTS",
        default: Some("true"),
        help: "show at the bottom the keys that do something now; false hides them (`?` still opens the help) and gives their row to the panels",
    },
    Key {
        name: "tui.top_margin",
        kind: Kind::Bool,
        owner: Owner::Client,
        env: "NUDO_TUI_TOP_MARGIN",
        default: Some("false"),
        help: "leave an empty row at the top of the TUI; unset, it is on in Warp, which puts no padding of its own above it",
    },
    Key {
        name: "tui.theme",
        kind: Kind::Text,
        owner: Owner::Client,
        env: "NUDO_TUI_THEME",
        default: Some(DEFAULT_TUI_THEME),
        help: "theme of the TUI: an embedded one or `<name>.toml` in the themes folder next to the config file",
    },
    Key {
        name: "tui.density",
        kind: Kind::Text,
        owner: Owner::Client,
        env: "NUDO_TUI_DENSITY",
        default: Some(DEFAULT_TUI_DENSITY.as_str()),
        help: "room between the rows of the TUI's list: `compact` or `comfortable`",
    },
    Key {
        name: "tui.background",
        kind: Kind::Text,
        owner: Owner::Client,
        env: "NUDO_TUI_BACKGROUND",
        default: Some(DEFAULT_TUI_BACKGROUND.as_str()),
        help: "background the TUI is drawn on: `terminal` (its own, with its transparency or image) or `theme` (the theme's, with 24-bit colour and a theme that has one)",
    },
    Key {
        name: "backup.enabled",
        kind: Kind::Bool,
        owner: Owner::Server,
        env: "NUDO_BACKUP_ENABLED",
        default: Some("true"),
        help: "take automatic snapshots",
    },
    // Defaults to `backups/` next to the database.
    Key {
        name: "backup.dir",
        kind: Kind::Text,
        owner: Owner::Server,
        env: "NUDO_BACKUP_DIR",
        default: None,
        help: "folder for snapshots",
    },
    Key {
        name: "backup.keep",
        kind: Kind::Number,
        owner: Owner::Server,
        env: "NUDO_BACKUP_KEEP",
        default: Some("10"),
        help: "most recent snapshots to keep",
    },
    Key {
        name: "backup.days",
        kind: Kind::Number,
        owner: Owner::Server,
        env: "NUDO_BACKUP_DAYS",
        default: Some("30"),
        help: "also keep one snapshot a day for this many days",
    },
    Key {
        name: "backup.delay",
        kind: Kind::Number,
        owner: Owner::Server,
        env: "NUDO_BACKUP_DELAY",
        default: Some("300"),
        help: "seconds without changes before a snapshot, at most 6 times that after the first change",
    },
];

/// The descriptor of a key, by its name in the file.
pub fn key(name: &str) -> Option<&'static Key> {
    KEYS.iter().find(|k| k.name == name)
}

/// Where a setting's value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A command-line flag or an environment variable.
    Env,
    File,
    Default,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Env => "env",
            Self::File => "file",
            Self::Default => "default",
        }
    }
}

/// A setting's value and where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting<T> {
    pub value: T,
    pub source: Source,
}

/// Flag or environment over file over default.
pub fn resolve<T>(over: Option<T>, file: Option<T>, default: T) -> Setting<T> {
    let Setting { value, source } = resolve_opt(over, file);
    match value {
        Some(value) => Setting { value, source },
        None => Setting {
            value: default,
            source,
        },
    }
}

/// [`resolve`] for settings with no default: unset is `None` from [`Source::Default`].
pub fn resolve_opt<T>(over: Option<T>, file: Option<T>) -> Setting<Option<T>> {
    let (value, source) = match (over, file) {
        (Some(value), _) => (Some(value), Source::Env),
        (None, Some(value)) => (Some(value), Source::File),
        (None, None) => (None, Source::Default),
    };
    Setting { value, source }
}

/// Contents of the config file; env vars, flags and defaults are applied by each program.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct ConfigFile {
    /// Client: server URL.
    pub server: Option<String>,
    /// Client: the remote server's URL, kept while `server` is a local one.
    pub remote_server: Option<String>,
    /// Client: bearer token sent to the server; the default for a server with none of its own.
    pub token: Option<String>,
    /// Client: the remote servers and their tokens, as `[[remote]]` entries (ADR 0124).
    #[serde(default)]
    pub remote: Vec<RemoteEntry>,
    /// Client: start a local server on demand.
    pub autostart: Option<bool>,
    pub update_check: Option<bool>,
    /// Client: language of the text.
    pub lang: Option<String>,
    /// Client: the name comments are written under (ADR 0040).
    pub author: Option<String>,
    /// Client: the TUI.
    #[serde(default)]
    pub tui: TuiSection,
    /// Server: database snapshots.
    #[serde(default)]
    pub backup: BackupSection,
}

/// A `[[remote]]` entry: a remote server and, optionally, its own token (ADR 0124).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RemoteEntry {
    pub url: String,
    /// Without one the entry uses the loose `token`, or has to be paired.
    #[serde(default)]
    pub token: Option<String>,
}

/// What the server reads of the config file: only `[backup]`. Every other key is skipped
/// without looking at its value, so a bad client value cannot keep `nudod` from starting.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct ServerFile {
    /// Server: database snapshots.
    #[serde(default)]
    pub backup: BackupSection,
}

/// The `[tui]` table.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct TuiSection {
    /// Show Nerd Font icons. On by default: a terminal cannot tell whether its font has them, so
    /// whoever sees boxes turns them off.
    pub icons: Option<bool>,
    /// Show the keys that do something now at the bottom. On by default.
    pub key_hints: Option<bool>,
    /// Leave an empty row at the top. Unset, it is on in a terminal known to have no padding
    /// of its own (Warp).
    pub top_margin: Option<bool>,
    /// Name of the theme: a file in the `themes` folder next to the config file, or an embedded one.
    pub theme: Option<String>,
    /// Room between the rows of the list.
    pub density: Option<Density>,
    /// The background the TUI is drawn on.
    pub background: Option<Background>,
}

/// How much room the TUI's list leaves between rows.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum Density {
    /// Rows one under the other; a blank line only before each section.
    #[default]
    Compact,
    /// Also a blank line under each section header and a faint rule between tasks, and a
    /// task's pills on its title line when they all fit there.
    Comfortable,
}

impl Density {
    pub const ALL: [Self; 2] = [Self::Compact, Self::Comfortable];

    /// Its name in the config file and the environment.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Comfortable => "comfortable",
        }
    }

    /// The density named `name`, as [`Density::as_str`] writes it, in any case and
    /// around blanks: in the file and in the environment alike.
    pub fn parse(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL
            .into_iter()
            .find(|d| d.as_str().eq_ignore_ascii_case(name))
    }
}

impl TryFrom<String> for Density {
    type Error = String;

    fn try_from(name: String) -> std::result::Result<Self, String> {
        Self::parse(&name).ok_or_else(|| {
            let names: Vec<&str> = Self::ALL.iter().map(|d| d.as_str()).collect();
            format!("unknown density `{name}`, expected {}", names.join(" or "))
        })
    }
}

/// The background the TUI is drawn on.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum Background {
    /// The terminal's own, which keeps its transparency, blur or image.
    #[default]
    Terminal,
    /// The theme's own, when the terminal shows 24-bit colour and the theme has one.
    Theme,
}

impl Background {
    pub const ALL: [Self; 2] = [Self::Terminal, Self::Theme];

    /// Its name in the config file and the environment.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Terminal => "terminal",
            Self::Theme => "theme",
        }
    }

    /// The background named `name`, as [`Background::as_str`] writes it, in any case and
    /// around blanks: in the file and in the environment alike.
    pub fn parse(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL
            .into_iter()
            .find(|b| b.as_str().eq_ignore_ascii_case(name))
    }
}

impl TryFrom<String> for Background {
    type Error = String;

    fn try_from(name: String) -> std::result::Result<Self, String> {
        Self::parse(&name).ok_or_else(|| {
            let names: Vec<&str> = Self::ALL.iter().map(|b| b.as_str()).collect();
            format!(
                "unknown background `{name}`, expected {}",
                names.join(" or ")
            )
        })
    }
}

/// The `[backup]` table.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct BackupSection {
    pub enabled: Option<bool>,
    /// Folder for snapshots; `~` is expanded.
    pub dir: Option<String>,
    /// How many of the most recent snapshots to keep.
    pub keep: Option<usize>,
    /// Also keep the newest snapshot of each of the last `days` days.
    pub days: Option<u32>,
    /// Seconds to wait after the last change before taking a snapshot.
    pub delay: Option<u64>,
}

/// Path of the config file (it may not exist).
pub fn path() -> Option<PathBuf> {
    resolve_location(Os::current(), Location::Config, &process_env, home())
}

/// The folder user themes live in: `themes` next to the config file.
pub fn themes_dir() -> Option<PathBuf> {
    Some(path()?.parent()?.join("themes"))
}

/// A loaded config file and the keys in it that this version ignores.
#[derive(Debug, Default, Clone)]
pub struct Loaded<T = ConfigFile> {
    pub file: T,
    /// Dotted names, e.g. `tui.icon`; see [`unknown_keys`].
    pub unknown_keys: Vec<String>,
}

/// Reads the config file; a missing file is an empty config.
pub fn load() -> Result<ConfigFile> {
    load_with(parse).map(|loaded| loaded.file)
}

/// Like [`load`] for the server: it reads only `[backup]` (see [`ServerFile`]) and also
/// reports the keys that were ignored.
pub fn load_server() -> Result<Loaded<ServerFile>> {
    load_with(parse_server)
}

fn load_with<T: Default>(parse: fn(&str) -> Result<T>) -> Result<Loaded<T>> {
    let Some(path) = path() else {
        return Ok(Loaded::default());
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Loaded::default()),
        Err(e) => {
            return Err(Error::Config(format!(
                "cannot read {}: {e}",
                path.display()
            )));
        }
    };
    let invalid = |e: Error| Error::Config(format!("invalid {}: {e}", path.display()));
    let file = parse(&text).map_err(invalid)?;
    Ok(Loaded {
        file,
        unknown_keys: unknown_keys(&text),
    })
}

/// Parses config text. Unknown keys are ignored (a newer version may have written them);
/// a wrong value for a known key is an error.
pub fn parse(text: &str) -> Result<ConfigFile> {
    toml::from_str(text).map_err(|e| Error::Config(parse_error(text, e.message(), e.span())))
}

/// Like [`parse`] for the server: a wrong value outside `[backup]` is not an error.
pub fn parse_server(text: &str) -> Result<ServerFile> {
    toml::from_str(text).map_err(|e| Error::Config(parse_error(text, e.message(), e.span())))
}

/// Describes a config parse failure as `line L, column C: message`. It never quotes the
/// file's text, which may hold a token: toml's own `Display` prints the offending line.
pub fn parse_error(text: &str, message: &str, span: Option<std::ops::Range<usize>>) -> String {
    let Some(start) = span.map(|s| s.start.min(text.len())) else {
        return message.to_string();
    };
    let before = text.get(..start).unwrap_or_default();
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    format!("line {line}, column {column}: {message}")
}

/// The keys in `text` that are not in [`KEYS`], by dotted name, in file order. Text that
/// is not a TOML table has none.
pub fn unknown_keys(text: &str) -> Vec<String> {
    let Ok(table) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    let mut unknown = Vec::new();
    for (name, value) in &table {
        match (name.as_str(), value) {
            ("tui" | "backup", toml::Value::Table(section)) => {
                unknown.extend(
                    section
                        .keys()
                        .map(|k| format!("{name}.{k}"))
                        .filter(|dotted| key(dotted).is_none()),
                );
            }
            ("remote", toml::Value::Array(entries)) => {
                for entry in entries.iter().filter_map(toml::Value::as_table) {
                    unknown.extend(
                        entry
                            .keys()
                            .filter(|k| !matches!(k.as_str(), "url" | "token"))
                            .map(|k| format!("remote.{k}")),
                    );
                }
            }
            _ if key(name).is_none() => unknown.push(name.clone()),
            _ => {}
        }
    }
    unknown
}

/// `$XDG_DATA_HOME/nudo`, usually `~/.local/share/nudo` (on Windows, `%LOCALAPPDATA%\nudo`).
pub fn data_dir() -> Option<PathBuf> {
    resolve_location(Os::current(), Location::Data, &process_env, home())
}

/// `$XDG_STATE_HOME/nudo`, usually `~/.local/state/nudo` (on Windows, `%LOCALAPPDATA%\nudo`).
pub fn state_dir() -> Option<PathBuf> {
    resolve_location(Os::current(), Location::State, &process_env, home())
}

/// Expands a leading `~` to the home directory.
pub fn expand_tilde(path: &str) -> PathBuf {
    match (path.strip_prefix('~'), home()) {
        (Some(""), Some(home)) => home,
        (Some(rest), Some(home)) if rest.starts_with('/') || rest.starts_with('\\') => {
            home.join(&rest[1..])
        }
        _ => PathBuf::from(path),
    }
}

/// Replaces the home directory with `~` for display. Also matches the home directory's
/// resolved path, since servers log canonical paths (e.g. `/private/var` on macOS).
pub fn tilde(path: &Path) -> String {
    let Some(home) = home() else {
        return path.display().to_string();
    };
    let homes = [Some(home.clone()), home.canonicalize().ok()];
    for home in homes.iter().flatten() {
        if let Ok(rest) = path.strip_prefix(home) {
            return if rest.as_os_str().is_empty() {
                "~".into()
            } else {
                format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display())
            };
        }
    }
    path.display().to_string()
}

/// The home directory (`HOME` on Unix, the profile folder on Windows).
pub fn home() -> Option<PathBuf> {
    std::env::home_dir().filter(|h| !h.as_os_str().is_empty())
}

fn process_env(name: &str) -> Option<OsString> {
    std::env::var_os(name)
}

/// The operating system family the standard locations follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Os {
    Windows,
    Unix,
}

impl Os {
    fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Unix
        }
    }
}

/// Which standard location to resolve.
#[derive(Clone, Copy)]
enum Location {
    Config,
    Data,
    State,
}

/// Resolves a standard location from an injected environment, so both families are
/// testable on any system. `NUDO_CONFIG` (config only) wins, then the `XDG_*_HOME`
/// variable if set and not empty, then the platform folder. `HOME` is never read here:
/// `home` is the caller's home directory, used only for the fallbacks.
fn resolve_location(
    os: Os,
    location: Location,
    env: &dyn Fn(&str) -> Option<OsString>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    let var = |name: &str| env(name).filter(|v| !v.is_empty());
    if matches!(location, Location::Config)
        && let Some(path) = var("NUDO_CONFIG")
    {
        return Some(path.into());
    }
    let (xdg, win_var, win_home, unix_home): (_, _, &[&str], &[&str]) = match location {
        Location::Config => (
            "XDG_CONFIG_HOME",
            "APPDATA",
            &["AppData", "Roaming"],
            &[".config"],
        ),
        Location::Data => (
            "XDG_DATA_HOME",
            "LOCALAPPDATA",
            &["AppData", "Local"],
            &[".local", "share"],
        ),
        Location::State => (
            "XDG_STATE_HOME",
            "LOCALAPPDATA",
            &["AppData", "Local"],
            &[".local", "state"],
        ),
    };
    let base = match var(xdg) {
        Some(dir) => PathBuf::from(dir),
        None => match os {
            Os::Windows => match var(win_var) {
                Some(dir) => PathBuf::from(dir),
                None => win_home.iter().fold(home?, |p, part| p.join(part)),
            },
            Os::Unix => unix_home.iter().fold(home?, |p, part| p.join(part)),
        },
    };
    let dir = base.join("nudo");
    Some(match location {
        Location::Config => dir.join("config.toml"),
        _ => dir,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(e: Error) -> String {
        match e {
            Error::Config(m) => m,
            other => other.to_string(),
        }
    }

    #[test]
    fn parse_errors_cite_line_and_column_not_the_line() {
        let text = "server = \"x\"\ntoken = \"secret\" junk\n";
        for m in [
            message(parse(text).unwrap_err()),
            message(parse_server(text).unwrap_err()),
        ] {
            assert!(m.starts_with("line 2, column "), "{m}");
            assert!(!m.contains("secret"), "{m}");
        }
    }

    #[test]
    fn type_errors_in_inline_tables_hide_the_line() {
        let text = "remote = [{ url = 5, token = \"secret\" }]\n";
        let m = message(parse(text).unwrap_err());
        assert!(m.starts_with("line 1, column "), "{m}");
        assert!(!m.contains("secret"), "{m}");
    }

    #[test]
    fn unclosed_multiline_token_is_not_shown() {
        let text = "token = \"\"\"\nsecret";
        let m = message(parse(text).unwrap_err());
        assert!(!m.contains("secret"), "{m}");
        assert!(!message(parse_server(text).unwrap_err()).contains("secret"));
    }

    #[test]
    fn parse_error_without_a_span_is_the_message() {
        assert_eq!(parse_error("a\n", "boom", None), "boom");
        assert_eq!(
            parse_error("é = 1\n\nx", "bad", Some(8..9)),
            "line 3, column 1: bad"
        );
    }

    #[test]
    fn parses_client_and_backup_keys() {
        let file: ConfigFile = toml::from_str(
            r#"
            server = "http://127.0.0.1:7878"
            [backup]
            dir = "~/Dropbox/nudo"
            keep = 5
            "#,
        )
        .unwrap();
        assert_eq!(file.server.as_deref(), Some("http://127.0.0.1:7878"));
        assert_eq!(file.backup.dir.as_deref(), Some("~/Dropbox/nudo"));
        assert_eq!(file.backup.keep, Some(5));
    }

    #[test]
    fn server_ignores_bad_client_values() {
        let file = parse_server(
            "autostart = 3\n[tui]\ndensity = \"dense\"\nicons = \"yes\"\n[backup]\nkeep = 3\n",
        )
        .unwrap();
        assert_eq!(file.backup.keep, Some(3));
    }

    #[test]
    fn server_still_refuses_bad_backup_values() {
        assert!(parse_server("[backup]\nkeep = \"x\"").is_err());
    }

    #[test]
    fn unknown_keys_are_ignored_and_reported() {
        assert!(parse("sever = \"x\"").is_ok());
        assert_eq!(unknown_keys("sever = \"x\""), ["sever"]);
        assert_eq!(unknown_keys("[tui]\nicon = true"), ["tui.icon"]);
        assert_eq!(
            unknown_keys("[backup]\ndri = \"x\"\nkeep = 3"),
            ["backup.dri"]
        );
        let none: [&str; 0] = [];
        assert_eq!(unknown_keys("server = \"x\"\n[tui]\nicons = true"), none);
        assert_eq!(unknown_keys("not toml ["), none);
    }

    #[test]
    fn a_bad_value_of_a_known_key_is_refused() {
        assert!(matches!(
            parse("[tui]\ndensity = \"cozy\""),
            Err(Error::Config(_))
        ));
        assert!(matches!(parse("autostart = 3"), Err(Error::Config(_))));
    }

    /// Whether the field for `name` is set; panics on a key with no field.
    fn field_is_set(file: &ConfigFile, name: &str) -> bool {
        match name {
            "server" => file.server.is_some(),
            "remote_server" => file.remote_server.is_some(),
            "token" => file.token.is_some(),
            "autostart" => file.autostart.is_some(),
            "update_check" => file.update_check.is_some(),
            "lang" => file.lang.is_some(),
            "author" => file.author.is_some(),
            "tui.icons" => file.tui.icons.is_some(),
            "tui.key_hints" => file.tui.key_hints.is_some(),
            "tui.top_margin" => file.tui.top_margin.is_some(),
            "tui.theme" => file.tui.theme.is_some(),
            "tui.density" => file.tui.density.is_some(),
            "tui.background" => file.tui.background.is_some(),
            "backup.enabled" => file.backup.enabled.is_some(),
            "backup.dir" => file.backup.dir.is_some(),
            "backup.keep" => file.backup.keep.is_some(),
            "backup.days" => file.backup.days.is_some(),
            "backup.delay" => file.backup.delay.is_some(),
            _ => panic!("key '{name}' has no field in ConfigFile"),
        }
    }

    #[test]
    fn remote_entries_are_read_with_and_without_a_token() {
        let file = parse(
            "[[remote]]\nurl = \"https://a\"\ntoken = \"t\"\n[[remote]]\nurl = \"https://b\"\n",
        )
        .unwrap();
        let entry = |url: &str, token: Option<&str>| RemoteEntry {
            url: url.into(),
            token: token.map(Into::into),
        };
        assert_eq!(
            file.remote,
            [entry("https://a", Some("t")), entry("https://b", None)]
        );
    }

    #[test]
    fn a_remote_without_url_is_refused() {
        assert!(matches!(
            parse("[[remote]]\ntoken = \"t\""),
            Err(Error::Config(_))
        ));
    }

    #[test]
    fn remote_is_not_unknown_but_its_unknown_keys_are() {
        let none: [&str; 0] = [];
        assert_eq!(unknown_keys("[[remote]]\nurl = \"u\"\ntoken = \"t\""), none);
        assert_eq!(
            unknown_keys("[[remote]]\nurl = \"u\"\nfoo = 1"),
            ["remote.foo"]
        );
    }

    #[test]
    fn the_server_ignores_a_malformed_remote() {
        let file = parse_server("[[remote]]\ntoken = 3\n[backup]\nkeep = 3\n").unwrap();
        assert_eq!(file.backup.keep, Some(3));
    }

    #[test]
    fn a_density_is_read_and_named_by_the_same_word() {
        let file = parse("[tui]\ndensity = \"Comfortable\"").unwrap();
        assert_eq!(file.tui.density, Some(Density::Comfortable), "in any case");
        for density in Density::ALL {
            assert_eq!(Density::parse(density.as_str()), Some(density));
        }
        assert_eq!(Density::parse(" Comfortable "), Some(Density::Comfortable));
        assert_eq!(Density::parse("cozy"), None);
    }

    #[test]
    fn every_key_parses_into_its_field() {
        for key in KEYS {
            // A text key with a default takes it, for those that accept only some words.
            let sample = match key.kind {
                Kind::Text => format!("\"{}\"", key.default.unwrap_or("x")),
                Kind::Bool => "true".to_string(),
                Kind::Number => "7".to_string(),
            };
            let text = match key.name.split_once('.') {
                Some((table, name)) => format!("[{table}]\n{name} = {sample}"),
                None => format!("{} = {sample}", key.name),
            };
            let file = parse(&text).unwrap_or_else(|e| panic!("{}: {e}", key.name));
            assert!(field_is_set(&file, key.name), "{} not set", key.name);
        }
    }

    #[test]
    fn a_background_is_read_and_named_by_the_same_word() {
        let file = parse("[tui]\nbackground = \"Theme\"").unwrap();
        assert_eq!(file.tui.background, Some(Background::Theme), "in any case");
        for background in Background::ALL {
            assert_eq!(Background::parse(background.as_str()), Some(background));
        }
        assert_eq!(Background::parse(" terminal "), Some(Background::Terminal));
        assert_eq!(Background::parse("window"), None);
        assert!(matches!(
            parse("[tui]\nbackground = \"window\""),
            Err(Error::Config(_))
        ));
    }

    #[test]
    fn every_field_has_a_key() {
        // A new field fails to compile here: add the new key to KEYS.
        let ConfigFile {
            server: _,
            remote_server: _,
            token: _,
            // The list of `[[remote]]` entries is not a key of `nudo config`.
            remote: _,
            autostart: _,
            update_check: _,
            lang: _,
            author: _,
            tui:
                TuiSection {
                    icons: _,
                    key_hints: _,
                    top_margin: _,
                    theme: _,
                    density: _,
                    background: _,
                },
            backup:
                BackupSection {
                    enabled: _,
                    dir: _,
                    keep: _,
                    days: _,
                    delay: _,
                },
        } = ConfigFile::default();
        assert_eq!(KEYS.len(), 18);
    }

    #[test]
    fn keys_match_their_env_vars_and_defaults() {
        for (i, k) in KEYS.iter().enumerate() {
            assert!(KEYS[..i].iter().all(|other| other.name != k.name));
            let env = format!("NUDO_{}", k.name.replace('.', "_").to_uppercase());
            assert_eq!(k.env, env);
        }
        let default = |name| key(name).unwrap().default.map(str::to_string);
        assert_eq!(default("server"), Some(DEFAULT_SERVER.to_string()));
        assert_eq!(default("token"), None);
        assert_eq!(default("remote_server"), None);
        assert_eq!(default("lang"), None);
        assert_eq!(default("author"), None);
        assert_eq!(default("tui.icons"), Some("true".to_string()));
        assert_eq!(default("tui.key_hints"), Some("true".to_string()));
        assert_eq!(default("tui.top_margin"), Some("false".to_string()));
        assert_eq!(default("tui.theme"), Some("default".to_string()));
        assert_eq!(default("tui.density"), Some("compact".to_string()));
        assert_eq!(default("tui.background"), Some("terminal".to_string()));
        assert_eq!(default("autostart"), Some(DEFAULT_AUTOSTART.to_string()));
        assert_eq!(
            default("update_check"),
            Some(DEFAULT_UPDATE_CHECK.to_string())
        );
        let enabled = DEFAULT_BACKUP_ENABLED.to_string();
        assert_eq!(default("backup.enabled"), Some(enabled));
        assert_eq!(default("backup.dir"), None);
        let keep = DEFAULT_BACKUP_KEEP.to_string();
        assert_eq!(default("backup.keep"), Some(keep));
        let days = DEFAULT_BACKUP_DAYS.to_string();
        assert_eq!(default("backup.days"), Some(days));
        let delay = DEFAULT_BACKUP_DELAY_SECS.to_string();
        assert_eq!(default("backup.delay"), Some(delay));
    }

    #[test]
    fn flag_or_env_over_file_over_default() {
        let setting = |value, source| Setting { value, source };
        assert_eq!(resolve(Some(1), Some(2), 3), setting(1, Source::Env));
        assert_eq!(resolve(None, Some(2), 3), setting(2, Source::File));
        assert_eq!(resolve(None, None, 3), setting(3, Source::Default));
        let setting = |value, source| Setting { value, source };
        assert_eq!(resolve_opt(Some(1), None), setting(Some(1), Source::Env));
        assert_eq!(resolve_opt(None, Some(2)), setting(Some(2), Source::File));
        assert_eq!(
            resolve_opt::<u8>(None, None),
            setting(None, Source::Default)
        );
    }

    fn env_of<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| OsString::from(v))
        }
    }

    fn at(
        os: Os,
        location: Location,
        pairs: &[(&str, &str)],
        home: Option<&str>,
    ) -> Option<PathBuf> {
        resolve_location(os, location, &env_of(pairs), home.map(PathBuf::from))
    }

    #[allow(clippy::unnecessary_wraps)]
    fn p(parts: &[&str]) -> Option<PathBuf> {
        Some(parts.iter().collect())
    }

    #[test]
    fn unix_resolution_follows_xdg_then_home() {
        let u = Os::Unix;
        assert_eq!(
            at(u, Location::Config, &[], Some("/h")),
            p(&["/h", ".config", "nudo", "config.toml"])
        );
        assert_eq!(
            at(u, Location::Data, &[], Some("/h")),
            p(&["/h", ".local", "share", "nudo"])
        );
        assert_eq!(
            at(u, Location::State, &[], Some("/h")),
            p(&["/h", ".local", "state", "nudo"])
        );
        assert_eq!(
            at(u, Location::Data, &[("XDG_DATA_HOME", "/x")], Some("/h")),
            p(&["/x", "nudo"])
        );
        assert_eq!(
            at(u, Location::State, &[("XDG_STATE_HOME", "")], Some("/h")),
            p(&["/h", ".local", "state", "nudo"])
        );
        assert_eq!(at(u, Location::Data, &[], None), None);
        // Windows variables mean nothing on Unix.
        assert_eq!(
            at(u, Location::Config, &[("APPDATA", "/a")], Some("/h")),
            p(&["/h", ".config", "nudo", "config.toml"])
        );
    }

    #[test]
    fn nudo_config_wins_on_both_families() {
        for os in [Os::Unix, Os::Windows] {
            let env = [("NUDO_CONFIG", "/c/my.toml"), ("XDG_CONFIG_HOME", "/x")];
            assert_eq!(at(os, Location::Config, &env, None), p(&["/c/my.toml"]));
            let empty = [("NUDO_CONFIG", "")];
            assert_ne!(at(os, Location::Config, &empty, Some("/h")), p(&[""]));
            // It only names the config file.
            assert_eq!(
                at(os, Location::Data, &[("NUDO_CONFIG", "/c")], Some("/h")),
                at(os, Location::Data, &[], Some("/h"))
            );
        }
    }

    #[test]
    fn windows_uses_appdata_folders_and_never_home() {
        let w = Os::Windows;
        let env = [
            ("APPDATA", r"C:\Users\a\AppData\Roaming"),
            ("LOCALAPPDATA", r"C:\Users\a\AppData\Local"),
            ("HOME", "/git-bash/home"),
        ];
        assert_eq!(
            at(w, Location::Config, &env, None),
            p(&[r"C:\Users\a\AppData\Roaming", "nudo", "config.toml"])
        );
        assert_eq!(
            at(w, Location::Data, &env, None),
            p(&[r"C:\Users\a\AppData\Local", "nudo"])
        );
        assert_eq!(
            at(w, Location::State, &env, None),
            p(&[r"C:\Users\a\AppData\Local", "nudo"])
        );
        assert_eq!(at(w, Location::Data, &[("HOME", "/h")], None), None);
    }

    #[test]
    fn windows_xdg_overrides_appdata_and_home_is_the_fallback() {
        let w = Os::Windows;
        let env = [("XDG_DATA_HOME", r"D:\data"), ("LOCALAPPDATA", r"C:\L")];
        assert_eq!(at(w, Location::Data, &env, None), p(&[r"D:\data", "nudo"]));
        let empty = [("LOCALAPPDATA", ""), ("APPDATA", "")];
        assert_eq!(
            at(w, Location::State, &empty, Some(r"C:\Users\a")),
            p(&[r"C:\Users\a", "AppData", "Local", "nudo"])
        );
        assert_eq!(
            at(w, Location::Config, &empty, Some(r"C:\Users\a")),
            p(&[r"C:\Users\a", "AppData", "Roaming", "nudo", "config.toml"])
        );
    }
}
