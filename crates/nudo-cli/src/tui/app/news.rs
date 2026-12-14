//! The release notes after an update: opening them by themselves when the TUI starts on a
//! version that has some, on request with `w`, and the last version whose notes were shown,
//! which `tui.json` keeps.

use super::{App, Modal};
use crate::tui::components::news::News;
use crate::tui::shared::news::{self, RELEASES, Release, Start};

impl App {
    /// What the last run showed the notes of, as `tui.json` has it; empty on the first run.
    pub fn news_seen(&self) -> &str {
        &self.news_seen
    }

    /// Sets what `tui.json` had, or what a dialog that closed told about.
    pub fn set_news_seen(&mut self, version: String) {
        self.news_seen = version;
    }

    /// Does at start what the notes of `table` ask for, with `current` the version running and
    /// `opens` whether this build may open the dialog by itself (see [`news::at_start`]).
    pub fn start_news(&mut self, table: &[Release], current: &str, opens: bool) {
        match news::at_start(table, &self.news_seen, current, opens) {
            Start::Nothing => {}
            Start::Remember(version) => self.news_seen = version,
            Start::Show(sections, version) => {
                self.open(Modal::News(News::new(sections, Some(version))));
            }
        }
    }

    /// Opens the notes of the latest version that has some, on request: it remembers nothing.
    pub fn open_news(&mut self) {
        self.open_news_of(RELEASES, nudo_core::VERSION);
    }

    /// [`Self::open_news`] for the notes of `table` and the running version `current`.
    pub fn open_news_of(&mut self, table: &[Release], current: &str) {
        self.open(Modal::News(News::new(news::latest(table, current), None)));
    }
}
