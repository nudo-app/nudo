//! What the versions dialog says (ADR 0163): the versions of `nudo` and `nudod`, the command
//! that updates them (`nudo upgrade`, ADR 0167) and what to do when the server speaks another API level than this
//! client. A pure function of what the TUI knows; the dialog only draws it.

use std::cmp::Ordering;

use super::update::Update;
use crate::latest_release::{clean, shown};

/// What updates nudo and nudod, whichever way they were installed.
pub const UPGRADE_COMMAND: &str = "nudo upgrade";

/// What the server said of itself in `/health`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerInfo {
    /// Its API level, which decides whether it is compatible (ADR 0051).
    pub api: u32,
    /// Its semver, as it reports it, which is only shown.
    pub version: String,
}

/// How the server's API level stands against this client's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mismatch {
    /// Same level, same version, or nothing to say.
    None,
    /// Same level but another version: informational only.
    Differs,
    /// An older server on this machine: update it, then restart it.
    ServerOlderLocal,
    /// An older server somewhere else: it is updated where it runs.
    ServerOlderRemote,
    /// A newer server: update this `nudo`.
    ServerNewer,
    /// Not connected, so nothing is known of the server.
    Unknown,
}

/// The version of a program and the newer one that is known, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The version running, as `X.Y.Z[-pre]` without the build (ADR 0169); `None` when it is
    /// not known.
    pub running: Option<String>,
    /// A newer release.
    pub newer: Option<String>,
}

/// Everything the dialog says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub nudo: Row,
    pub nudod: Row,
    pub mismatch: Mismatch,
    /// What to run to update, when there is something to update and it is known how.
    pub command: Option<String>,
    /// The version already installed on disk, when this nudo was updated by someone else
    /// while it ran: there is nothing to run, only to start nudo again (ADR 0167).
    pub installed: Option<String>,
}

impl Report {
    /// The report for this `nudo` at version `nudo`, against the `server` if connected and
    /// whether that one runs on this machine, given what is known of newer versions.
    pub fn new(nudo: &str, server: Option<&ServerInfo>, local: bool, update: &Update) -> Self {
        let mismatch = mismatch(nudo, server, local);
        let nudo_newer = update.newer_than(nudo);
        let nudod_newer = server.and_then(|s| update.newer_than(&s.version));
        let wanted = nudo_newer.is_some()
            || matches!(mismatch, Mismatch::ServerOlderLocal | Mismatch::ServerNewer);
        Self {
            nudo: Row {
                running: Some(shown(nudo)),
                newer: nudo_newer,
            },
            nudod: Row {
                running: server.map(|s| shown(&s.version)),
                newer: nudod_newer,
            },
            mismatch,
            command: update
                .command()
                .filter(|_| wanted)
                .map(|_| UPGRADE_COMMAND.to_owned()),
            installed: None,
        }
    }

    /// Says that `version` is already installed on disk. What `nudo upgrade` would fetch is
    /// there already, so the dialog stops offering the command.
    pub fn with_installed(mut self, version: Option<String>) -> Self {
        if version.is_some() {
            self.command = None;
            self.nudo.newer = None;
        }
        self.installed = version;
        self
    }
}

