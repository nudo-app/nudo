//! What the user does, as messages: one per terminal event that means something, a key, a
//! click, a drag or a turn of the wheel, or pasted text. The event loop reads each event
//! with [`read`] and queues the message, which `update` takes in as soon as it can go
//! through.

use std::time::Instant;

use ratatui::crossterm::event::{
    Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind,
};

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
    /// The terminal got the focus back: its colours may have changed meanwhile.
    Focused,
}

/// Reads a terminal event that came at `now`. While a scrollbar is held (`scroll_drag`), a
/// pointer move without the button means it was let go of where the terminal could not
/// tell, outside the window, so it counts too; otherwise moves are ignored.
pub fn read(event: Event, now: Instant, scroll_drag: bool) -> Read {
    match event {
        Event::Mouse(mouse) if counts(mouse.kind, scroll_drag) => Read::Msg(Msg::Mouse(mouse, now)),
        Event::Mouse(_) => Read::Ignore,
        Event::Paste(text) => Read::Msg(Msg::Paste(text)),
        Event::Key(key) if key.kind == KeyEventKind::Press => Read::Msg(Msg::Key(key)),
        Event::FocusGained => Read::Focused,
        _ => Read::Redraw,
    }
}

/// Whether a mouse event means something: clicks reach the panels, dragging selects text in
/// the detail or drags a scrollbar, the wheel scrolls the panel under the pointer, and a
/// move ends the drag of a scrollbar (`scroll_drag`).
fn counts(kind: MouseEventKind, scroll_drag: bool) -> bool {
    match kind {
        MouseEventKind::Moved => scroll_drag,
        _ => matches!(
            kind,
            MouseEventKind::Down(MouseButton::Left)
                | MouseEventKind::Drag(MouseButton::Left)
                | MouseEventKind::Up(MouseButton::Left)
                | MouseEventKind::ScrollUp
                | MouseEventKind::ScrollDown
        ),
    }
}
