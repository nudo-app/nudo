//! What the sidebar, the list and the detail share: the frame of a panel, the selection bar
//! against it, the scrollbar in its last column and the button on its first row.

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::symbols::border;
use ratatui::text::Line;
use ratatui::widgets::{
    Block, BorderType, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,
    StatefulWidget, Widget,
};

use crate::tui::app::frame_map::{Nav, PanelScroll, ScrollPanel};
use crate::tui::shared::theme::Theme;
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
pub(super) fn panel(area: Rect, buf: &mut Buffer, focused: bool, theme: Theme) -> Rect {
    let block = Block::new().borders(Borders::ALL);
    let block = if focused {
        block
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(theme.accent()))
    } else {
        block.border_set(border::EMPTY)
    };
    let inner = block.inner(area);
    block.render(area, buf);
    inner
}

/// The faint dashed rule between two subtasks or two comments, from the column of their
/// checks to one short of the end, like the list's.
pub(super) fn dashed_rule(width: usize, theme: Theme) -> Line<'static> {
    let rule = format!(" {}", "╌".repeat(width.saturating_sub(2)));
    Line::styled(rule, Style::new().fg(theme.separator()))
}

/// A line of which the selection takes the upper (`above`) or lower half, in the
/// selection's colour and without the bar. The first column takes only the bar's right
/// half, so the background never reaches past the bar.
pub(super) fn half_line(width: usize, above: bool, theme: Theme) -> Line<'static> {
    let (first, half) = if above {
        ("▗", "▄")
    } else {
        ("▝", "▀")
    };
    let line = format!("{first}{}", half.repeat(width.saturating_sub(1)));
    Line::styled(line, Style::new().fg(theme.selection_bg()))
}

/// What a click on a gap line between two tasks selects, in the list and in the detail:
/// the `selected` one when the line is the half below it (it is the one `above`), else the
/// task `below`, which is none before a header or past the last.
pub(super) fn gap_owner<T: Copy + PartialEq>(
    above: Option<T>,
    below: Option<T>,
    selected: Option<T>,
) -> Option<T> {
    if above.is_some() && above == selected {
        above
    } else {
        below
    }
}

/// In a focused panel, puts the selection bar against the frame: it moves from the first
/// column onto the cell of the frame's left line, from that line on. The right line is left
/// alone; the background stops half a cell short of it. The half lines a comfortable list
/// puts above and below the selection (`▗`, `▝` in the first column) then fill that column
/// too, and leave the frame's line whole.
pub(super) fn bar_against_frame(inner: Rect, buf: &mut Buffer, theme: Theme) {
    let Some(left) = inner.x.checked_sub(1) else {
        return;
    };
    for y in inner.top()..inner.bottom() {
        let cell = &mut buf[(inner.x, y)];
        match cell.symbol() {
            "▌" => {
                cell.set_symbol(" ");
                buf[(left, y)].set_symbol("▐").set_fg(theme.accent());
            }
            "▗" => {
                cell.set_symbol("▄");
            }
            "▝" => {
                cell.set_symbol("▀");
            }
            _ => {}
        }
    }
}

/// A scrollbar along a panel's content, in the last column of the panel: the focused
/// panel's frame, or the column every other panel leaves blank, so nothing moves when it
/// shows. It shows only if some of the `total` lines don't fit; `top` is the first one in
/// view.
pub(super) struct PanelScrollbar {
    /// The panel it scrolls, for the mouse to drag it.
    pub panel: ScrollPanel,
    pub total: usize,
    pub top: usize,
    /// The thick thumb, which only the focused panel gets.
    pub thick: bool,
}

impl PanelScrollbar {
    /// Draws it along `content`'s rows in the last column of `panel`, and returns where, for
    /// the mouse; `None` when the lines fit and it does not show.
    pub(super) fn render(
        self,
        panel: Rect,
        content: Rect,
        buf: &mut Buffer,
        theme: Theme,
    ) -> Option<PanelScroll> {
        let rows = content.height as usize;
        if self.total <= rows || panel.width == 0 || rows == 0 {
            return None;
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
            .thumb_style(theme.text());
        scrollbar.render(track, buf, &mut state);
        Some(PanelScroll {
            panel: self.panel,
            track,
            total: self.total,
            rows,
            top: self.top.min(last),
        })
    }
}

/// With `nav`, draws its button on the first row of `area`, and returns where to click it
/// and the rows below; without it, all of `area` is left.
pub(super) fn button_on_top(
    area: Rect,
    nav: Option<Nav>,
    icons: bool,
    buf: &mut Buffer,
    theme: Theme,
) -> (Option<(Rect, Nav)>, Rect) {
    let Some(nav) = nav else {
        return (None, area);
    };
    let [top, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    (Some((nav_button(nav, icons, top, buf, theme), nav)), rest)
}

/// Draws the button for `nav` at the start of `row`, after the margin, and returns where to
/// click it.
pub(super) fn nav_button(nav: Nav, icons: bool, row: Rect, buf: &mut Buffer, theme: Theme) -> Rect {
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
    Paragraph::new(Line::styled(
        format!("{icon} "),
        Style::new().fg(theme.accent()),
    ))
    .render(area, buf);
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
            panel: ScrollPanel::List,
            total,
            top,
            thick: true,
        };
        assert_eq!(
            bar(4, 0).render(area, content, &mut buf, Theme::default()),
            None
        );
        assert_eq!(column(&buf, 9), "      ");
        // Eight lines in four rows, scrolled to the end: the thumb is the lower half.
        let drawn = bar(8, 4).render(area, content, &mut buf, Theme::default());
        assert_eq!(column(&buf, 9), "   ▐▐ ");
        let track = Rect::new(9, 1, 1, 4);
        assert_eq!(
            drawn,
            Some(PanelScroll {
                panel: ScrollPanel::List,
                track,
                total: 8,
                rows: 4,
                top: 4,
            })
        );
    }

