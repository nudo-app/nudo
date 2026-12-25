//! What a button of the mouse held down keeps in place: the scrollbar it drags, and the
//! columns on screen and their widths, so that none moves from under the pointer until it
//! lets go.

use std::time::Instant;

use ratatui::layout::Position;

use super::App;
use super::columns::Columns;
use super::frame_map::FrameMap;
use super::list::DOUBLE_CLICK;
use super::scrolling::ScrollDrag;

#[derive(Default)]
pub(super) struct Pointer {
    pub drag: Option<ScrollDrag>,
    held: Option<Press>,
    /// The press last let go of, for a second click on its cell.
    last: Option<Press>,
}

/// A press: its cell, when it came and the frame it was made on, which has the columns
/// and how far each panel was scrolled.
struct Press {
    at: Position,
    when: Instant,
    map: Box<FrameMap>,
}

impl App {
    /// Keeps the columns of `map` while the button pressed at `at` is down.
    pub(in crate::tui) fn hold_columns(&mut self, at: Position, when: Instant, map: FrameMap) {
        let map = Box::new(map);
        self.pointer.held = Some(Press { at, when, map });
    }

    /// The columns the button down keeps.
    pub(in crate::tui) fn held_columns(&self) -> Option<&Columns> {
        self.pointer.held.as_ref().map(|press| &press.map.columns)
    }

    /// The button is up: the columns follow the focus again.
    pub(in crate::tui) fn release_columns(&mut self) {
        if let Some(press) = self.pointer.held.take() {
            self.pointer.last = Some(press);
        }
    }

    /// A key, or another width: nothing of a press is left.
    pub(in crate::tui) fn forget_press(&mut self) {
        self.pointer.held = None;
        self.pointer.last = None;
    }

    pub(super) fn forget_press_unless(&mut self, width: u16) {
        let mut presses = self.pointer.held.iter().chain(&self.pointer.last);
        if presses.any(|press| press.map.columns.width != width) {
            self.forget_press();
        }
    }

    /// The frame of the last press, for a second click on its cell at `now`, when letting
    /// go changed the columns or their widths: it goes back on screen, scrolled as it was,
    /// so that the two clicks are on the same thing, as on a still screen. Not when that
    /// writes: whether a click waits for the writes before it is decided on the frame on
    /// screen ([`App::mouse_may_write`]).
    pub(in crate::tui) fn replayed_press(
        &mut self,
        at: Position,
        now: Instant,
    ) -> Option<FrameMap> {
        let press = self.pointer.last.take()?;
        let soon = now.saturating_duration_since(press.when) < DOUBLE_CLICK;
        let same = press.map.columns == self.frame_map.columns;
        if !soon || press.at != at || same || press.map.writes_at(at) {
            return None;
        }
        self.drawn((*press.map).clone());
        Some(*press.map)
    }
}
