//! What the dashboard's settings tab shows and edits: the rows ([`Setting`]) and what the
//! config says about each ([`Snapshot`]). A new row is a [`Setting`] variant, with its key,
//! its place in [`Snapshot::entry`] and, if it picks among a few values, its
//! [`Snapshot::choices`].

use nudo_core::config::{Density, Source};

/// A row of the settings tab, in the order they show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Theme,
    Density,
    Icons,
    Blink,
    StagePill,
    KeyHints,
    /// The language of nudo's text; empty means "automatic", from the locale.
    Lang,
    /// The nudo server's URL, typed in an input and checked before it is saved.
    Server,
    /// The folder of the server's backups, typed in an input; only with a local nudod.
    BackupDir,
    /// The name new comments are written under, typed in an input; empty means the system
    /// user's name.
    Author,
    /// Whether nudo starts a local nudod when it needs one.
    Autostart,
}

impl Setting {
    /// Every row, in order.
    pub const ALL: [Self; 11] = [
        Self::Theme,
        Self::Density,
        Self::Icons,
        Self::Blink,
        Self::StagePill,
        Self::KeyHints,
        Self::Lang,
        Self::Server,
        Self::BackupDir,
        Self::Author,
        Self::Autostart,
    ];

    /// Its key in the config file.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Theme => "tui.theme",
            Self::Density => "tui.density",
            Self::Icons => "tui.icons",
            Self::Blink => "tui.blink",
            Self::StagePill => "tui.stage_pill",
            Self::KeyHints => "tui.key_hints",
            Self::Lang => "lang",
            Self::Server => "server",
            Self::BackupDir => "backup.dir",
            Self::Author => "author",
            Self::Autostart => "autostart",
        }
    }

    /// Whether the row is typed in an input instead of picked among a few values.
    pub const fn is_text(self) -> bool {
        matches!(self, Self::Server | Self::BackupDir | Self::Author)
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

/// The settings the tab shows, as the config and the themes folder say them now.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    /// There is a config file to write to.
    pub editable: bool,
    pub theme: Entry,
    pub density: Entry,
    pub icons: Entry,
    pub blink: Entry,
    pub stage_pill: Entry,
    pub key_hints: Entry,
    /// Empty when nothing sets it: the language follows the locale.
    pub lang: Entry,
    pub server: Entry,
    /// What `backup.dir` says here: empty when the server's default is in use.
    pub backup_dir: Entry,
    /// What `author` says: empty when nothing sets it.
    pub author: Entry,
    /// The name used when `author` is empty: the system user's.
    pub author_default: String,
    /// Whether nudo starts a local nudod when it needs one: `true` or `false`.
    pub autostart: Entry,
    /// The names of the themes that load.
    pub themes: Vec<String>,
}

impl Snapshot {
    pub fn entry(&self, setting: Setting) -> &Entry {
        match setting {
            Setting::Theme => &self.theme,
            Setting::Density => &self.density,
            Setting::Icons => &self.icons,
            Setting::Blink => &self.blink,
            Setting::StagePill => &self.stage_pill,
            Setting::KeyHints => &self.key_hints,
            Setting::Lang => &self.lang,
            Setting::Server => &self.server,
            Setting::BackupDir => &self.backup_dir,
            Setting::Author => &self.author,
            Setting::Autostart => &self.autostart,
        }
    }

    /// The values the row can take, in order.
    pub fn choices(&self, setting: Setting) -> Vec<String> {
        match setting {
            Setting::Theme => self.themes.clone(),
            Setting::Density => Density::ALL.map(|d| d.as_str().to_owned()).to_vec(),
            Setting::Icons
            | Setting::Blink
            | Setting::StagePill
            | Setting::KeyHints
            | Setting::Autostart => vec!["true".to_owned(), "false".to_owned()],
            Setting::Lang => std::iter::once(String::new())
                .chain(crate::i18n::LANGUAGES.map(|(tag, _)| tag.to_owned()))
                .collect(),
            Setting::Server | Setting::BackupDir | Setting::Author => Vec::new(),
        }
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
            icons: Entry {
                value: "true".into(),
                source: Source::Env,
            },
            blink: Entry {
                value: "true".into(),
                source: Source::Default,
            },
            stage_pill: Entry {
                value: "false".into(),
                source: Source::File,
            },
            key_hints: Entry {
                value: "true".into(),
                source: Source::Env,
            },
            server: Entry {
                value: "http://127.0.0.1:8443".into(),
                source: Source::File,
            },
            lang: Entry::default(),
            backup_dir: Entry::default(),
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
            Setting::Theme => Some(Setting::Density),
            Setting::Density => Some(Setting::Icons),
            Setting::Icons => Some(Setting::Blink),
            Setting::Blink => Some(Setting::StagePill),
            Setting::StagePill => Some(Setting::KeyHints),
            Setting::KeyHints => Some(Setting::Lang),
            Setting::Lang => Some(Setting::Server),
            Setting::Server => Some(Setting::BackupDir),
            Setting::BackupDir => Some(Setting::Author),
            Setting::Author => Some(Setting::Autostart),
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
    fn stepping_wraps_in_both_directions() {
        let s = snapshot();
        assert_eq!(s.stepped(Setting::Theme, 1).as_deref(), Some("mono"));
        assert_eq!(s.stepped(Setting::Theme, -1).as_deref(), Some("mono"));
        assert_eq!(s.stepped(Setting::Density, 1).as_deref(), Some("compact"));
        assert_eq!(s.stepped(Setting::Icons, 1).as_deref(), Some("false"));
        assert_eq!(s.stepped(Setting::Blink, 1).as_deref(), Some("false"));
        assert_eq!(s.stepped(Setting::StagePill, 1).as_deref(), Some("true"));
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
