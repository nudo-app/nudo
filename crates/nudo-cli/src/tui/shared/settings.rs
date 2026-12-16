//! What the dashboard's settings tab shows and edits: the rows ([`Setting`]) and what the
//! config says about each ([`Snapshot`]). A new row is a [`Setting`] variant, with its key,
//! its place in [`Snapshot::entry`] and, if it picks among a few values, its
//! [`Snapshot::choices`].

use nudo_core::config::{Background, Density, Source};

use crate::theme::{Canvas, Loaded};

/// A row of the settings tab, in the order they show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Icons,
    Theme,
    /// Whether the TUI is drawn on the terminal's own background or the theme's.
    Background,
    Density,
    KeyHints,
    /// An empty row at the top; empty means "automatic", on in Warp (ADR 0175).
    TopMargin,
    /// The language of nudo's text; empty means "automatic", from the locale.
    Lang,
    /// The name new comments are written under, typed in an input; empty means the system
    /// user's name.
    Author,
    /// The nudo server's URL, typed in an input and checked before it is saved.
    Server,
    /// Whether the server takes automatic backups.
    BackupEnabled,
    /// The folder of the server's backups, typed in an input; only with a local nudod.
    BackupDir,
    /// How many recent backups the server keeps, typed in an input.
    BackupKeep,
    /// For how many days it also keeps one a day, typed in an input.
    BackupDays,
    /// The seconds without changes before it takes one, typed in an input.
    BackupDelay,
    /// Whether nudo starts a local nudod when it needs one.
    Autostart,
}

impl Setting {
    /// Every row, in order.
    pub const ALL: [Self; 15] = [
        Self::Icons,
        Self::Theme,
        Self::Background,
        Self::Density,
        Self::KeyHints,
        Self::TopMargin,
        Self::Lang,
        Self::Author,
        Self::Server,
        Self::BackupEnabled,
        Self::BackupDir,
        Self::BackupKeep,
        Self::BackupDays,
        Self::BackupDelay,
        Self::Autostart,
    ];

    /// Its key in the config file.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Theme => "tui.theme",
            Self::Density => "tui.density",
            Self::Background => "tui.background",
            Self::Icons => "tui.icons",
            Self::KeyHints => "tui.key_hints",
            Self::TopMargin => "tui.top_margin",
            Self::Lang => "lang",
            Self::Server => "server",
            Self::BackupEnabled => "backup.enabled",
            Self::BackupDir => "backup.dir",
            Self::BackupKeep => "backup.keep",
            Self::BackupDays => "backup.days",
            Self::BackupDelay => "backup.delay",
            Self::Author => "author",
            Self::Autostart => "autostart",
        }
    }

    /// Whether the row is typed in an input instead of picked among a few values.
    pub const fn is_text(self) -> bool {
        matches!(
            self,
            Self::Server
                | Self::BackupDir
                | Self::Author
                | Self::BackupKeep
                | Self::BackupDays
                | Self::BackupDelay
        )
    }

    /// Whether the row is a whole number, typed in an input.
    pub const fn is_number(self) -> bool {
        matches!(
            self,
            Self::BackupKeep | Self::BackupDays | Self::BackupDelay
        )
    }

    /// Whether `nudod` reads the row, so a change takes a restart of the local one.
    pub const fn is_server(self) -> bool {
        matches!(
            self,
            Self::BackupEnabled
                | Self::BackupDir
                | Self::BackupKeep
                | Self::BackupDays
                | Self::BackupDelay
        )
    }

    /// The rows to show: with a remote server, none of a local nudod (the backups and
    /// starting it), which that server's own config decides (ADR 0122).
    pub fn shown(server_local: bool) -> Vec<Self> {
        (Self::ALL.into_iter())
            .filter(|s| server_local || !(s.is_server() || *s == Self::Autostart))
            .collect()
    }

    /// The row of this config key.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }

    /// The environment variable that wins over the file.
    pub fn env(self) -> &'static str {
        nudo_core::config::key(self.key()).map_or("", |k| k.env)
    }
}

/// What is in use for one setting, and where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// As the config file writes it.
    pub value: String,
    pub source: Source,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            value: String::new(),
            source: Source::Default,
        }
    }
}

/// A remote server kept in the config file, as the Server row lists it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RemoteRow {
    pub url: String,
    /// There is a token in use for it.
    pub paired: bool,
}

