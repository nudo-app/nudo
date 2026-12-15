//! Whether a newer version of nudo exists, and what to tell the user about it (ADR 0161).
//!
//! Everything here is a pure function of what was last learned and the clock; asking GitHub
//! is the runtime's (`runtime/update_check.rs`). The header says the version; the versions
//! dialog (ADR 0163) says the command that updates it, by how this `nudo` was installed.
//! Nothing here installs anything.

use semver::Version;
use serde::Deserialize;

use crate::install_channel::Channel;

/// How long a check stays good, in seconds: at most one request a day.
pub const EVERY_SECS: i64 = 24 * 60 * 60;

/// Where the latest release is asked for.
pub const LATEST_URL: &str = "https://api.github.com/repos/nudo-app/nudo/releases/latest";

/// The installer to run again, for the dist installer channel.
const INSTALLER_SH: &str =
    "https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.sh";
const INSTALLER_PS1: &str =
    "https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.ps1";
/// Where both installer scripts are, for PowerShell, which does not expand a brace pattern.
const RELEASES_PAGE: &str = "https://github.com/nudo-app/nudo/releases/latest";
/// The installers of both binaries as a shell brace pattern, to keep the line short.
const INSTALLERS_SH: &str =
    "https://github.com/nudo-app/nudo/releases/latest/download/{nudo,nudod}-installer.sh";

/// What the TUI knows about newer versions: the latest it heard of and when it last asked,
/// both kept in `tui.json`. `channel` is `None` when checking is off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    latest: String,
    checked_at: i64,
    channel: Option<Channel>,
    /// Whether a `nudod` is installed beside this `nudo`, which Homebrew updates with it.
    nudod: bool,
    /// How this `nudo` was installed, whether or not checking is on, for the versions
    /// dialog: `None` when it is not known.
    installed_by: Option<Channel>,
}

impl Update {
    /// What `tui.json` had. `channel` is how this `nudo` was installed, or `None` when the
    /// check is off or the channel is unknown: then nothing is asked and nothing is shown.
    pub fn new(latest: String, checked_at: i64, channel: Option<Channel>) -> Self {
        Self {
            latest,
            checked_at,
            channel: channel.filter(|c| *c != Channel::Unknown),
            nudod: false,
            installed_by: channel.filter(|c| *c != Channel::Unknown),
        }
    }

    /// Says how this `nudo` was installed even when checking is off, so that the versions
    /// dialog can still name the command that updates it.
    pub fn installed_by(mut self, channel: Channel) -> Self {
        self.installed_by = Some(channel).filter(|c| *c != Channel::Unknown);
        self
    }

    /// Says whether a `nudod` is installed beside this `nudo`: the Homebrew command then
    /// names it too, as both are linked into the same `bin`.
    pub fn with_nudod(mut self, nudod: bool) -> Self {
        self.nudod = nudod;
        self
    }

    /// The latest version heard of, as written; empty when none.
    pub fn latest(&self) -> &str {
        &self.latest
    }

    /// When it last asked, in seconds since the epoch; 0 when it never did.
    pub fn checked_at(&self) -> i64 {
        self.checked_at
    }

    /// Whether to ask GitHub now: checking is on and the last answer is a day old, or
    /// from the future (the clock was set back).
    pub fn is_due(&self, now: i64) -> bool {
        self.channel.is_some()
            && (now < self.checked_at || now.saturating_sub(self.checked_at) >= EVERY_SECS)
    }

    /// Keeps what a check found: the new latest version, or, when it failed, the old one
    /// with the time, so that the next try is a day away either way.
    pub fn record(&mut self, found: Option<String>, at: i64) {
        if let Some(latest) = found {
            self.latest = latest;
        }
        self.checked_at = at;
    }

    /// The latest version, as `X.Y.Z`, when it is newer than `current` and checking is on.
    pub fn newer_than(&self, current: &str) -> Option<String> {
        self.channel?;
        if !is_newer(&self.latest, current) {
            return None;
        }
        Some(clean(&self.latest)?.to_string())
    }

