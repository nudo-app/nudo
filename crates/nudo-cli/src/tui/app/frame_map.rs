//! What a frame drew, for the state to take in once it is on screen: where each panel is,
//! for the mouse, and how far each panel and popup is scrolled. Drawing (`view`) only
//! reads `&App` and returns a [`FrameMap`]; `App::drawn` keeps it, right after the frame,
//! and nothing else writes it.

use std::sync::Arc;

use nudo_core::api::ProjectInvitation;
use nudo_core::model::{CommentId, StageId, TaskId};
use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

use super::select::{DetailLines, ListText};
use super::{App, BoardScroll, Chip, Columns, CommentAnchor, DetailItem, Modal, SectionKey, View};
use crate::tui::components::help::HelpScroll;
use crate::tui::components::text_input::InputDrawn;
use crate::tui::shared::layout::DETAIL_SIDE_MIN_WIDTH;

/// Where a frame drew each panel, for the mouse, and how far it scrolled each one. Each
/// frame starts a new one: a panel that was not drawn has none, so it cannot be clicked.
///
/// The offsets are the frame's answer: it starts from the state's, settles each one for
/// what it drew (the selection in sight, the end not passed), and `App::drawn` takes them
/// over. The state reads offsets from `App`, never from the map it kept.
#[derive(Debug, Clone, Default)]
pub struct FrameMap {
    pub sidebar: Option<PanelMap<View>>,
    /// Where the text cursor is, while the sidebar's search or the draft of a new task in
    /// the list or the detail is open.
    pub text_cursor: Option<Position>,
    /// What the list drew, when it was drawn.
    pub list: Option<ListDrawn>,
    /// The columns of the factory view's board, when the list is one: `list` then has the
    /// whole panel and every title, and no lines.
    pub board: Option<BoardDrawn>,
    /// What each detail on screen drew, left to right.
    pub details: Vec<DetailDrawn>,
    /// The columns on screen, which a press keeps.
    pub columns: Columns,
    /// The button at the top that shows the sidebar or goes back to the list.
    pub nav: Option<(Rect, Nav)>,
    /// The button at the top right of the sidebar's column that hides it, or keeps it while
    /// the focus alone shows it.
    pub fold: Option<Rect>,
    /// The buttons at the top right of the list and each detail that put it over the whole
    /// screen or back.
    pub maximize: Vec<(Rect, Maximize)>,
    /// The buttons of the header and of the list's top edge: the gear that opens the
    /// dashboard, those that search, filter by labels and choose the completed tasks, and
    /// those that clear each.
    pub header: Vec<(Rect, HeaderButton)>,
    /// The button before the dashboard's title that closes it, while it is open.
    pub dashboard_close: Option<Rect>,
    /// The dashboard's tabs, and the `‹` and `›` beside them, with the tab each picks.
    pub dashboard_tabs: Vec<(Rect, usize)>,
    /// The rows of the Factory tab, with the stage each one is.
    pub factory_rows: Vec<(Rect, StageId)>,
    /// The buttons of the row below the draft of a new task, in the order of the row, when
    /// the list or the detail drew it.
    pub add_chips: Vec<(Rect, Chip)>,
    /// Where the whole draft row of a new task is, its buttons included, when the list or
    /// the detail drew it: what the dimming around it leaves alone.
    pub draft_area: Option<Rect>,
    /// There is room for the detail beside the list, so opening a task leaves the
    /// focus in the list.
    pub beside: bool,
    /// The offsets of the panels `App` keeps between frames. A panel that was not drawn
    /// keeps the state's.
    pub scroll: Scroll,
    /// How the input in the footer, or the draft of a new task in the list or of a subtask
    /// in the detail, was laid out (its first visible row and its wrap), when one was drawn.
    pub input: Option<InputDrawn>,
    /// Where the rows of the text of the input in the footer, or of the draft in the list or
    /// the detail, are, when one was drawn: a click there moves its cursor.
    pub input_area: Option<Rect>,
    /// The popup open over the panels, when one is.
    pub popup: Option<PopupDrawn>,
    /// The scrollbars on screen, for the mouse to drag. A panel whose lines fit has none.
    pub scrollbars: Vec<PanelScroll>,
}

