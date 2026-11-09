//! Stand-ins, for tests only, for the state that the event loop, the worker, a job or the
//! settings set on [`App`] and that no key reaches. Tests go through them instead of
//! writing the fields, so that hiding or moving a field (T12, #414) changes this file
//! and not the tests. Each one does what the production line it names does, and nothing
//! more: none checks that the state makes sense, so that a test can draw any state.

use std::time::Instant;

use super::{App, Live, LoadState, Mode, SectionKey, View};
use crate::tui::theme::Theme;

impl App {
    /// What the worker sets while the data loads: `Loading`, then `Ready`, `Failed` or
    /// `Stopped` (`Worker::poll` and `Worker::loaded`, `worker.rs`).
    pub(in crate::tui) fn set_load_state(&mut self, state: LoadState) {
        self.load_state = state;
    }

    /// What the event loop sets from the live connection (`LiveEvent::Connected` and
    /// `LiveEvent::Disconnected`, `on_live` in `tui/event_loop.rs`).
    pub(in crate::tui) fn set_live(&mut self, live: Live) {
        self.live = live;
    }

    /// What the worker sets from the health check of each connection (`Response::Health`,
    /// `worker.rs`). Unlike there, it needs no live connection.
    pub(in crate::tui) fn set_server_version(&mut self, version: Option<&str>) {
        self.server_version = version.map(String::from);
    }

    /// What `tui::run` sets from the terminal's background before the first frame.
    pub(in crate::tui) fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// What `tui::run` sets from the `tui.icons` setting.
    pub(in crate::tui) fn set_icons(&mut self, icons: bool) {
        self.icons = icons;
    }

    /// What `tui::run` sets from where the server runs.
    pub(in crate::tui) fn set_server_is_local(&mut self, local: bool) {
        self.server_is_local = local;
    }

    /// What `tui::run` sets from the sidebar choice saved by the last session.
    pub(in crate::tui) fn set_sidebar(&mut self, shown: bool) {
        self.sidebar = shown;
    }

    /// What the event loop sets at every frame from the terminal's width
    /// (`width >= ui::SIDEBAR_MIN_WIDTH`, `tui/event_loop.rs`).
    pub(in crate::tui) fn set_sidebar_fits(&mut self, fits: bool) {
        self.sidebar_fits = fits;
    }

    /// Opens a view as every key and click for one does (`set_view`), for the views no
    /// single key opens.
    pub(in crate::tui) fn open_view(&mut self, view: View) {
        self.set_view(view);
    }

    /// What a job's `confirm_delete` outcome does: asks the question (`job::finish`).
    pub(in crate::tui) fn ask(&mut self, question: Mode) {
        self.mode = question;
    }

    /// What `tick` sets once a write has taken `SLOW_WRITE`. Going there through
    /// `set_work` and `tick` would also start the spinner and the logo.
    pub(in crate::tui) fn set_slow_write(&mut self, slow: bool) {
        self.slow_write = slow;
    }

    /// Makes the search that waits for typing to stop due now: `Worker::poll` reads the
    /// clock itself, so no later instant can be passed to it.
    pub(in crate::tui) fn make_search_due(&mut self) {
        self.search_at = Some(Instant::now());
    }

    /// Folds or unfolds a section as space on its header does (`toggle_section`), for a
    /// section that is not on screen.
    pub(in crate::tui) fn fold_section(&mut self, key: SectionKey) {
        self.toggle_section(key);
    }
}
