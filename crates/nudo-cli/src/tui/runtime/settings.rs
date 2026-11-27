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

use nudo_core::config::Density;

use crate::client_settings::Config;
use crate::theme::{Loaded, Source};

const POLL: Duration = Duration::from_millis(250);

/// What the TUI takes in again while it runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub density: Density,
    /// Boxed: the two resolved modes are about 700 bytes, too much for every `BgMsg`.
    pub theme: Box<Loaded>,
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
    let dir = nudo_core::config::themes_dir();
    let theme = crate::theme::load(dir.as_deref(), Source::Name(config.tui_theme()))
        .map_err(|e| e.to_string())?;
    Ok(Settings {
        density,
        theme: Box::new(theme),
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

    use super::{Density, Duration, Settings, Source, fingerprint, spawn};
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
                theme: Box::new(theme(&themes)),
            },
            move || {
                let text = std::fs::read_to_string(&read).unwrap_or_default();
                let file = nudo_core::config::parse(&text).map_err(|e| e.to_string())?;
                let theme = crate::theme::load(Some(&themes), Source::Name("default"))
                    .map_err(|e| e.to_string())?;
                Ok(Settings {
                    density: file.tui.density.unwrap_or_default(),
                    theme: Box::new(theme),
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
