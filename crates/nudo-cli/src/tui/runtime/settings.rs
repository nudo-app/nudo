//! Settings that change while the TUI is open (ADR 0047): the config file and the themes
//! folder next to it are watched on a thread of their own, and what they now say is sent
//! through the TUI's one background channel.
//!
//! The thread compares a cheap fingerprint of the files every [`POLL`]. A change is loaded
//! only once the fingerprint has stayed the same for one more tick, so a half-written file
//! is never read. Only a result that differs from the last one sent goes through, errors
//! included, so a `touch` says nothing and two failures with the same text give one
//! warning.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::{Duration, SystemTime};

use nudo_core::config::{Background, Density};

use super::server_keys;
use crate::client_settings::Config;
use crate::error::{Error, Result};
use crate::theme::{Loaded, Source};
use crate::tui::shared::settings::{Entry, RemoteRow, Setting, Snapshot, ThemeChoice};

const POLL: Duration = Duration::from_millis(250);

/// What the TUI takes in again while it runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub density: Density,
    /// The background to draw on (`tui.background`).
    pub background: Background,
    /// Boxed: the two resolved modes are about 700 bytes, too much for every `BgMsg`.
    pub theme: Box<Loaded>,
    pub icons: bool,
    pub key_hints: bool,
    /// An empty row at the top (`tui.top_margin`, ADR 0175).
    pub top_margin: bool,
    /// The `lang` setting, as the file or `NUDO_LANG` has it; `None` follows the locale.
    pub lang: Option<String>,
    /// The name new comments are written under, resolved as at startup.
    pub author: String,
    /// What the dashboard's settings tab shows.
    pub tab: Box<Snapshot>,
}

impl Settings {
    /// What the TUI starts with, which only a change from is sent.
    pub fn at_startup(
        config: &Config,
        density: Density,
        background: Background,
        theme: Loaded,
        tab: Snapshot,
    ) -> Self {
        Self {
            density,
            background,
            theme: Box::new(theme),
            icons: config.tui_icons(),
            key_hints: config.tui_key_hints(),
            top_margin: config.tui_top_margin(),
            lang: config.lang().map(str::to_owned),
            author: crate::author::resolve(None, config.author()),
            tab: Box::new(tab),
        }
    }
}

/// What the settings tab shows for `config`: each row's value and source, whether there is a
/// file to write to, and the themes that load, the one in use among them.
pub fn snapshot(config: &Config) -> Snapshot {
    let entry = |setting: Setting| {
        let (value, source) = config.effective(setting.key(), None);
        Entry {
            value: value.unwrap_or_default(),
            source,
        }
    };
    // Icons with no key anywhere are "automatic": the detection decides (ADR 0127).
    let mut icons = entry(Setting::Icons);
    if icons.source == nudo_core::config::Source::Default {
        icons.value = String::new();
    }
    // So is the top margin (ADR 0175).
    let mut top_margin = entry(Setting::TopMargin);
    if top_margin.source == nudo_core::config::Source::Default {
        top_margin.value = String::new();
    }
    let dir = nudo_core::config::themes_dir();
    let current = config.tui_theme();
    let mut themes: Vec<ThemeChoice> = crate::theme::list(dir.as_deref())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|t| {
            let loaded = crate::theme::load(dir.as_deref(), Source::Name(&t.name)).ok();
            (t.name == current || loaded.is_some()).then_some(ThemeChoice {
                name: t.name,
                loaded,
            })
        })
        .collect();
    if !themes.iter().any(|t| t.name == current) {
        themes.push(current.into());
    }
    let server = entry(Setting::Server);
    let server_local = crate::autostart::is_local(&server.value);
    let remotes = config
        .remotes()
        .iter()
        .map(|remote| RemoteRow {
            url: remote.url.clone(),
            paired: config.token_for(&remote.url).is_some(),
        })
        .collect();
    Snapshot {
        editable: nudo_core::config::path().is_some(),
        theme: entry(Setting::Theme),
        density: entry(Setting::Density),
        background: entry(Setting::Background),
        icons,
        icons_detected: config.tui_icons_detected(),
        key_hints: entry(Setting::KeyHints),
        top_margin,
        top_margin_detected: config.tui_top_margin_detected(),
        lang: entry(Setting::Lang),
        server,
        server_local,
        remotes,
        backup_enabled: server_keys::entry(Setting::BackupEnabled),
        backup_dir: server_keys::entry(Setting::BackupDir),
        backup_keep: server_keys::entry(Setting::BackupKeep),
        backup_days: server_keys::entry(Setting::BackupDays),
        backup_delay: server_keys::entry(Setting::BackupDelay),
        author: entry(Setting::Author),
        author_default: crate::author::resolve(None, None),
        autostart: entry(Setting::Autostart),
        themes,
    }
}

