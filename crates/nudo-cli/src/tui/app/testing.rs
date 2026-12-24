//! For tests only: stand-ins for state that the event loop, the worker or the clock set on
//! [`App`] in a way no test can reach directly, and reads that only tests need. The
//! settings, the terminal's width, the load state and the connection have setters of their
//! own in `app.rs`, which production uses too. Each stand-in does what the production line
//! it names does, and nothing more: none checks that the state makes sense, so that a test
//! can draw any state.

use std::time::Instant;

use nudo_core::model::TaskId;

use super::{App, Live, SectionKey};

impl App {
    /// What the event loop sets from the live connection (`LiveEvent::Connected` and
    /// `LiveEvent::Disconnected`, `on_live` in `tui/runtime/event_loop.rs`).
    pub(in crate::tui) fn set_live(&mut self, live: Live) {
        self.chrome.set_live(live);
    }

    /// What the worker sets from the health check of each connection (`Response::Health`,
    /// `worker.rs`). Unlike there, it needs no live connection.
    pub(in crate::tui) fn set_server_api(&mut self, api: Option<u32>) {
        self.chrome.set_server_api(api);
    }

    /// The version the server reported, like [`Self::set_server_api`].
    pub(in crate::tui) fn set_server_version(&mut self, version: Option<&str>) {
        self.chrome.set_server_version(version.map(str::to_owned));
    }

    /// What `tick` sets once a write has taken `SLOW_WRITE`. Going there through
    /// `set_work` and `tick` would also start the spinner and the logo.
    pub(in crate::tui) fn set_slow_write(&mut self, slow: bool) {
        self.chrome.set_slow_write(slow);
    }

    /// The blink phase of the frame, without the clock that leads to it.
    pub(in crate::tui) fn set_blink_phase(&mut self, phase: crate::tui::shared::anim::BlinkPhase) {
        self.chrome.set_blink_phase(phase);
    }

    /// Makes the search that waits for typing to stop due now: `Worker::send_due` reads the
    /// clock itself, so no later instant can be passed to it.
    pub(in crate::tui) fn make_search_due(&mut self) {
        self.search.send_at(Instant::now());
    }

    /// Folds or unfolds a section as space on its header does (`toggle_section`), for a
    /// section that is not on screen.
    pub(in crate::tui) fn fold_section(&mut self, key: SectionKey) {
        self.toggle_section(key);
    }

    /// Older completed tasks of the view still on the server, as the Completed header
    /// counts them.
    pub(in crate::tui) fn older_not_loaded(&self) -> u64 {
        self.list.older_not_loaded(&self.data)
    }

    /// The parent of the open task, when the view lists it.
    pub fn parent_in_view(&self) -> Option<TaskId> {
        let parent = self.open_task()?.parent_id?;
        self.list.shows(parent).then_some(parent)
    }
}
