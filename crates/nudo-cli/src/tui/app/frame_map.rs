//! What a frame drew, for the state to take in once it is on screen: where each panel is,
//! for the mouse, and how far each panel and popup is scrolled. Drawing (`view`) only
//! reads `&App` and returns a [`FrameMap`]; `App::drawn` keeps it, right after the frame,
//! and nothing else writes it.

use std::sync::Arc;

use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

use super::select::DetailText;
use super::{App, DetailItem, Modal, View};
use crate::tui::components::help::HelpScroll;
use crate::tui::components::text_input::InputDrawn;

/// Where a frame drew each panel, for the mouse, and how far it scrolled each one. Each
/// frame starts a new one: a panel that was not drawn has none, so it cannot be clicked.
///
/// The offsets are the frame's answer: it starts from the state's, settles each one for
/// what it drew (the selection in sight, the end not passed), and `App::drawn` takes them
/// over. The state reads offsets from `App`, never from the map it kept.
#[derive(Debug, Clone, Default)]
pub struct FrameMap {
    pub sidebar: Option<PanelMap<View>>,
    /// The row each line of the list shows.
    pub list: Option<PanelMap<usize>>,
    pub detail: Option<Rect>,
    /// The detail's text as laid out, to select it. Shared, so that the copy each mouse
    /// event takes of the map does not copy the text.
    pub detail_text: Option<Arc<DetailText>>,
    /// The subtask or the comment each visible line of the detail shows, to click it.
    pub detail_items: Option<PanelMap<DetailItem>>,
    /// Where each label's pill is in the detail, with its name, to click it off the task.
    pub detail_labels: Vec<(Rect, String)>,
    /// Where the button that adds a comment is in the detail, when it is on screen.
    pub comment_button: Option<Rect>,
    /// The button at the top that shows the sidebar or goes back to the list.
    pub nav: Option<(Rect, Nav)>,
    /// The buttons of the header: the one that opens the label filter and the one that
    /// clears it.
    pub header: Vec<(Rect, HeaderButton)>,
    /// There is room for the detail beside the list, so opening a task leaves the
    /// focus in the list.
    pub beside: bool,
    /// The offsets of the panels `App` keeps between frames. A panel that was not drawn
    /// keeps the state's.
    pub scroll: Scroll,
    /// First visible line of the open task, when the detail was drawn.
    pub detail_scroll: Option<usize>,
    /// How the input in the footer was laid out (its first visible row and its wrap),
    /// when one was drawn.
    pub input: Option<InputDrawn>,
    /// First visible row of the project or the label picker, when it was drawn.
    pub picker_scroll: Option<usize>,
    /// How far the help popup is scrolled and can be, when it was drawn.
    pub help_scroll: Option<HelpScroll>,
}

impl App {
    /// Takes in the frame just drawn: the offsets it settled,
    /// in place of the state's, and its map, for the mouse. The event loop calls it right
    /// after each frame, with nothing in between.
    pub fn drawn(&mut self, map: FrameMap) {
        self.scroll = map.scroll;
        if let Some(line) = map.detail_scroll {
            self.set_detail_scroll(line);
        }
        // What is open scrolls on its own: it keeps what the frame settled for it.
        let (input, picker, help) = (map.input, map.picker_scroll, map.help_scroll);
        match (&mut self.modal, input, picker, help) {
            (Modal::Input(input), Some(drawn), _, _) => input.field.drawn(drawn),
            (Modal::Pick(picker), _, Some(first), _) => picker.drawn(first),
            (Modal::Labels(picker), _, Some(first), _) => picker.drawn(first),
            (Modal::Help(help), _, _, Some(scroll)) => help.drawn(scroll),
            _ => {}
        }
        self.frame_map = map;
    }

    /// Where the last frame drew each panel, for the mouse.
    pub fn frame_map(&self) -> &FrameMap {
        &self.frame_map
    }

    /// Whether a mouse event would write as things are now: a press on a label's pill in
    /// the open task, which takes that label off it. With something open over the panels
    /// the mouse does nothing.
    pub fn mouse_may_write(&self, event: MouseEvent) -> bool {
        let at = Position::new(event.column, event.row);
        event.kind == MouseEventKind::Down(MouseButton::Left)
            && self.modal == Modal::None
            && self
                .frame_map
                .detail_labels
                .iter()
                .any(|(area, _)| area.contains(at))
    }
}

impl FrameMap {
    /// A frame that has drawn nothing yet, with the panels scrolled as the state has them.
    pub fn new(scroll: Scroll) -> Self {
        Self {
            scroll,
            ..Self::default()
        }
    }
}

/// How far the panels that `App` keeps between frames are scrolled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Scroll {
    /// First visible line of the list, kept so that moving the selection does not scroll
    /// until it reaches an edge.
    pub list: usize,
    /// How the list scrolls. `false`: it follows the selection, each frame scrolling it as
    /// little as it takes to keep the selected row in sight. `true`: the mouse scrolled it
    /// (the wheel, a click), and it stays at `list`, only kept from passing the end, until
    /// a key or a jump brings the selection back.
    pub list_free: bool,
    /// First visible line of the sidebar, capped by drawing at the last screenful.
    pub sidebar: usize,
    /// The view and the sidebar's height when it last brought the view into sight.
    pub sidebar_shown_view: Option<(View, u16)>,
}

/// Where a button at the top of the screen leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    /// The sidebar, as `b` shows it.
    Sidebar,
    /// The list, from a detail that took its place.
    List,
}

/// What a button of the header does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderButton {
    /// Opens the picker of the labels to filter the list by, as `L` does.
    FilterLabels,
    /// Clears the label filter.
    ClearLabels,
}

/// A panel on screen, and what each of its visible lines stands for.
#[derive(Debug, Clone, Default)]
pub struct PanelMap<T> {
    /// The whole panel, its frame included.
    pub area: Rect,
    /// Where its lines are drawn.
    pub inner: Rect,
    /// One entry per line from the top of `inner`; `None` for one that means nothing.
    pub lines: Vec<Option<T>>,
}

impl<T: Copy> PanelMap<T> {
    /// What the line under the pointer stands for, if anything.
    pub fn line_at(&self, at: Position) -> Option<T> {
        if !self.inner.contains(at) {
            return None;
        }
        self.lines
            .get(usize::from(at.y - self.inner.y))
            .copied()
            .flatten()
    }
}