impl App {
    /// Takes in the frame just drawn: the offsets it settled,
    /// in place of the state's, and its map, for the mouse. The event loop calls it right
    /// after each frame, with nothing in between.
    pub fn drawn(&mut self, map: FrameMap) {
        self.scroll = map.scroll;
        if let Some(board) = &map.board {
            self.board.clone_from(&board.scroll);
        }
        for drawn in &map.details {
            self.detail.settle(drawn.task, drawn.scroll, drawn.anchor);
        }
        // What is open scrolls on its own: it keeps what the frame settled for it.
        let scroll = map.popup.as_ref().and_then(|popup| popup.scroll);
        match (&mut self.modal, map.input, scroll) {
            (Modal::Input(input), Some(drawn), _) => input.field.drawn(drawn),
            (Modal::Pick(picker), _, Some(PopupScroll::Picker(first))) => picker.drawn(first),
            (
                Modal::Labels(picker) | Modal::AddLabels { picker, .. },
                _,
                Some(PopupScroll::Picker(first)),
            ) => picker.drawn(first),
            (Modal::Help(help), _, Some(PopupScroll::Help(scroll))) => help.drawn(scroll),
            (Modal::News(news), _, Some(PopupScroll::News(scroll))) => news.drawn(scroll),
            (Modal::Versions(versions), _, Some(PopupScroll::Versions(scroll, _))) => {
                versions.drawn(scroll);
            }
            (Modal::Invitations(popup), _, Some(PopupScroll::Invitations(scroll, height))) => {
                popup.drawn(scroll, height);
            }
            _ => {}
        }
        self.release_columns_unless(map.columns.width);
        self.frame_map = map;
    }

    /// Where the last frame drew each panel, for the mouse.
    pub fn frame_map(&self) -> &FrameMap {
        &self.frame_map
    }

    /// Whether a mouse event would write as things are now: a press on a label's pill in
    /// the open task, which takes that label off it, or on the send button of a question,
    /// which answers it, with nothing open over the panels or
    /// with a search input open, which a press closes before it acts. Over
    /// anything else open the mouse writes nothing.
    pub fn mouse_may_write(&self, event: MouseEvent) -> bool {
        let at = Position::new(event.column, event.row);
        let open = match &self.modal {
            Modal::None => true,
            modal => modal.typed_in_place() && !self.dashboard.is_open(),
        };
        let map = &self.frame_map;
        let on_pill =
            (map.details.iter()).any(|d| d.labels.iter().any(|(area, _)| area.contains(at)));
        let on_send = map.details.iter().any(|d| {
            (d.buttons.iter())
                .any(|(area, b)| matches!(b, DetailButton::SendAnswer(_)) && area.contains(at))
        });
        let on_answer = matches!(self.modal, Modal::Invitations(_))
            && map
                .popup
                .as_ref()
                .is_some_and(|popup| popup.cells.iter().any(|cell| cell.contains(at)));
        event.kind == MouseEventKind::Down(MouseButton::Left)
            && (on_answer || open && (on_pill || on_send))
    }
}

/// What a maximize button puts over the whole screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maximize {
    List,
    /// The detail of this task.
    Detail(TaskId),
}

/// What the detail drew of the open task, for the mouse and the scroll.
#[derive(Debug, Clone)]
pub struct DetailDrawn {
    /// The task it shows.
    pub task: TaskId,
    /// The whole panel, its frame included.
    pub area: Rect,
    /// First visible line, capped at the last screenful.
    pub scroll: usize,
    /// The comment at the top of the screen, when it is in the comments, for the next frame
    /// to keep it there.
    pub anchor: Option<CommentAnchor>,
    /// The text as laid out, to select it; `None` when it could not be laid out row for
    /// row. Shared, so that the copy each mouse event takes of the map does not copy it.
    pub text: Option<Arc<DetailLines>>,
    /// The subtask or the comment each visible line shows, to click it; `None` when the
    /// text could not be laid out row for row.
    pub items: Option<PanelMap<DetailItem>>,
    /// Where each label's pill is, with its name, to click it off the task.
    pub labels: Vec<(Rect, String)>,
    /// Where the buttons of the comments are, those on screen.
    pub buttons: Vec<(Rect, DetailButton)>,
}

/// What the list drew, for the mouse and to select its text.
#[derive(Debug, Clone, Default)]
pub struct ListDrawn {
    /// The row each line shows.
    pub rows: PanelMap<usize>,
    /// The id and the title of each task on screen, to select them. Shared like
    /// [`DetailDrawn::text`].
    pub text: Arc<Vec<ListText>>,
}

/// What the factory view's board drew.
#[derive(Debug, Clone)]
pub struct BoardDrawn {
    /// The columns it had for all of them.
    pub width: u16,
    /// How far it is scrolled, settled for this frame.
    pub scroll: BoardScroll,
    /// The columns on screen, left to right.
    pub columns: Vec<BoardColumn>,
    /// The `‹` and `›` on screen, with the row each one selects.
    pub arrows: Vec<(Rect, usize)>,
}