/// Sets the on/off settings (icons, key hints, top margin) as `config` has them.
pub fn apply_flags(app: &mut crate::tui::app::App, config: &Config) {
    app.set_icons(config.tui_icons());
    app.set_key_hints(config.tui_key_hints());
    app.set_top_margin(config.tui_top_margin());
}

/// Writes `value` for `key` to the config file, which the watcher then reloads. A theme that
/// does not load is refused, since the next start would fail on it (ADR 0047). An empty
/// language, icons or top margin value is "automatic": the key is removed.
pub fn save(key: &str, value: &str) -> Result<()> {
    if key == Setting::Theme.key() {
        let dir = nudo_core::config::themes_dir();
        crate::theme::load(dir.as_deref(), Source::Name(value))
            .map_err(|e| Error::Config(e.to_string()))?;
    }
    // An empty value is "not set": the language follows the locale, icons and the top
    // margin follow the detection, the author is the system user's name. A name is saved trimmed.
    let value = if key == Setting::Author.key() {
        value.trim()
    } else {
        value
    };
    let unsettable = [
        Setting::Lang,
        Setting::Author,
        Setting::Icons,
        Setting::TopMargin,
    ];
    if unsettable.iter().any(|s| s.key() == key) && value.is_empty() {
        return crate::config_file::unset(key).map(|_| ());
    }
    // A number left empty goes back to its default, as `nudo config unset` does.
    if Setting::of_key(key).is_some_and(Setting::is_number) {
        let value = value.trim();
        return if value.is_empty() {
            crate::config_file::unset(key).map(|_| ())
        } else {
            crate::config_file::set(key, value)
        };
    }
    crate::config_file::set(key, value)
}

/// [`save`] as an effect: a server setting also asks for the local nudod to restart soon.
pub fn save_setting(key: &str, value: &str) -> Result<super::effect::EffectResult> {
    save(key, value)?;
    Ok(super::effect::EffectResult {
        server_saved: Setting::of_key(key).is_some_and(Setting::is_server),
        ..Default::default()
    })
}

/// The files a change in is noticed in: path, modification time and length of each.
type Fingerprint = Vec<(PathBuf, Option<SystemTime>, u64)>;

/// Starts watching the config file, if there is a path for it, and the themes folder next
/// to it. `current` is what the TUI started with, so only a change is sent.
pub fn spawn_for_config<T: From<Result<Settings, String>> + Send + 'static>(
    current: Settings,
    sender: Sender<T>,
) {
    if let Some(file) = nudo_core::config::path() {
        spawn(file, nudo_core::config::themes_dir(), current, load, sender);
    }
}

/// Watches `file` and the `*.toml` files of `themes`, running `load` after each change and
/// sending its result through `sender` until nobody listens.
pub fn spawn<T, L>(
    file: PathBuf,
    themes: Option<PathBuf>,
    current: Settings,
    load: L,
    sender: Sender<T>,
) where
    T: From<Result<Settings, String>> + Send + 'static,
    L: Fn() -> Result<Settings, String> + Send + 'static,
{
    // Taken here, before the thread starts, so a change made right after startup is not
    // part of it.
    let mut loaded = fingerprint(&file, themes.as_deref());
    std::thread::spawn(move || {
        let mut last = Ok(current);
        let mut waiting: Option<Fingerprint> = None;
        loop {
            std::thread::sleep(POLL);
            let now = fingerprint(&file, themes.as_deref());
            if now == loaded {
                waiting = None;
                continue;
            }
            if waiting.as_ref() != Some(&now) {
                waiting = Some(now);
                continue;
            }
            loaded = now;
            waiting = None;
            let result = load();
            if result != last {
                last.clone_from(&result);
                if sender.send(result.into()).is_err() {
                    return;
                }
            }
        }
    });
}

