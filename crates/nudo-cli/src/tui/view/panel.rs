//! What the sidebar, the list and the detail share: the frame of a panel, the selection bar
//! against it, the scrollbar in its last column and the button on its first row.

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::symbols::border;
use ratatui::text::Line;
use ratatui::widgets::{
    Block, BorderType, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,
    StatefulWidget, Widget,
};

use crate::tui::app::frame_map::Nav;
use crate::tui::shared::theme::ACCENT;
use crate::tui::view::icons;

/// The part of a scrollbar that shows where the view is; it has no track, so it only adds
/// a mark to the frame. It sits to the right of the frame's line, in the terminal's own
/// text color, to stand out from the accent color of the focused panel on any background.
pub(in crate::tui) const SCROLL_THUMB: &str = "▐";

/// The thumb of a panel without the focus: a thin line alone in the blank column its hidden
/// frame leaves. Only the focused panel gets the thick one, a second cue for the focus.
pub(in crate::tui) const SCROLL_THUMB_THIN: &str = "│";

/// How the list or the detail sits on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) struct PanelProps {
    /// It has the keys: its frame shows, and its scrollbar is thick.
    pub focused: bool,
    /// It has a frame, beside another panel; a lone panel has none.
    pub framed: bool,
    /// The button on its first row inside the frame, if it has one.
    pub nav: Option<Nav>,
}

/// Draws a panel's frame and returns the area inside it. Only the focused panel shows it,
/// in thin rounded lines of the accent color; the others keep its cells but leave them
/// blank, so that moving the focus does not rewrap the text.
pub(super) fn panel(area: Rect, buf: &mut Buffer, focused: bool) -> Rect {
    let block = Block::new().borders(Borders::ALL);
    let block = if focused {
        block
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(ACCENT))
    } else {
        block.border_set(border::EMPTY)
    };
    let inner = block.inner(area);
    block.render(area, buf);
    inner
}

/// In a focused panel, puts the selection bar against the frame: it moves from the first
/// column onto the cell of the frame's left line, from that line on. The right line is left
/// alone; the background stops half a cell short of it.
pub(super) fn bar_against_frame(inner: Rect, buf: &mut Buffer) {
    let Some(left) = inner.x.checked_sub(1) else {
        return;
    };
    for y in inner.top()..inner.bottom() {
        if buf[(inner.x, y)].symbol() != "▌" {
            continue;
        }
        buf[(inner.x, y)].set_symbol(" ");
        buf[(left, y)].set_symbol("▐").set_fg(ACCENT);
    }
}

/// A scrollbar along a panel's content, in the last column of the panel: the focused
/// panel's frame, or the column every other panel leaves blank, so nothing moves when it
/// shows. It shows only if some of the `total` lines don't fit; `top` is the first one in
/// view.
pub(super) struct PanelScrollbar {
    pub total: usize,
    pub top: usize,
    /// The thick thumb, which only the focused panel gets.
    pub thick: bool,
}

impl PanelScrollbar {
    /// Draws it along `content`'s rows in the last column of `panel`.
    pub(super) fn render(self, panel: Rect, content: Rect, buf: &mut Buffer) {
        let rows = content.height as usize;
        if self.total <= rows || panel.width == 0 {
            return;
        }
        let track = Rect {
            x: panel.right() - 1,
            width: 1,
            ..content
        };
        let last = self.total - rows;
        // Positions go from 0 to `content_length - 1`, so the thumb reaches the end at `last`.
        let mut state = ScrollbarState::new(last + 1)
            .viewport_content_length(rows)
            .position(self.top.min(last));
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(None)
            .end_symbol(None)
            .track_symbol(None)
            .thumb_symbol(if self.thick {
                SCROLL_THUMB
            } else {
                SCROLL_THUMB_THIN
            })
            .thumb_style(Style::new().fg(Color::Reset));
        scrollbar.render(track, buf, &mut state);
    }
}

/// With `nav`, draws its button on the first row of `area`, and returns where to click it
/// and the rows below; without it, all of `area` is left.
pub(super) fn button_on_top(
    area: Rect,
    nav: Option<Nav>,
    icons: bool,
    buf: &mut Buffer,
) -> (Option<(Rect, Nav)>, Rect) {
    let Some(nav) = nav else {
        return (None, area);
    };
    let [top, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    (Some((nav_button(nav, icons, top, buf), nav)), rest)
}

/// Draws the button for `nav` at the start of `row`, after the margin, and returns where to
/// click it.
pub(super) fn nav_button(nav: Nav, icons: bool, row: Rect, buf: &mut Buffer) -> Rect {
    let icon = match (nav, icons) {
        (Nav::Sidebar, true) => icons::MENU,
        (Nav::Sidebar, false) => "☰",
        (Nav::List, true) => icons::ALL,
        (Nav::List, false) => "←",
    };
    let area = Rect {
        x: row.x + 1,
        width: 2.min(row.width.saturating_sub(1)),
        height: row.height.min(1),
        ..row
    };
    Paragraph::new(Line::styled(format!("{icon} "), Style::new().fg(ACCENT))).render(area, buf);
    area
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(buf: &Buffer, x: u16) -> String {
        (0..buf.area.height).map(|y| buf[(x, y)].symbol()).collect()
    }

    #[test]
    fn the_scrollbar_shows_only_when_the_lines_do_not_fit() {
        let area = Rect::new(0, 0, 10, 6);
        let content = Rect::new(1, 1, 8, 4);
        let mut buf = Buffer::empty(area);
        let bar = |total, top| PanelScrollbar {
            total,
            top,
            thick: true,
        };
        bar(4, 0).render(area, content, &mut buf);
        assert_eq!(column(&buf, 9), "      ");
        // Eight lines in four rows, scrolled to the end: the thumb is the lower half.
        bar(8, 4).render(area, content, &mut buf);
        assert_eq!(column(&buf, 9), "   ▐▐ ");
    }

    #[test]
    fn the_button_takes_the_first_row_and_two_columns_after_the_margin() {
        let area = Rect::new(0, 0, 20, 5);
        let mut buf = Buffer::empty(area);
        assert_eq!(button_on_top(area, None, false, &mut buf), (None, area));
        let (button, rest) = button_on_top(area, Some(Nav::List), false, &mut buf);
        assert_eq!(button, Some((Rect::new(1, 0, 2, 1), Nav::List)));
        assert_eq!(rest, Rect::new(0, 1, 20, 4));
        assert_eq!(buf[(1, 0)].symbol(), "←");
        assert_eq!(buf[(1, 0)].fg, ACCENT);
    }

    #[test]
    fn the_selection_bar_moves_onto_the_frame_of_a_focused_panel() {
        let area = Rect::new(0, 0, 10, 4);
        let mut buf = Buffer::empty(area);
        let inner = panel(area, &mut buf, true);
        assert_eq!(inner, Rect::new(1, 1, 8, 2));
        buf[(1, 2)].set_symbol("▌");
        bar_against_frame(inner, &mut buf);
        assert_eq!(buf[(1, 2)].symbol(), " ");
        assert_eq!(buf[(0, 2)].symbol(), "▐");
        assert_eq!(buf[(0, 1)].symbol(), "│");
    }
}
