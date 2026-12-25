//! What a button of the mouse held down keeps in place: the scrollbar it drags, and the
//! columns on screen, so that nothing moves from under the pointer until it lets go.

use std::time::Instant;

use nudo_core::model::TaskId;
use ratatui::layout::Position;

use super::App;
use super::frame_map::FrameMap;
use super::list::DOUBLE_CLICK;
use super::scrolling::ScrollDrag;

/// The columns a frame put on screen, which follow the focus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Columns {
    /// The width of the screen they were laid out for.
    pub width: u16,
    /// Whether the sidebar is there only because it has the keys.
    pub peeked: bool,
    /// The task of the first column on screen; none when it is the list.
    pub first: Option<TaskId>,
}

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
    pub(in crate::tui) fn held_columns(&self) -> Option<Columns> {
        self.pointer.held.as_ref().map(|press| press.map.columns)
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
        if (self.pointer.held.as_ref()).is_some_and(|press| press.map.columns.width != width) {
            self.forget_press();
        }
    }

    /// The frame of the last press, for a second click on its cell at `now`, when letting
    /// go moved the columns: it goes back on screen, scrolled as it was, so that the two
    /// clicks are on the same thing, as on a still screen.
    pub(in crate::tui) fn replayed_press(
        &mut self,
        at: Position,
        now: Instant,
    ) -> Option<FrameMap> {
        let press = self.pointer.last.take()?;
        let soon = now.saturating_duration_since(press.when) < DOUBLE_CLICK;
        if !soon || press.at != at || press.map.columns == self.frame_map.columns {
            return None;
        }
        self.drawn((*press.map).clone());
        Some(*press.map)
    }
}