    #[test]
    fn the_thumb_is_where_ratatui_draws_it() {
        for rows in 1..=24u16 {
            let area = Rect::new(0, 0, 3, rows + 2);
            let content = Rect::new(0, 1, 2, rows);
            for total in usize::from(rows) + 1..=8 * usize::from(rows) + 3 {
                for top in [0, 1, total / 3, total / 2, total - usize::from(rows), total] {
                    let mut buf = Buffer::empty(area);
                    let drawn = PanelScrollbar {
                        panel: ScrollPanel::Detail,
                        total,
                        top,
                        thick: false,
                    }
                    .render(area, content, &mut buf, Theme::default())
                    .expect("the lines do not fit");
                    let start = drawn.thumb_start();
                    let expected: String = (0..rows)
                        .map(|row| {
                            let on = (start..start + drawn.thumb_len()).contains(&usize::from(row));
                            if on { SCROLL_THUMB_THIN } else { " " }
                        })
                        .collect();
                    let painted: String = (content.y..content.bottom())
                        .map(|y| buf[(2, y)].symbol())
                        .collect();
                    assert_eq!(painted, expected, "rows {rows}, total {total}, top {top}");
                }
            }
        }
    }

    #[test]
    fn the_button_takes_the_first_row_and_two_columns_after_the_margin() {
        let area = Rect::new(0, 0, 20, 5);
        let mut buf = Buffer::empty(area);
        assert_eq!(
            button_on_top(area, None, false, &mut buf, Theme::default()),
            (None, area)
        );
        let (button, rest) =
            button_on_top(area, Some(Nav::List), false, &mut buf, Theme::default());
        assert_eq!(button, Some((Rect::new(1, 0, 2, 1), Nav::List)));
        assert_eq!(rest, Rect::new(0, 1, 20, 4));
        assert_eq!(buf[(1, 0)].symbol(), "←");
        assert_eq!(buf[(1, 0)].fg, Theme::default().accent());
    }

    #[test]
    fn the_selection_bar_moves_onto_the_frame_of_a_focused_panel() {
        let area = Rect::new(0, 0, 10, 4);
        let mut buf = Buffer::empty(area);
        let inner = panel(area, &mut buf, true, Theme::default());
        assert_eq!(inner, Rect::new(1, 1, 8, 2));
        buf[(1, 2)].set_symbol("▌");
        bar_against_frame(inner, &mut buf, Theme::default());
        assert_eq!(buf[(1, 2)].symbol(), " ");
        assert_eq!(buf[(0, 2)].symbol(), "▐");
        assert_eq!(buf[(0, 1)].symbol(), "│");
    }

    #[test]
    fn the_half_lines_around_a_selection_fill_the_first_column_and_leave_the_frame_whole() {
        let area = Rect::new(0, 0, 10, 5);
        let mut buf = Buffer::empty(area);
        let inner = panel(area, &mut buf, true, Theme::default());
        buf[(1, 1)].set_symbol("▗");
        buf[(1, 2)].set_symbol("▌");
        buf[(1, 3)].set_symbol("▝");
        bar_against_frame(inner, &mut buf, Theme::default());
        let column = |x| (1..4).map(|y| buf[(x, y)].symbol()).collect::<Vec<_>>();
        assert_eq!(column(1), ["▄", " ", "▀"]);
        assert_eq!(column(0), ["│", "▐", "│"]);
    }

    #[test]
    fn a_gap_belongs_to_the_selected_task_above_it_else_to_the_one_below() {
        // The half line below the selected one is its own.
        assert_eq!(gap_owner(Some(1), Some(2), Some(1)), Some(1));
        assert_eq!(gap_owner(Some(1), None, Some(1)), Some(1));
        // Any other gap is the task below's, and nobody's before a header or past the last.
        assert_eq!(gap_owner(Some(1), Some(2), Some(2)), Some(2));
        assert_eq!(gap_owner(Some(1), Some(2), None), Some(2));
        assert_eq!(gap_owner(None, Some(2), Some(2)), Some(2));
        assert_eq!(gap_owner(Some(1), None, Some(3)), None);
        assert_eq!(gap_owner(None::<u8>, None, None), None);
    }
}