/// The settings the tab shows, as the config and the themes folder say them now.
#[derive(Debug, Clone, PartialEq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent facts about the config, not a state machine"
)]
pub struct Snapshot {
    /// There is a config file to write to.
    pub editable: bool,
    pub theme: Entry,
    pub density: Entry,
    pub background: Entry,
    /// Empty when nothing sets it: the detection decides (ADR 0127).
    pub icons: Entry,
    /// What the detection says, shown beside Automatic (ADR 0109).
    pub icons_detected: bool,
    pub key_hints: Entry,
    /// Empty when nothing sets it: the detection decides (ADR 0175).
    pub top_margin: Entry,
    /// What the detection says, shown beside Automatic.
    pub top_margin_detected: bool,
    /// Empty when nothing sets it: the language follows the locale.
    pub lang: Entry,
    pub server: Entry,
    /// Whether `server` is a nudod on this machine, which nudo may start.
    pub server_local: bool,
    /// The remote servers kept, in the order of the config file (ADR 0124).
    pub remotes: Vec<RemoteRow>,
    /// What `backup.enabled` says here.
    pub backup_enabled: Entry,
    /// What `backup.dir` says here: empty when the server's default is in use.
    pub backup_dir: Entry,
    pub backup_keep: Entry,
    pub backup_days: Entry,
    pub backup_delay: Entry,
    /// What `author` says: empty when nothing sets it.
    pub author: Entry,
    /// The name used when `author` is empty: the system user's.
    pub author_default: String,
    /// Whether nudo starts a local nudod when it needs one: `true` or `false`.
    pub autostart: Entry,
    /// The themes that load, the one in use among them.
    pub themes: Vec<ThemeChoice>,
}

/// A theme the Theme row can take: its name and what it looks like, to preview it.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeChoice {
    pub name: String,
    /// `None` for a theme in use that no longer loads, which has nothing to preview.
    pub loaded: Option<Loaded>,
}

impl ThemeChoice {
    /// Whether it is drawn on a light or a dark background of its own; `None` when it has
    /// none and follows the terminal.
    pub fn is_light(&self) -> Option<bool> {
        self.loaded.as_ref()?.background().map(Canvas::is_light)
    }

    /// The name with its mark in front: `◐` for a dark theme, `◑` for a light one and a
    /// blank for the rest, so that the names line up.
    pub fn label(&self) -> String {
        let mark = match self.is_light() {
            Some(false) => '◐',
            Some(true) => '◑',
            None => ' ',
        };
        format!("{mark} {}", self.name)
    }
}

impl From<&str> for ThemeChoice {
    fn from(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            loaded: None,
        }
    }
}

impl Snapshot {
    pub fn entry(&self, setting: Setting) -> &Entry {
        match setting {
            Setting::Theme => &self.theme,
            Setting::Density => &self.density,
            Setting::Background => &self.background,
            Setting::Icons => &self.icons,
            Setting::KeyHints => &self.key_hints,
            Setting::TopMargin => &self.top_margin,
            Setting::Lang => &self.lang,
            Setting::Server => &self.server,
            Setting::BackupEnabled => &self.backup_enabled,
            Setting::BackupDir => &self.backup_dir,
            Setting::BackupKeep => &self.backup_keep,
            Setting::BackupDays => &self.backup_days,
            Setting::BackupDelay => &self.backup_delay,
            Setting::Author => &self.author,
            Setting::Autostart => &self.autostart,
        }
    }

    /// The values the row can take, in order.
    pub fn choices(&self, setting: Setting) -> Vec<String> {
        match setting {
            Setting::Theme => self.themes.iter().map(|t| t.name.clone()).collect(),
            Setting::Density => Density::ALL.map(|d| d.as_str().to_owned()).to_vec(),
            Setting::Background => Background::ALL.map(|b| b.as_str().to_owned()).to_vec(),
            Setting::Icons | Setting::TopMargin => {
                vec![String::new(), "true".to_owned(), "false".to_owned()]
            }
            Setting::KeyHints | Setting::Autostart | Setting::BackupEnabled => {
                vec!["true".to_owned(), "false".to_owned()]
            }
            Setting::Lang => std::iter::once(String::new())
                .chain(crate::i18n::LANGUAGES.map(|(tag, _)| tag.to_owned()))
                .collect(),
            Setting::Server
            | Setting::BackupDir
            | Setting::Author
            | Setting::BackupKeep
            | Setting::BackupDays
            | Setting::BackupDelay => Vec::new(),
        }
    }

    /// The place of the server in use among the Server row's choices: Local (0) and each
    /// remote one in order (`1..`).
    pub fn active_server_place(&self) -> usize {
        if self.server_local {
            return 0;
        }
        let url = self.server.value.trim_end_matches('/');
        let at = self.remotes.iter().position(|r| r.url == url);
        at.map_or(0, |i| i + 1)
    }

    /// Whether the tab can change the row: not when the environment fixes it or there is
    /// no file.
    pub fn is_editable(&self, setting: Setting) -> bool {
        self.editable && self.entry(setting).source != Source::Env
    }