    /// The notice to show while the version running is `current`: only when the latest
    /// version is newer and checking is on.
    pub fn notice(&self, current: &str) -> Option<Notice> {
        self.newer_than(current).map(|version| Notice { version })
    }

    /// The command that updates this `nudo`, and the `nudod` beside it if there is one, by
    /// how it was installed; `None` when that is not known.
    pub fn command(&self) -> Option<String> {
        Some(command(self.installed_by?, cfg!(windows), self.nudod))
    }
}

/// A newer version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The semver, as `X.Y.Z`.
    pub version: String,
}

/// The command that updates a `nudo` installed through `channel`.
pub fn command(channel: Channel, windows: bool, nudod: bool) -> String {
    match channel {
        Channel::Homebrew if nudod => "brew upgrade nudo nudod".to_owned(),
        Channel::Homebrew => "brew upgrade nudo".to_owned(),
        Channel::Crates if nudod => "cargo install nudo nudod --locked".to_owned(),
        Channel::Crates => "cargo install nudo --locked".to_owned(),
        Channel::DistInstaller | Channel::Unknown if nudod => fl!(
            "tui-update-installers",
            url = if windows {
                RELEASES_PAGE
            } else {
                INSTALLERS_SH
            }
        ),
        Channel::DistInstaller | Channel::Unknown => fl!(
            "tui-update-installer",
            url = if windows { INSTALLER_PS1 } else { INSTALLER_SH }
        ),
    }
}

/// The version of a tag or a version string, without a leading `v` or `+build`.
pub fn clean(text: &str) -> Option<Version> {
    let text = text.trim();
    let text = text.strip_prefix('v').unwrap_or(text);
    let mut version = Version::parse(text).ok()?;
    version.build = semver::BuildMetadata::EMPTY;
    Some(version)
}

/// Whether `latest` is a newer release than `current`. A pre-release is never newer than
/// the same version's release, and what cannot be read is not newer.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (clean(latest), clean(current)) {
        (Some(latest), Some(current)) => latest.pre.is_empty() && latest > current,
        _ => false,
    }
}