/// A column of the board on screen.
#[derive(Debug, Clone)]
pub struct BoardColumn {
    pub key: SectionKey,
    /// The row of the list each line of the column shows, its header first.
    pub rows: PanelMap<usize>,
}

/// How far a popup is scrolled.
#[derive(Debug, Clone, Copy)]
pub enum PopupScroll {
    /// First visible row of the project or the label picker.
    Picker(usize),
    /// How far the help is scrolled and can be.
    Help(HelpScroll),
    /// How far the release notes are scrolled and can be.
    News(HelpScroll),
    /// How far the versions dialog is scrolled and can be, and how many rows of its command
    /// are scrolled out of sight above.
    Versions(HelpScroll, usize),
    /// How far the invitations are scrolled and can be, and how many rows they have room for.
    Invitations(HelpScroll, usize),
}

/// What the popup open over the panels drew.
#[derive(Debug, Clone)]
pub struct PopupDrawn {
    /// The popup: a click outside it closes it.
    pub area: Rect,
    /// Where the rows of the popup of labels or of invitations are, or the command of the
    /// versions dialog.
    pub rows: Option<Rect>,
    /// Where the swatches of the colour popup are, in the order of the palette, or the
    /// «accept» and «decline» of the invitations.
    pub cells: Vec<Rect>,
    /// How far it is scrolled, if it scrolls.
    pub scroll: Option<PopupScroll>,
    /// The invitation whose keys the popup of invitations showed.
    pub invitation: Option<Box<ProjectInvitation>>,
}

/// What the list drew of the draft row of a new task, for the mouse and the cursor.
#[derive(Debug, Clone)]
pub struct DraftDrawn {
    /// How its text was laid out.
    pub drawn: InputDrawn,
    /// Where the rows of its text are on screen.
    pub text: Rect,
    /// Where the whole row is on screen, its buttons included.
    pub area: Rect,
    /// Where its buttons are on screen, in the order of the rows.
    pub chips: Vec<(Rect, Chip)>,
    /// Where its text cursor is, unless a button has the focus.
    pub cursor: Option<Position>,
}

impl FrameMap {
    /// Whether there is room for a task beside the list once the keys are there: a sidebar
    /// shown only because it has them goes as they leave.
    pub fn beside_once_on_the_list(&self) -> bool {
        self.beside || (self.columns.peeked && self.columns.width >= DETAIL_SIDE_MIN_WIDTH)
    }

    /// Takes in the draft row the list drew, if it drew one.
    pub(in crate::tui) fn take_draft(&mut self, draft: Option<DraftDrawn>) {
        let Some(draft) = draft else {
            return;
        };
        self.input = Some(draft.drawn);
        self.input_area = Some(draft.text);
        self.draft_area = Some(draft.area);
        self.add_chips = draft.chips;
        self.text_cursor = draft.cursor;
    }

    /// A frame that has drawn nothing yet, with the panels scrolled as the state has them.
    pub fn new(scroll: Scroll) -> Self {
        Self {
            scroll,
            ..Self::default()
        }
    }

    /// What the detail of `task` drew, if it was on screen.
    pub fn detail_of(&self, task: TaskId) -> Option<&DetailDrawn> {
        self.details.iter().find(|drawn| drawn.task == task)
    }

    /// The text of the detail of `task` as laid out, to select it, if the frame drew it.
    pub fn text_of(&self, task: TaskId) -> Option<&DetailLines> {
        self.detail_of(task)?.text.as_deref()
    }

    /// The subtask or comment each visible line of the detail of `task` shows, if the
    /// frame drew it.
    pub fn items_of(&self, task: TaskId) -> Option<&PanelMap<DetailItem>> {
        self.detail_of(task)?.items.as_ref()
    }

    /// The only detail on screen, for the tests with one.
    #[cfg(test)]
    pub fn detail(&self) -> Option<&DetailDrawn> {
        self.details.first()
    }

    /// The text of the only detail on screen.
    #[cfg(test)]
    pub fn detail_text(&self) -> Option<&DetailLines> {
        self.detail()?.text.as_deref()
    }

    /// What the lines of the only detail on screen show.
    #[cfg(test)]
    pub fn detail_items(&self) -> Option<&PanelMap<DetailItem>> {
        self.detail()?.items.as_ref()
    }