    /// The value `step` places on from the current one (`1` next, `-1` previous), wrapping
    /// around; `None` when the row has nothing else to take.
    pub fn stepped(&self, setting: Setting, step: isize) -> Option<String> {
        let choices = self.choices(setting);
        let current = &self.entry(setting).value;
        let len = isize::try_from(choices.len()).ok().filter(|n| *n > 0)?;
        let at = choices
            .iter()
            .position(|c| c == current)
            .and_then(|i| isize::try_from(i).ok())
            .unwrap_or(0);
        let to = usize::try_from((at + step).rem_euclid(len)).ok()?;
        choices.into_iter().nth(to).filter(|v| v != current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> Snapshot {
        Snapshot {
            editable: true,
            theme: Entry {
                value: "default".into(),
                source: Source::Default,
            },
            density: Entry {
                value: "comfortable".into(),
                source: Source::File,
            },
            background: Entry {
                value: "terminal".into(),
                source: Source::Default,
            },
            icons: Entry {
                value: "true".into(),
                source: Source::Env,
            },
            icons_detected: true,
            key_hints: Entry {
                value: "true".into(),
                source: Source::Env,
            },
            top_margin: Entry::default(),
            top_margin_detected: false,
            server: Entry {
                value: "http://127.0.0.1:8443".into(),
                source: Source::File,
            },
            server_local: true,
            remotes: Vec::new(),
            lang: Entry::default(),
            backup_enabled: Entry::default(),
            backup_dir: Entry::default(),
            backup_keep: Entry::default(),
            backup_days: Entry::default(),
            backup_delay: Entry::default(),
            author: Entry::default(),
            author_default: "Ada Lovelace".into(),
            autostart: Entry {
                value: "true".into(),
                source: Source::Default,
            },
            themes: vec!["default".into(), "mono".into()],
        }
    }

    /// The row after `setting`: an exhaustive match, so that a new variant has to be placed
    /// here, and the test below then fails until it is in [`Setting::ALL`] too.
    fn after(setting: Setting) -> Option<Setting> {
        match setting {
            Setting::Icons => Some(Setting::Theme),
            Setting::Theme => Some(Setting::Background),
            Setting::Background => Some(Setting::Density),
            Setting::Density => Some(Setting::KeyHints),
            Setting::KeyHints => Some(Setting::TopMargin),
            Setting::TopMargin => Some(Setting::Lang),
            Setting::Lang => Some(Setting::Author),
            Setting::Author => Some(Setting::Server),
            Setting::Server => Some(Setting::BackupEnabled),
            Setting::BackupEnabled => Some(Setting::BackupDir),
            Setting::BackupDir => Some(Setting::BackupKeep),
            Setting::BackupKeep => Some(Setting::BackupDays),
            Setting::BackupDays => Some(Setting::BackupDelay),
            Setting::BackupDelay => Some(Setting::Autostart),
            Setting::Autostart => None,
        }
    }

    #[test]
    fn all_lists_every_row_once_in_order() {
        let mut walked = vec![Setting::ALL[0]];
        while let Some(next) = after(*walked.last().unwrap()) {
            walked.push(next);
        }
        assert_eq!(walked, Setting::ALL);
    }

    #[test]
    fn a_remote_server_shows_no_row_of_a_local_nudod() {
        assert_eq!(Setting::shown(true), Setting::ALL);
        let remote = Setting::shown(false);
        assert_eq!(remote.last(), Some(&Setting::Server));
        assert!(
            !remote
                .iter()
                .any(|s| s.is_server() || *s == Setting::Autostart)
        );
    }

    #[test]
    fn stepping_wraps_in_both_directions() {
        let s = snapshot();
        assert_eq!(s.stepped(Setting::Theme, 1).as_deref(), Some("mono"));
        assert_eq!(s.stepped(Setting::Theme, -1).as_deref(), Some("mono"));
        assert_eq!(s.stepped(Setting::Density, 1).as_deref(), Some("compact"));
        assert_eq!(s.stepped(Setting::KeyHints, 1).as_deref(), Some("false"));
    }

    #[test]
    fn the_icons_go_from_automatic_to_on_to_off_and_back() {
        let mut s = snapshot();
        s.icons = Entry {
            value: String::new(),
            source: Source::Default,
        };
        assert_eq!(s.choices(Setting::Icons), ["", "true", "false"]);
        assert_eq!(s.stepped(Setting::Icons, 1).as_deref(), Some("true"));
        assert_eq!(s.stepped(Setting::Icons, -1).as_deref(), Some("false"));
        s.icons.value = "false".into();
        assert_eq!(s.stepped(Setting::Icons, 1).as_deref(), Some(""));
    }

    #[test]
    fn the_language_goes_from_automatic_through_the_catalogs_and_back() {
        let mut s = snapshot();
        assert_eq!(Setting::Lang.key(), "lang");
        assert_eq!(Setting::Lang.env(), "NUDO_LANG");
        assert_eq!(s.choices(Setting::Lang).len(), 9);
        assert_eq!(s.stepped(Setting::Lang, 1).as_deref(), Some("de"));
        assert_eq!(s.stepped(Setting::Lang, -1).as_deref(), Some("zh-Hans"));
        s.lang.value = "zh-Hans".into();
        assert_eq!(s.stepped(Setting::Lang, 1).as_deref(), Some(""));
        s.lang.value = "es".into();
        assert_eq!(s.stepped(Setting::Lang, 1).as_deref(), Some("fr"));
    }

    #[test]
    fn a_row_with_one_value_has_nothing_to_step_to() {
        let mut s = snapshot();
        s.themes = vec!["default".into()];
        assert_eq!(s.stepped(Setting::Theme, 1), None);
        s.themes.clear();
        assert_eq!(s.stepped(Setting::Theme, 1), None);
    }

    #[test]
    fn the_server_is_typed_and_has_nothing_to_step_to() {
        let s = snapshot();
        assert!(Setting::Server.is_text());
        assert!(!Setting::Theme.is_text());
        assert_eq!(Setting::Server.key(), "server");
        assert_eq!(Setting::Server.env(), "NUDO_SERVER");
        assert_eq!(s.stepped(Setting::Server, 1), None);
        assert!(s.is_editable(Setting::Server));
    }

    #[test]
    fn the_backups_directory_is_typed_and_read_by_the_server() {
        let s = snapshot();
        assert!(Setting::BackupDir.is_text());
        assert_eq!(Setting::BackupDir.key(), "backup.dir");
        assert_eq!(Setting::BackupDir.env(), "NUDO_BACKUP_DIR");
        assert_eq!(s.stepped(Setting::BackupDir, 1), None);
        assert!(s.is_editable(Setting::BackupDir));
    }

    #[test]
    fn the_author_is_typed_and_autostart_is_a_toggle() {
        let s = snapshot();
        assert!(Setting::Author.is_text());
        assert!(!Setting::Autostart.is_text());
        assert_eq!(Setting::Author.key(), "author");
        assert_eq!(Setting::Author.env(), "NUDO_AUTHOR");
        assert_eq!(Setting::Autostart.key(), "autostart");
        assert_eq!(Setting::Autostart.env(), "NUDO_AUTOSTART");
        assert_eq!(s.stepped(Setting::Author, 1), None);
        assert_eq!(s.stepped(Setting::Autostart, 1).as_deref(), Some("false"));
    }

    #[test]
    fn the_backup_numbers_are_typed_and_the_switch_is_stepped() {
        let mut s = snapshot();
        for (setting, key, env) in [
            (Setting::BackupKeep, "backup.keep", "NUDO_BACKUP_KEEP"),
            (Setting::BackupDays, "backup.days", "NUDO_BACKUP_DAYS"),
            (Setting::BackupDelay, "backup.delay", "NUDO_BACKUP_DELAY"),
        ] {
            assert!(setting.is_text() && setting.is_number() && setting.is_server());
            assert_eq!((setting.key(), setting.env()), (key, env));
            assert_eq!(s.stepped(setting, 1), None);
            assert_eq!(Setting::of_key(key), Some(setting));
        }
        assert!(Setting::BackupEnabled.is_server() && !Setting::BackupEnabled.is_text());
        assert_eq!(Setting::BackupEnabled.env(), "NUDO_BACKUP_ENABLED");
        s.backup_enabled.value = "true".into();
        assert_eq!(
            s.stepped(Setting::BackupEnabled, 1).as_deref(),
            Some("false")
        );
        assert!(!Setting::Theme.is_server() && !Setting::Server.is_server());
        assert_eq!(Setting::of_key("tui.theme"), Some(Setting::Theme));
        assert_eq!(Setting::of_key("nope"), None);
    }

    #[test]
    fn the_environment_and_a_missing_file_fix_a_row() {
        let mut s = snapshot();
        assert!(s.is_editable(Setting::Theme));
        assert!(!s.is_editable(Setting::Icons));
        s.editable = false;
        assert!(!s.is_editable(Setting::Theme));
        assert!(!s.is_editable(Setting::KeyHints));
        assert_eq!(Setting::Icons.env(), "NUDO_TUI_ICONS");
        assert_eq!(Setting::KeyHints.env(), "NUDO_TUI_KEY_HINTS");
    }
}