/// The part of GitHub's answer that matters.
#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// The version `releases/latest` answered with, or `None` for anything else.
pub fn parse_latest(body: &str) -> Option<String> {
    let release: Release = serde_json::from_str(body).ok()?;
    clean(&release.tag_name).map(|version| version.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(latest: &str, checked_at: i64) -> Update {
        Update::new(latest.into(), checked_at, Some(Channel::Homebrew))
    }

    #[test]
    fn a_check_is_due_once_a_day() {
        let known = update("", 1_000);
        assert!(!known.is_due(1_000));
        assert!(!known.is_due(1_000 + EVERY_SECS - 1));
        assert!(known.is_due(1_000 + EVERY_SECS));
        assert!(update("", 0).is_due(EVERY_SECS), "never asked");
    }

    #[test]
    fn a_clock_set_back_asks_again() {
        assert!(update("", 5_000).is_due(100));
    }

    #[test]
    fn nothing_is_due_with_the_check_off_or_the_channel_unknown() {
        assert!(!Update::new(String::new(), 0, None).is_due(i64::MAX));
        let unknown = Update::new(String::new(), 0, Some(Channel::Unknown));
        assert!(!unknown.is_due(i64::MAX));
        assert!(unknown.notice("0.1.0").is_none());
    }

    #[test]
    fn a_failed_check_keeps_the_latest_and_waits_a_day() {
        let mut known = update("0.4.0", 10);
        known.record(None, 500);
        assert_eq!((known.latest(), known.checked_at()), ("0.4.0", 500));
        known.record(Some("0.5.0".into()), 900);
        assert_eq!((known.latest(), known.checked_at()), ("0.5.0", 900));
    }

    #[test]
    fn only_a_newer_release_is_news() {
        assert!(is_newer("0.3.0", "0.2.0"));
        assert!(is_newer("v0.3.0", "0.2.0+abc1234"));
        assert!(!is_newer("0.2.0", "0.2.0+abc1234"), "equal");
        assert!(!is_newer("0.1.9", "0.2.0"), "the local one is newer");
        assert!(!is_newer("0.3.0-rc.1", "0.2.0"), "a pre-release");
        assert!(!is_newer("nonsense", "0.2.0"));
        assert!(!is_newer("", "0.2.0"));
    }

    #[test]
    fn the_notice_names_the_version_and_the_command_comes_apart() {
        let notice = update("0.3.0", 1).notice("0.2.0+abc").unwrap();
        assert_eq!(notice.version, "0.3.0");
        assert_eq!(
            update("0.3.0", 1).command().as_deref(),
            Some("brew upgrade nudo")
        );
        assert_eq!(update("0.2.0", 1).notice("0.2.0+abc"), None);
        assert_eq!(update("", 1).notice("0.2.0"), None);
    }

    #[test]
    fn homebrew_updates_nudod_too_when_it_is_installed() {
        assert_eq!(
            command(Channel::Homebrew, false, true),
            "brew upgrade nudo nudod"
        );
        assert_eq!(
            command(Channel::Homebrew, false, false),
            "brew upgrade nudo"
        );
        let with = update("0.3.0", 1).with_nudod(true);
        assert_eq!(with.command().as_deref(), Some("brew upgrade nudo nudod"));
    }

    #[test]
    fn every_channel_names_nudod_when_it_is_installed() {
        assert_eq!(
            command(Channel::Crates, false, true),
            "cargo install nudo nudod --locked"
        );
        let both = command(Channel::DistInstaller, false, true);
        assert!(both.contains("{nudo,nudod}-installer.sh"), "{both}");
        let both = command(Channel::DistInstaller, true, true);
        assert!(both.contains(RELEASES_PAGE), "{both}");
        assert!(!both.contains('{'), "{both}");
        assert_ne!(both, command(Channel::DistInstaller, true, false));
        for channel in [Channel::Crates, Channel::DistInstaller] {
            let with = Update::new("0.3.0".into(), 1, Some(channel)).with_nudod(true);
            assert_eq!(
                with.command().unwrap(),
                command(channel, cfg!(windows), true)
            );
        }
    }

    #[test]
    fn the_command_is_known_with_checking_off_but_not_for_an_unknown_channel() {
        let off = Update::new("0.3.0".into(), 1, None).installed_by(Channel::Crates);
        assert_eq!(
            off.command().as_deref(),
            Some("cargo install nudo --locked")
        );
        assert_eq!(off.newer_than("0.2.0"), None, "checking is off");
        let unknown = Update::new(String::new(), 1, None).installed_by(Channel::Unknown);
        assert_eq!(unknown.command(), None);
        assert_eq!(
            update("0.3.0", 1).newer_than("0.2.0").as_deref(),
            Some("0.3.0")
        );
    }

    #[test]
    fn a_hugely_negative_last_check_does_not_overflow() {
        assert!(update("", i64::MIN).is_due(i64::MAX));
    }

    #[test]
    fn each_channel_has_its_command() {
        assert_eq!(
            command(Channel::Crates, false, false),
            "cargo install nudo --locked"
        );
        assert!(command(Channel::DistInstaller, false, false).contains("nudo-installer.sh"));
        assert!(command(Channel::DistInstaller, true, false).contains("nudo-installer.ps1"));
    }

    #[test]
    fn the_answer_of_github_is_read_for_its_tag() {
        assert_eq!(
            parse_latest(r#"{"tag_name": "v0.3.0", "name": "x"}"#).as_deref(),
            Some("0.3.0")
        );
        assert_eq!(
            parse_latest(r#"{"tag_name": "0.3.1"}"#).as_deref(),
            Some("0.3.1")
        );
        assert_eq!(parse_latest(r#"{"message": "Not Found"}"#), None);
        assert_eq!(parse_latest(r#"{"tag_name": "latest"}"#), None);
        assert_eq!(parse_latest("<html>"), None);
    }
}