/// What the config file and the theme it names say now, with the environment over the
/// file as at startup. The error is the text for the footer.
fn load() -> Result<Settings, String> {
    let config = Config::load().map_err(|e| e.to_string())?;
    let density = config.tui_density().map_err(|e| e.to_string())?;
    let background = config.tui_background().map_err(|e| e.to_string())?;
    let dir = nudo_core::config::themes_dir();
    let theme = crate::theme::load(dir.as_deref(), Source::Name(config.tui_theme()))
        .map_err(|e| e.to_string())?;
    Ok(Settings {
        density,
        background,
        theme: Box::new(theme),
        icons: config.tui_icons(),
        key_hints: config.tui_key_hints(),
        top_margin: config.tui_top_margin(),
        lang: config.lang().map(str::to_owned),
        author: crate::author::resolve(None, config.author()),
        tab: Box::new(snapshot(&config)),
    })
}

fn fingerprint(file: &Path, themes: Option<&Path>) -> Fingerprint {
    let mut files = vec![file.to_path_buf()];
    if let Some(entries) = themes.and_then(|dir| std::fs::read_dir(dir).ok()) {
        let mut themes: Vec<PathBuf> = entries
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| path.extension().is_some_and(|e| e == "toml"))
            .collect();
        themes.sort();
        files.extend(themes);
    }
    files
        .into_iter()
        .map(|path| {
            let meta = std::fs::metadata(&path).ok();
            let modified = meta.as_ref().and_then(|m| m.modified().ok());
            (path, modified, meta.map_or(0, |m| m.len()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};

    use super::{Background, Density, Duration, Settings, Source, fingerprint, spawn};
    use crate::tui::runtime::msg::BgMsg;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nudo-settings-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Watches `dir/config.toml`, whose `tui.density` is what `load` answers.
    fn watch(dir: &std::path::Path) -> Receiver<BgMsg> {
        let file = dir.join("config.toml");
        let read = file.clone();
        let themes = dir.join("themes");
        let (tx, rx) = mpsc::channel();
        spawn(
            file,
            Some(themes.clone()),
            Settings {
                density: Density::Compact,
                background: Background::Terminal,
                theme: Box::new(theme(&themes)),
                icons: true,
                key_hints: true,
                top_margin: false,
                lang: None,
                author: String::new(),
                tab: Box::default(),
            },
            move || {
                let text = std::fs::read_to_string(&read).unwrap_or_default();
                let file = nudo_core::config::parse(&text).map_err(|e| e.to_string())?;
                let theme = crate::theme::load(Some(&themes), Source::Name("default"))
                    .map_err(|e| e.to_string())?;
                Ok(Settings {
                    density: file.tui.density.unwrap_or_default(),
                    background: file.tui.background.unwrap_or_default(),
                    theme: Box::new(theme),
                    icons: file.tui.icons.unwrap_or(true),
                    key_hints: file.tui.key_hints.unwrap_or(true),
                    top_margin: file.tui.top_margin.unwrap_or(false),
                    lang: None,
                    author: String::new(),
                    tab: Box::default(),
                })
            },
            tx,
        );
        rx
    }

    /// The theme named `default` in `themes`, which a file there can override.
    fn theme(themes: &std::path::Path) -> crate::theme::Loaded {
        crate::theme::load(Some(themes), Source::Name("default")).unwrap()
    }

    fn next(rx: &Receiver<BgMsg>) -> Result<Settings, String> {
        match rx.recv_timeout(Duration::from_secs(5)).unwrap() {
            BgMsg::Settings(result) => result,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_icons_setting_is_sent_with_the_rest() {
        let dir = temp_dir();
        let rx = watch(&dir);
        std::fs::write(dir.join("config.toml"), "[tui]\nicons = false\n").unwrap();
        assert!(!next(&rx).unwrap().icons);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_key_hints_are_sent_with_the_rest() {
        let dir = temp_dir();
        let rx = watch(&dir);
        std::fs::write(dir.join("config.toml"), "[tui]\nkey_hints = false\n").unwrap();
        let settings = next(&rx).unwrap();
        assert!(!settings.key_hints);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_change_in_the_config_sends_the_settings_and_an_error_keeps_the_thread_alive() {
        let dir = temp_dir();
        let rx = watch(&dir);
        let file = dir.join("config.toml");
        std::fs::write(&file, "[tui]\ndensity = \"comfortable\"\n").unwrap();
        let settings = next(&rx).unwrap();
        assert_eq!(settings.density, Density::Comfortable);
        std::fs::write(&file, "[tui]\ndensity = \"cozy\"\n").unwrap();
        assert!(next(&rx).is_err());
        std::fs::write(&file, "[tui]\ndensity = \"compact\"\n").unwrap();
        assert_eq!(next(&rx).unwrap().density, Density::Compact);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_result_equal_to_the_last_one_sent_sends_nothing() {
        let dir = temp_dir();
        let rx = watch(&dir);
        let file = dir.join("config.toml");
        // Same density as the one the TUI started with, in a file that now exists.
        std::fs::write(&file, "[tui]\ndensity = \"compact\"\n").unwrap();
        std::fs::write(&file, "# touched\n[tui]\ndensity = \"compact\"\n").unwrap();
        assert!(matches!(
            rx.recv_timeout(Duration::from_millis(1500)),
            Err(RecvTimeoutError::Timeout)
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    const RED: &str = "extends = \"default\"\n[palette]\naccent = \"red\"\n";

    fn accent(settings: &Settings) -> ratatui::style::Color {
        settings.theme.styles(false).palette.accent
    }

    #[test]
    fn a_theme_file_that_appears_changes_and_goes_sends_the_settings() {
        let dir = temp_dir();
        let rx = watch(&dir);
        let themes = dir.join("themes");
        let embedded = theme(&themes).styles(false).palette.accent;
        std::fs::create_dir_all(&themes).unwrap();
        let file = themes.join("default.toml");
        std::fs::write(&file, RED).unwrap();
        assert_eq!(accent(&next(&rx).unwrap()), ratatui::style::Color::Red);
        std::fs::write(
            &file,
            "extends = \"default\"\n[palette]\naccent = \"blue\"\n",
        )
        .unwrap();
        assert_eq!(accent(&next(&rx).unwrap()), ratatui::style::Color::Blue);
        std::fs::remove_file(&file).unwrap();
        assert_eq!(accent(&next(&rx).unwrap()), embedded);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_broken_theme_that_is_not_in_use_sends_nothing() {
        let dir = temp_dir();
        let rx = watch(&dir);
        let themes = dir.join("themes");
        std::fs::create_dir_all(&themes).unwrap();
        std::fs::write(themes.join("other.toml"), "not = [valid").unwrap();
        assert!(matches!(
            rx.recv_timeout(Duration::from_millis(1500)),
            Err(RecvTimeoutError::Timeout)
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_fingerprint_sees_theme_files_come_change_and_go() {
        let dir = temp_dir();
        let file = dir.join("config.toml");
        let themes = dir.join("themes");
        let empty = fingerprint(&file, Some(&themes));
        std::fs::create_dir_all(&themes).unwrap();
        std::fs::write(themes.join("a.toml"), "x").unwrap();
        std::fs::write(themes.join("notes.txt"), "x").unwrap();
        let added = fingerprint(&file, Some(&themes));
        assert_ne!(added, empty);
        assert_eq!(added.len(), 2, "the config path and one theme");
        std::fs::write(themes.join("a.toml"), "longer").unwrap();
        let changed = fingerprint(&file, Some(&themes));
        assert_ne!(changed, added);
        std::fs::remove_file(themes.join("a.toml")).unwrap();
        assert_eq!(fingerprint(&file, Some(&themes)), empty);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