    /// The row of the list under the pointer, in the list or in a column of the board.
    pub(in crate::tui) fn list_row_at(&self, at: Position) -> Option<usize> {
        match &self.board {
            Some(board) => (board.columns.iter()).find_map(|column| column.rows.line_at(at)),
            None => self.list.as_ref()?.rows.line_at(at),
        }
    }

    /// The id and the title of each task of the list on screen, to select them.
    pub fn list_text(&self) -> &[ListText] {
        self.list.as_ref().map_or(&[], |list| &list.text)
    }

    /// How far the help popup is scrolled, when it was drawn.
    #[cfg(test)]
    pub fn help_scroll(&self) -> Option<HelpScroll> {
        match self.popup.as_ref()?.scroll? {
            PopupScroll::Help(scroll) => Some(scroll),
            PopupScroll::Picker(_)
            | PopupScroll::News(_)
            | PopupScroll::Versions(..)
            | PopupScroll::Invitations(..) => None,
        }
    }

    /// How far the popup that scrolls is scrolled, when it was drawn.
    #[cfg(test)]
    pub fn popup_scroll(&self) -> Option<HelpScroll> {
        match self.popup.as_ref()?.scroll? {
            PopupScroll::Help(scroll)
            | PopupScroll::News(scroll)
            | PopupScroll::Versions(scroll, _)
            | PopupScroll::Invitations(scroll, _) => Some(scroll),
            PopupScroll::Picker(_) => None,
        }
    }

    /// First visible row of the picker, when it was drawn.
    #[cfg(test)]
    pub fn picker_scroll(&self) -> Option<usize> {
        match self.popup.as_ref()?.scroll? {
            PopupScroll::Picker(first) => Some(first),
            PopupScroll::Help(_)
            | PopupScroll::News(_)
            | PopupScroll::Versions(..)
            | PopupScroll::Invitations(..) => None,
        }
    }

    /// The scrollbar of `panel`, if the frame drew one.
    pub fn scrollbar(&self, panel: ScrollPanel) -> Option<PanelScroll> {
        self.scrollbars
            .iter()
            .find(|bar| bar.panel == panel)
            .copied()
    }

    /// The scrollbar whose track is under the pointer, if any.
    pub fn scrollbar_at(&self, at: Position) -> Option<PanelScroll> {
        self.scrollbars
            .iter()
            .find(|bar| bar.track.contains(at))
            .copied()
    }
}

/// Which panel a scrollbar scrolls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollPanel {
    Sidebar,
    List,
    /// The column of the board of this section.
    Column(SectionKey),
    /// The detail of this task.
    Detail(TaskId),
    /// The popup that scrolls (the help, the news, the versions or the invitations), which
    /// has no panel behind it: its bar is in the popup's last column.
    Popup,
}

/// A scrollbar on screen: which panel it scrolls, where its track is and what is in it.
///
/// Its thumb is where ratatui's `Scrollbar` puts it (`part_lengths`, which is private), so
/// the methods here repeat that math, rounding to the nearest integer, and invert it for
/// the mouse. `view::panel`'s tests check them against what ratatui draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelScroll {
    pub panel: ScrollPanel,
    /// The column and rows of the track.
    pub track: Rect,
    /// Every line of the panel; more than `rows`.
    pub total: usize,
    /// The visible lines.
    pub rows: usize,
    /// The first visible one: the drawn one, already capped by the view.
    pub top: usize,
}

/// `n / d`, rounded to the nearest integer, as ratatui rounds it.
fn round_div(n: usize, d: usize) -> usize {
    (n + d / 2) / d.max(1)
}

impl PanelScroll {
    /// Rows of the track.
    fn track_len(&self) -> usize {
        usize::from(self.track.height)
    }

    /// Rows of the thumb: the visible share of the track, at least one.
    pub fn thumb_len(&self) -> usize {
        let track = self.track_len();
        round_div(self.rows * track, self.total).clamp(1, track.max(1))
    }

    /// Row of the track where the thumb starts.
    pub fn thumb_start(&self) -> usize {
        let track = self.track_len();
        round_div(self.top * track, self.total).min(track.saturating_sub(self.thumb_len()))
    }

    /// The first line of the last screenful, as far as the panel scrolls.
    pub fn last(&self) -> usize {
        self.total.saturating_sub(self.rows)
    }

