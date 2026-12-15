//! What the TUI knows of newer versions of nudo: the latest one heard of and when it was
//! last asked about, which `tui.json` keeps, and the notice built from them (ADR 0161).

use super::App;
use super::Modal;
use crate::tui::components::confirm::Confirm;
use crate::tui::components::versions::Versions;
use crate::tui::shared::effect::Effect;
use crate::tui::shared::update::{Notice, Update};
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

    /// Keeps what a check found; see [`Update::record`].
    pub fn record_update(&mut self, found: Option<String>, at: i64) {
        self.update.record(found, at);
    }

    /// The notice for the header, when a newer version is known.
    pub fn update_notice(&self) -> Option<Notice> {
        self.update.notice(nudo_core::VERSION)
    }

    /// Opens the dialog of the versions of nudo and nudod, with or without a notice
    /// (ADR 0163).
    pub fn open_versions(&mut self) {
        let chrome = self.chrome();
        let report = Report::new(
            nudo_core::VERSION,
            chrome.server_info().as_ref(),
            chrome.server_is_local(),
            &self.update,
        );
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
}