/// How the server stands against this client: by API level, as ADR 0051 says, and, for the
/// same level, by version.
fn mismatch(nudo: &str, server: Option<&ServerInfo>, local: bool) -> Mismatch {
    let Some(server) = server else {
        return Mismatch::Unknown;
    };
    match server.api.cmp(&nudo_core::api::API_VERSION) {
        Ordering::Less if local => Mismatch::ServerOlderLocal,
        Ordering::Less => Mismatch::ServerOlderRemote,
        Ordering::Greater => Mismatch::ServerNewer,
        Ordering::Equal if clean(&server.version) == clean(nudo) => Mismatch::None,
        Ordering::Equal => Mismatch::Differs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::install_channel::Channel;

    const API: u32 = nudo_core::api::API_VERSION;

    fn server(api: u32, version: &str) -> ServerInfo {
        ServerInfo {
            api,
            version: version.into(),
        }
    }

    fn update(latest: &str) -> Update {
        Update::new(latest.into(), 1, Some(Channel::Homebrew)).with_nudod(true)
    }

    fn report(server: Option<&ServerInfo>, local: bool, latest: &str) -> Report {
        Report::new("0.2.0+abc1234", server, local, &update(latest))
    }

    #[test]
    fn the_api_level_decides_the_mismatch_and_where_the_server_runs_the_advice() {
        let cases = [
            (API - 1, true, Mismatch::ServerOlderLocal),
            (API - 1, false, Mismatch::ServerOlderRemote),
            (API + 1, true, Mismatch::ServerNewer),
            (API + 1, false, Mismatch::ServerNewer),
            (API, true, Mismatch::None),
            (API, false, Mismatch::None),
        ];
        for (api, local, expected) in cases {
            let info = server(api, "0.2.0");
            assert_eq!(
                report(Some(&info), local, "").mismatch,
                expected,
                "{api} {local}"
            );
        }
    }

    #[test]
    fn the_same_level_with_another_version_is_only_informational() {
        let info = server(API, "0.1.0");
        let report = report(Some(&info), true, "");
        assert_eq!(report.mismatch, Mismatch::Differs);
        assert_eq!(report.command, None);
    }

    #[test]
    fn the_build_is_not_shown_and_does_not_make_the_versions_differ() {
        let info = server(API, "0.2.0+def5678");
        let report = report(Some(&info), true, "");
        assert_eq!(report.nudo.running.as_deref(), Some("0.2.0"));
        assert_eq!(report.nudod.running.as_deref(), Some("0.2.0"));
        assert_eq!(report.mismatch, Mismatch::None);
    }

    #[test]
    fn a_pre_release_keeps_its_suffix() {
        let info = server(API, "0.3.0-rc.1+abc");
        let report = super::Report::new("0.3.0-rc.1+abc", Some(&info), true, &update(""));
        assert_eq!(report.nudo.running.as_deref(), Some("0.3.0-rc.1"));
        assert_eq!(report.nudod.running.as_deref(), Some("0.3.0-rc.1"));
    }

    #[test]
    fn without_a_connection_the_server_is_unknown() {
        let report = report(None, true, "");
        assert_eq!(report.mismatch, Mismatch::Unknown);
        assert_eq!(report.nudod.running, None);
        assert_eq!(report.nudo.running.as_deref(), Some("0.2.0"));
    }

    #[test]
    fn a_newer_release_shows_for_each_program_and_brings_the_command() {
        let info = server(API, "0.2.0");
        let report = report(Some(&info), true, "99.0.0");
        assert_eq!(report.nudo.newer.as_deref(), Some("99.0.0"));
        assert_eq!(report.nudod.newer.as_deref(), Some("99.0.0"));
        assert_eq!(report.command.as_deref(), Some("nudo upgrade"));
    }

    #[test]
    fn a_current_server_beside_a_nudo_with_news_is_not_newer() {
        let info = server(API, "99.0.0");
        let report = report(Some(&info), true, "99.0.0");
        assert_eq!(report.nudod.newer, None);
        assert_eq!(report.nudo.newer.as_deref(), Some("99.0.0"));
    }

    #[test]
    fn a_server_that_needs_nudo_updated_brings_the_command_without_news() {
        let info = server(API + 1, "9.0.0");
        let report = report(Some(&info), false, "");
        assert_eq!(report.command.as_deref(), Some("nudo upgrade"));
        let info = server(API - 1, "0.1.0");
        assert!(
            super::Report::new("0.2.0", Some(&info), true, &update(""))
                .command
                .is_some()
        );
    }

    #[test]
    fn a_remote_older_server_has_no_command_here() {
        let info = server(API - 1, "0.1.0");
        assert_eq!(report(Some(&info), false, "").command, None);
    }

    #[test]
    fn with_nothing_to_update_there_is_no_command() {
        let info = server(API, "0.2.0");
        assert_eq!(report(Some(&info), true, "0.2.0").command, None);
    }

    #[test]
    fn an_unknown_channel_has_no_command() {
        let update = Update::new("99.0.0".into(), 1, Some(Channel::Unknown));
        let report = Report::new("0.2.0", None, true, &update);
        assert_eq!(report.command, None);
        assert_eq!(report.nudo.newer, None);
    }
}
