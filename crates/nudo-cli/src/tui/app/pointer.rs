//! What a button of the mouse held down keeps in place: the scrollbar it drags, and the
//! columns on screen and their widths, so that none moves from under the pointer until it
//! lets go.

use std::time::Instant;

use ratatui::layout::Position;

use super::columns::Columns;
use super::frame_map::{FrameMap, ScrollPanel};
use super::list::DOUBLE_CLICK;
use super::scrolling::ScrollDrag;
use super::{App, View};

#[derive(Default)]
pub(super) struct Pointer {
    pub drag: Option<ScrollDrag>,
    held: Option<Press>,
    /// The press last let go of, for a second click on its cell.
    last: Option<Press>,
}

/// A press: its cell, when it came, the view the list showed and the frame it was made
/// on, which has the columns and how far each panel was scrolled.
struct Press {
    at: Position,
    when: Instant,
    view: View,
    map: Box<FrameMap>,
}

impl App {
    /// Keeps the columns of `map` while the button pressed at `at` is down.
    pub(in crate::tui) fn hold_columns(&mut self, at: Position, when: Instant, map: FrameMap) {
        let (view, map) = (self.list.view(), Box::new(map));
        self.pointer.held = Some(Press {
            at,
            when,
            view,
            map,
        });
    }

    /// Whether the button down holds a scrollbar or the columns, for the event loop to
    /// read pointer moves meanwhile.
    pub fn pointer_held(&self) -> bool {
        self.pointer.drag.is_some() || self.pointer.held.is_some()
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
    /// go changed the columns or their widths: it goes back on screen, the panel pressed
    /// scrolled as it was, so that the two clicks are on the same thing. Not when that panel
    /// now shows something else, nor when the click writes: whether it waits for the writes
    /// before it is decided on the frame on screen ([`App::mouse_may_write`]).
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
        self.scroll_back(&press)?;
        self.frame_map = (*press.map).clone();
        Some(*press.map)
    }

    /// Scrolls the panel of `press` as it was then, if it still shows the same: the list
    /// its view, a detail a task on the way.
    fn scroll_back(&mut self, press: &Press) -> Option<()> {
        match press.map.panel_at(press.at)? {
            ScrollPanel::Sidebar => self.scroll.sidebar = press.map.scroll.sidebar,
            ScrollPanel::List => {
                if self.list.view() != press.view {
                    return None;
                }
                self.scroll.list = press.map.scroll.list;
                self.scroll.list_free = press.map.scroll.list_free;
            }
            ScrollPanel::Detail(task) => {
                self.detail.path().find(|id| *id == task)?;
                let drawn = press.map.details.iter().find(|d| d.task == task)?;
                self.detail.settle(task, drawn.scroll, drawn.anchor);
            }
            // With a popup open a press is the popup's, and is not held.
            ScrollPanel::Popup => return None,
        }
        Some(())
    }
}
