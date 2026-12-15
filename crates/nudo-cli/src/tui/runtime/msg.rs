//! What the event loop takes in from the threads in the background, as messages. What
//! the user does is a [`Msg`](crate::tui::shared::msg::Msg), in `shared/msg.rs`.
//!
//! [`BgMsg`] is what the threads in the background send: the worker's answers, the live
//! stream's events, the places `--follow` reads and the settings that reload. They all
//! come through one channel, [`Background`], which the event loop drains each time it
//! wakes up. Keys are not among them: they are read on the loop's own thread, so that
//! `$EDITOR` gets them while it runs.

use std::sync::mpsc::{self, Receiver, Sender};

use nudo_core::project::ProjectIdentity;

use super::live::LiveEvent;
use super::settings::Settings;
use super::update_check::Checked;
use super::worker::Response;

/// Something a thread in the background sent the event loop.
#[derive(Debug)]
pub(in crate::tui) enum BgMsg {
    /// The worker's answer to a request, or the news that its thread ended.
    Worker(Response),
    /// An event of the live stream.
    Live(LiveEvent),
    /// The place `--follow` read.
    Follow(ProjectIdentity),
    /// What the config file and the themes folder say after a change, or why they could
    /// not be read (ADR 0047).
    Settings(Result<Settings, String>),
    /// What the check for a newer version found (ADR 0161).
    Update(Checked),
    /// The version of the binary on disk, when it was replaced while the TUI ran and is not
    /// the one running; `None` when it said nothing usable.
    Installed(Option<String>),
}

impl From<Response> for BgMsg {
    fn from(response: Response) -> Self {
        Self::Worker(response)
    }
}

impl From<LiveEvent> for BgMsg {
    fn from(event: LiveEvent) -> Self {
        Self::Live(event)
    }
}

impl From<ProjectIdentity> for BgMsg {
    fn from(identity: ProjectIdentity) -> Self {
        Self::Follow(identity)
    }
}

impl From<Result<Settings, String>> for BgMsg {
    fn from(settings: Result<Settings, String>) -> Self {
        Self::Settings(settings)
    }
}

impl From<Checked> for BgMsg {
    fn from(checked: Checked) -> Self {
        Self::Update(checked)
    }
}

impl From<Option<String>> for BgMsg {
    fn from(installed: Option<String>) -> Self {
        Self::Installed(installed)
    }
}

/// The one channel the threads in the background send through. It keeps a sender of its
/// own, so it never disconnects while the loop holds it: a thread that ends says so with a
/// message ([`Response::Gone`]), and the threads that outlive the loop stop at their next
/// send, once the loop has dropped this.
pub(in crate::tui) struct Background {
    tx: Sender<BgMsg>,
    rx: Receiver<BgMsg>,
}

impl Background {
    pub(in crate::tui) fn channel() -> Self {
        let (tx, rx) = mpsc::channel();
        Self { tx, rx }
    }

    /// A sender for one more thread.
    pub(in crate::tui) fn sender(&self) -> Sender<BgMsg> {
        self.tx.clone()
    }

    /// The next message that came, if any. What one thread sends comes in the order it
    /// sent it.
    pub(in crate::tui) fn try_recv(&self) -> Option<BgMsg> {
        self.rx.try_recv().ok()
    }
}
