//! What the TUI knows of newer versions of nudo: the latest one heard of and when it was
//! last asked about, which `tui.json` keeps, and the notice built from them (ADR 0161).

use super::App;
use super::Modal;
use crate::tui::components::confirm::Confirm;
use crate::tui::components::versions::Versions;
use crate::tui::shared::effect::Effect;
use crate::tui::shared::update::{Notice, NoticeKind, Update};
use crate::tui::shared::versions::Report;

impl App {
    /// What is known of newer versions.
    pub fn update(&self) -> &Update {
        &self.update
    }

    /// Sets what `tui.json` had, with the check on or off for this run.
    pub fn set_update(&mut self, update: Update) {
        self.update = update;
    }

    /// Whether to start a check now, and marks it as on its way when so; see
    /// [`Update::start`].
    pub fn start_update_check(&mut self, now: i64) -> bool {
        self.update.start(now)
    }

    /// Keeps what a check found; see [`Update::record`].
    pub fn record_update(&mut self, found: Option<String>, at: i64) {
        self.update.record(found, at);
    }

    /// Keeps the version the binary on disk turned out to be, or forgets it with `None`:
    /// nudo was updated while this TUI was open (ADR 0167).
    pub fn set_installed(&mut self, version: Option<String>) {
        self.installed = version;
    }

    /// The notice for the header: the version already installed on disk, if the binary was
    /// replaced under this TUI, else a newer release when one is known.
    pub fn update_notice(&self) -> Option<Notice> {
        match &self.installed {
            Some(version) => Some(Notice {
                version: version.clone(),
                kind: NoticeKind::Installed,
            }),
            None => self.update.notice(nudo_core::VERSION),
        }
    }

    /// Opens the dialog of the versions of nudo and nudod, with or without a notice.
    pub fn open_versions(&mut self) {
        let chrome = self.chrome();
        let report = Report::new(
            nudo_core::VERSION,
            chrome.server_info().as_ref(),
            chrome.server_is_local(),
            &self.update,
        )
        .with_installed(self.installed.clone());
        self.open(Modal::Versions(Versions::new(report)));
    }

    /// Asks whether to update now, saying how many unsaved drafts that costs: the new
    /// nudo starts from the view and the selected task only (ADR 0167).
    pub fn ask_upgrade(&mut self) {
        let drafts = self.session().drafts().count();
        let message = if drafts == 0 {
            fl!("tui-confirm-upgrade")
        } else {
            fl!("tui-confirm-upgrade-drafts", count = drafts)
        };
        self.open(Modal::Confirm(Confirm::plain(message, Effect::Upgrade)));
    }

    /// Asks whether to start nudo again, which was updated by someone else, saying how many
    /// unsaved drafts that costs (ADR 0167).
    pub fn ask_relaunch(&mut self) {
        let drafts = self.session().drafts().count();
        let message = if drafts == 0 {
            fl!("tui-confirm-relaunch")
        } else {
            fl!("tui-confirm-relaunch-drafts", count = drafts)
        };
        self.open(Modal::Confirm(Confirm::plain(message, Effect::Relaunch)));
    }
}