    /// The first visible line that puts the thumb's start at row `start` of the track: the
    /// inverse of [`Self::thumb_start`]. With the thumb at the bottom, the end shows.
    pub fn top_for(&self, start: usize) -> usize {
        let end = self.track_len().saturating_sub(self.thumb_len());
        let top = if start >= end {
            self.last()
        } else {
            round_div(start * self.total, self.track_len())
        };
        top.min(self.last())
    }

    /// The first visible line with the pointer on screen row `row`, held `grab` rows below
    /// the thumb's start.
    pub fn top_at(&self, row: u16, grab: u16) -> usize {
        let end = self.track_len().saturating_sub(self.thumb_len());
        let start = row.saturating_sub(self.track.y).saturating_sub(grab);
        self.top_for(usize::from(start).min(end))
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

/// What a button among the comments of the open task does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailButton {
    /// Opens the input of a new comment, as `C` does.
    Add,
    /// Opens a comment for editing, as `e` does.
    Edit(CommentId),
    /// Asks before deleting a comment, as `del` does.
    Delete(CommentId),
    /// Opens a reply to a comment, as `r` does.
    Reply(CommentId),
    /// Picks the option number `option` (counted from 0) of the open question `question`, as
    /// its digit does; a second click takes the pick off.
    Answer { question: CommentId, option: u8 },
    /// Answers the open question with the option picked for it.
    SendAnswer(CommentId),
    /// Asks before removing a dependency: `task` waits for `depends_on`.
    DeleteDependency { task: TaskId, depends_on: TaskId },
}

/// What a button of the header does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderButton {
    /// Opens the project dashboard, as `p` does.
    Dashboard,
    /// Opens the picker of the labels to filter the list by, as `L` does.
    FilterLabels,
    /// Clears the label filter.
    ClearLabels,
    /// Opens the search, as `s` does.
    Search,
    /// Clears the search.
    ClearSearch,
    /// Switches the factory view, as `f` does.
    Factory,
    /// Opens the popup of the factory view's layout, as `F` does.
    FactoryLayout,
    /// Shows the next way of listing completed tasks, as `c` does.
    CycleDone,
    /// Opens the versions dialog, as `v` does.
    Versions,
    /// Opens the pending invitations, as `I` does.
    Invitations,
    /// Hides the completed tasks, which takes their filter off the header.
    ResetDone,
    /// Takes the label at this place off the filter.
    RemoveLabel(usize),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(track: u16, total: usize, top: usize) -> PanelScroll {
        PanelScroll {
            panel: ScrollPanel::List,
            track: Rect::new(9, 2, 1, track),
            total,
            rows: usize::from(track),
            top,
        }
    }

    #[test]
    fn the_thumb_goes_back_where_it_was_dragged_to() {
        for track in 3..=40u16 {
            for total in usize::from(track) + 1..=20 * usize::from(track) {
                let at = |top| bar(track, total, top);
                let end = usize::from(track) - at(0).thumb_len();
                for start in 0..=end {
                    let top = at(0).top_for(start);
                    assert_eq!(
                        at(top).thumb_start(),
                        start,
                        "track {track}, total {total}, start {start}"
                    );
                }
                assert_eq!(
                    at(0).top_for(end),
                    at(0).last(),
                    "track {track}, total {total}"
                );
            }
        }
    }

    #[test]
    fn the_pointer_moves_the_thumb_by_where_it_holds_it() {
        // Ten rows from row 2 over 40 lines: a thumb of three rows, the end at 30.
        let at = bar(10, 40, 0);
        assert_eq!(at.thumb_len(), 3);
        assert_eq!(at.top_at(2, 0), 0);
        // Held by its middle row, the pointer on row 5 puts its start on track row 2.
        assert_eq!(at.top_at(5, 1), 8);
        // Above the track it stops at the top; below it, at the end.
        assert_eq!(at.top_at(0, 1), 0);
        assert_eq!(at.top_at(30, 1), 30);
        assert_eq!(at.top_at(9, 0), 30);
    }

    #[test]
    fn the_map_finds_a_scrollbar_by_panel_and_by_position() {
        let map = FrameMap {
            scrollbars: vec![bar(10, 40, 0)],
            ..FrameMap::default()
        };
        assert_eq!(map.scrollbar(ScrollPanel::List), Some(bar(10, 40, 0)));
        assert_eq!(map.scrollbar(ScrollPanel::Sidebar), None);
        assert_eq!(map.scrollbar_at(Position::new(9, 4)), Some(bar(10, 40, 0)));
        assert_eq!(map.scrollbar_at(Position::new(8, 4)), None);
        assert_eq!(map.scrollbar_at(Position::new(9, 12)), None);
    }
}
