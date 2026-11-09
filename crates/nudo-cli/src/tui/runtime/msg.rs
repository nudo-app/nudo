//! What the event loop takes in, as messages.
//!
//! [`Msg`] is what the user does, one message per terminal event that means something: a
//! key, a click, a drag or a turn of the wheel, or pasted text. The event loop reads each
//! event with [`read`] and queues the message in the
//! [`InputQueue`](super::worker::InputQueue), which hands it to
//! [`update`](crate::tui::update::update) as soon as it can go through.
//!
//! [`BgMsg`] is what the threads in the background send: the worker's answers, the live
//! stream's events and the places `--follow` reads. They all come through one channel,
//! [`Background`], which the event loop drains each time it wakes up. Keys are not among
//! them: they are read on the loop's own thread, so that `$EDITOR` gets them while it runs.

use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;

use nudo_core::project::ProjectIdentity;
use ratatui::crossterm::event::{
    Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind,
};

use super::live::LiveEvent;
use super::worker::Response;

/// Something the user did, for [`crate::tui::update::update`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    /// A key pressed.
    Key(KeyEvent),
    /// A click, a drag or the wheel, with when it came: a click held behind a write still
    /// tells a double click by the time it came, not by the time it goes through.
    Mouse(MouseEvent, Instant),
    /// Text pasted into the terminal.
    Paste(String),
}

/// What a terminal event is to the event loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Read {
    /// Nothing: pointer moves come by the hundred and mean nothing.
    Ignore,
    /// A new frame, as the screen may change (a resize), and nothing else.
    Redraw,
    /// A new frame, and a message for the input queue.
    Msg(Msg),
}

/// Reads a terminal event that came at `now`.
pub fn read(event: Event, now: Instant) -> Read {
    match event {
        Event::Mouse(mouse) if counts(mouse.kind) => Read::Msg(Msg::Mouse(mouse, now)),
        Event::Mouse(_) => Read::Ignore,
        Event::Paste(text) => Read::Msg(Msg::Paste(text)),
        Event::Key(key) if key.kind == KeyEventKind::Press => Read::Msg(Msg::Key(key)),
        _ => Read::Redraw,
    }
}

/// Whether a mouse event means something: clicks reach the panels, dragging selects text in
/// the detail and the wheel scrolls the panel under the pointer.
fn counts(kind: MouseEventKind) -> bool {
    matches!(
        kind,
        MouseEventKind::Down(MouseButton::Left)
            | MouseEventKind::Drag(MouseButton::Left)
            | MouseEventKind::Up(MouseButton::Left)
            | MouseEventKind::ScrollUp
            | MouseEventKind::ScrollDown
    )
}

/// Something a thread in the background sent the event loop.
#[derive(Debug)]
pub(in crate::tui) enum BgMsg {
    /// The worker's answer to a request, or the news that its thread ended.
    Worker(Response),
    /// An event of the live stream.
    Live(LiveEvent),
    /// The place `--follow` read.
    Follow(ProjectIdentity),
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
