//! What the sidebar, the list and the detail share: the frame of a panel, the selection bar
//! against it, the scrollbar in its last column and the buttons across its top edge.

use crate::tui::shared::factory_layout::FactoryLayout;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, BorderType, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,
    StatefulWidget, Widget, Wrap,
};

use unicode_width::UnicodeWidthStr;

use crate::tui::app::frame_map::{HeaderButton, Nav, PanelScroll, ScrollPanel};
use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;
use crate::tui::view::icons;

/// The part of a scrollbar that shows where the view is; it has no track, so it only adds
/// a mark to the frame. It takes the whole cell of the frame's line, in the terminal's own
/// text color, to stand out from the accent color of the focused panel on any background.
pub(in crate::tui) const SCROLL_THUMB: &str = "█";

/// The thumb of a panel without the focus: a thin line in the terminal's text color over its
/// faint frame. Only the focused panel gets the thick one, a second cue for the focus.
pub(in crate::tui) const SCROLL_THUMB_THIN: &str = "│";

/// How the list or the detail sits on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) struct PanelProps {
    /// It has the keys: its frame shows, and its scrollbar is thick.
    pub focused: bool,
    /// It has a frame, beside another panel; a lone panel has none.
    pub framed: bool,
    /// The button across its frame's top edge, if it has one.
    pub nav: Option<Nav>,
}

/// Draws a panel's frame and returns the area inside it: thin rounded lines, of the accent
/// color on the focused panel and of the faint color of the rules between tasks on the
/// others.
pub(super) fn panel(area: Rect, buf: &mut Buffer, focused: bool, theme: Theme) -> Rect {
    let color = if focused {
        theme.accent()
    } else {
        theme.separator()
    };
    let block = Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(color));
    let inner = block.inner(area);
    block.render(area, buf);
    inner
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
/// column onto the cell of the frame's left line, from that line on. A list without a frame
/// and the detail have a column of margin there instead, which takes it the same way. The right line is left
/// alone; the background stops half a cell short of it. The half lines a comfortable list
/// puts above and below the selection (`▗`, `▝` in the first column) then fill that column
/// too, and leave the frame's line whole. On their way to the terminal, `solid_bars`
/// (`terminal_app.rs`) paints every `▌ ▐` as a whole cell in the accent and empties `▗ ▝`,
/// so this buffer keeps the glyphs but the terminal shows no gap.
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

/// With `nav`, draws its button across the top edge of the panel `outer`, after the
/// corner and one cell of the line, with a blank cell on each side to set it off the
/// line, and returns where to click it.
pub(super) fn button_on_frame(
    outer: Rect,
    nav: Option<Nav>,
    icons: bool,
    buf: &mut Buffer,
    theme: Theme,
) -> Option<(Rect, Nav)> {
    let nav = nav?;
    let row = Rect {
        x: outer.x.saturating_add(2).min(outer.right()),
        width: outer.width.saturating_sub(2),
        height: outer.height.min(1),
        ..outer
    };
    if row.width > 0 && row.height > 0 {
        buf[(row.x, row.y)].set_symbol(" ");
    }
    Some((nav_button(nav, icons, row, buf, theme), nav))
}

/// Draws the button of the sidebar at the right of its column `area`'s top edge, and
/// returns where to click it: it points out of the screen when it `hides` the sidebar, and
/// back in when it keeps it.
pub(super) fn fold_button(
    hides: bool,
    icons: bool,
    area: Rect,
    buf: &mut Buffer,
    theme: Theme,
) -> Rect {
    let icon = match (hides, icons) {
        (true, true) => icons::ANGLES_LEFT,
        (true, false) => "«",
        (false, true) => icons::ANGLES_RIGHT,
        (false, false) => "»",
    };
    let width = 2.min(area.width);
    let at = Rect {
        x: area.right().saturating_sub(width + 2).max(area.x),
        width,
        height: area.height.min(1),
        ..area
    };
    // On the frame's top edge, with a blank cell before it as the one after.
    if at.x > area.x && at.height > 0 {
        buf[(at.x - 1, at.y)].set_symbol(" ");
    }
    Paragraph::new(Line::styled(
        format!("{icon} "),
        Style::new().fg(theme.accent()),
    ))
    .render(at, buf);
    at
}

/// Draws the button that puts the list or the open task over the whole screen (`maximized` false) or
/// back at the right of `row`, and returns where to click it.
pub(super) fn maximize_button(
    maximized: bool,
    icons: bool,
    row: Rect,
    buf: &mut Buffer,
    theme: Theme,
) -> Rect {
    let icon = match (maximized, icons) {
        (false, true) => icons::EXPAND,
        (false, false) => "⤢",
        (true, true) => icons::COMPRESS,
        (true, false) => "⤡",
    };
    let width = 2.min(row.width);
    let at = Rect {
        x: row.right().saturating_sub(width + 2).max(row.x),
        width,
        height: row.height.min(1),
        ..row
    };
    // A blank cell before it as the one after, to set it off the frame's line.
    if at.x > row.x && at.height > 0 {
        buf[(at.x - 1, at.y)].set_symbol(" ");
    }
    Paragraph::new(Line::styled(
        format!("{icon} "),
        Style::new().fg(theme.accent()),
    ))
    .render(at, buf);
    at
}

/// The top line of a lone panel, the same as a frame's top edge, in `row`; it leaves room
/// for the button at its start.
pub(super) fn top_line(row: Rect, buf: &mut Buffer, theme: Theme) {
    if row.height == 0 {
        return;
    }
    let style = Style::new().fg(theme.accent());
    for x in row.x.saturating_add(4)..row.right() {
        buf[(x, row.y)].set_symbol("─").set_style(style);
    }
}

/// Draws the buttons that switch the factory view, choose the completed tasks, filter the
/// list by labels and search it centered on `row`, the top edge of the list, between the
/// buttons at its ends, with a blank before the first and after the last,
/// and returns where to click them. With icons each one is its icon and, with `key_hints`, its
/// key in brackets, with a bit of the line between each two; when they do not fit the keys
/// go first, then the bits of line. Without icons each one is its name in a box, and when the
/// names do not all fit, its key; those that still do not fit go, from the first. The factory
/// view has the completed button too, but no search, and after its own the one that chooses its
/// `layout`, which names it: beside its icon, or without icons in its box, which like the others
/// holds only the key when the names do not all fit. `factory` is `None` when the view has no
/// factory (only a project's view can), which has no button, and otherwise whether the factory
/// view is on.
pub(super) fn list_buttons(
    icons: bool,
    key_hints: bool,
    factory: Option<bool>,
    layout: FactoryLayout,
    row: Rect,
    buf: &mut Buffer,
    theme: Theme,
) -> Vec<(Rect, HeaderButton)> {
    if row.height == 0 {
        return Vec::new();
    }
    // From the right: the corner, a `─`, the maximize button's two columns and its blank
    // (five columns, `maximize_button`), then three `─` and the blank after the last button.
    let last_end = row.right().saturating_sub(9);
    let room = usize::from(last_end.saturating_sub(row.x + 4));
    let mut buttons = list_button_texts((factory, layout), icons, key_hints, room);
    let gap = fit_list_buttons(&mut buttons, icons, room);
    if buttons.is_empty() {
        return Vec::new();
    }
    // Centered on the panel, but never over the buttons at either end.
    let width = list_buttons_width(&buttons, gap);
    let centered = (row.x + row.width / 2).saturating_sub(width / 2);
    let mut x = centered.clamp(row.x + 4, last_end - width);
    let mut drawn = Vec::new();
    for button in buttons {
        let on = button.which == HeaderButton::Factory && factory == Some(true);
        let at = draw_list_button(&button, (x, row.y), (icons, on), buf, theme);
        drawn.push((at, button.which));
        x += at.width + gap;
    }
    drawn
}

/// A button on the list's top edge: what it shows, the key after it in a dim color, if
/// any, and what it does.
struct ListButton {
    text: String,
    key: String,
    which: HeaderButton,
}

/// The list's buttons, in order, as they show when there is room for all of `room`: their
/// icon, followed by their key with `key_hints`, or their name in a box; when the names do
/// not all fit, the key that does the same in a box.
fn list_button_texts(
    (factory, layout): (Option<bool>, FactoryLayout),
    icons: bool,
    key_hints: bool,
    room: usize,
) -> Vec<ListButton> {
    let on = factory == Some(true);
    let mut buttons = Vec::new();
    if factory.is_some() {
        buttons.push((
            icons::FACTORY,
            fl!("tui-header-factory-button"),
            "f",
            HeaderButton::Factory,
        ));
    }
    if on {
        buttons.push((
            icons::COLUMNS,
            layout.label(),
            "F",
            HeaderButton::FactoryLayout,
        ));
    }
    buttons.push((
        icons::DONE_FILTER,
        fl!("tui-hint-completed"),
        "c",
        HeaderButton::CycleDone,
    ));
    buttons.push((
        icons::TAG,
        fl!("tui-header-labels-button"),
        "l",
        HeaderButton::FilterLabels,
    ));
    // The factory view has no search: its results would come without the stages.
    if !on {
        buttons.push((
            icons::SEARCH,
            fl!("tui-hint-search"),
            "s",
            HeaderButton::Search,
        ));
    }
    let names: usize = buttons.iter().map(|(_, name, ..)| name.width() + 3).sum();
    let short = names.saturating_sub(1) > room;
    let texts = buttons.into_iter().map(|(icon, name, key, which)| {
        // The layout is read on its button, so its name stays beside the icon.
        let icon = match which {
            HeaderButton::FactoryLayout => format!("{icon} {name}"),
            _ => icon.to_string(),
        };
        let (text, key) = match (icons, short) {
            (true, _) if key_hints => (format!("{icon} "), format!("[{key}]")),
            (true, _) => (format!("{icon} "), String::new()),
            (false, false) => (format!(" {name} "), String::new()),
            (false, true) => (format!(" {key} "), String::new()),
        };
        ListButton { text, key, which }
    });
    texts.collect()
}

/// Makes `buttons` fit in `room` and returns the gap between each two: with icons, a bit
/// of the line sets each one off the next. When they do not fit, the keys go first, then
/// the bits of line, then the buttons, from the first.
fn fit_list_buttons(buttons: &mut Vec<ListButton>, icons: bool, room: usize) -> u16 {
    let mut gap: u16 = if icons { 3 } else { 1 };
    let over = |buttons: &[ListButton], gap| usize::from(list_buttons_width(buttons, gap)) > room;
    if over(buttons, gap) {
        for button in buttons.iter_mut() {
            button.key.clear();
        }
    }
    if over(buttons, gap) {
        gap = 1;
    }
    while !buttons.is_empty() && over(buttons, gap) {
        buttons.remove(0);
    }
    gap
}

/// The width of `buttons` with `gap` between each two.
fn list_buttons_width(buttons: &[ListButton], gap: u16) -> u16 {
    let widths: usize = buttons
        .iter()
        .map(|button| button.text.width() + button.key.width() + usize::from(gap))
        .sum();
    to_u16(widths.saturating_sub(usize::from(gap)))
}

/// Draws `button` from `at` with a blank on each side, in the warning color when `on`, and
/// in a box without `icons`; returns where to click it.
fn draw_list_button(
    button: &ListButton,
    (x, y): (u16, u16),
    (icons, on): (bool, bool),
    buf: &mut Buffer,
    theme: Theme,
) -> Rect {
    let width = to_u16(button.text.width() + button.key.width());
    let at = Rect::new(x, y, width, 1);
    let color = if on {
        theme.link_color()
    } else {
        theme.accent()
    };
    let style = if icons {
        Style::new().fg(color)
    } else {
        Style::new().fg(color).bg(theme.selection_bg())
    };
    buf[(x - 1, y)].set_symbol(" ");
    Paragraph::new(Line::from(vec![
        Span::styled(button.text.clone(), style),
        Span::styled(button.key.clone(), Style::new().fg(theme.dim_color())),
    ]))
    .render(at, buf);
    buf[(x + width, y)].set_symbol(" ");
    at
}

/// Draws the button for `nav` at the start of `row`, after the margin, and returns where to
/// click it.
pub(super) fn nav_button(nav: Nav, icons: bool, row: Rect, buf: &mut Buffer, theme: Theme) -> Rect {
    let icon = match (nav, icons) {
        // Both bring back what is to the left: the sidebar, or the list over a lone detail.
        (_, true) => icons::ANGLES_LEFT,
        (_, false) => "«",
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

/// Draws `text` in the middle of `area`, horizontally and vertically. It wraps in a narrow
/// area instead of being cut; if it is taller than the area it starts at the top and is clipped.
pub(in crate::tui) fn centered_text(area: Rect, text: String, style: Style, buf: &mut Buffer) {
    centered_line(area, Text::from(text), style, buf);
}

/// Like [`centered_text`] for styled text.
pub(in crate::tui) fn centered_line(area: Rect, text: Text<'_>, style: Style, buf: &mut Buffer) {
    let paragraph = Paragraph::new(text)
        .style(style)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    let height = to_u16(paragraph.line_count(area.width)).min(area.height);
    let at = Rect {
        y: area.y + (area.height - height) / 2,
        height,
        ..area
    };
    paragraph.render(at, buf);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(buf: &Buffer, x: u16) -> String {
        (0..buf.area.height).map(|y| buf[(x, y)].symbol()).collect()
    }

    fn rows(buf: &Buffer) -> Vec<String> {
        (0..buf.area.height)
            .map(|y| {
                let row: String = (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect();
                row.trim_end().to_string()
            })
            .collect()
    }

    #[test]
    fn a_view_without_a_factory_has_no_factory_button() {
        let has = |factory| {
            list_button_texts((factory, FactoryLayout::Auto), true, true, 80)
                .iter()
                .any(|b| b.which == HeaderButton::Factory)
        };
        assert!(!has(None));
        assert!(has(Some(false)));
        assert!(has(Some(true)));
        for factory in [None, Some(false), Some(true)] {
            let buttons = list_button_texts((factory, FactoryLayout::Auto), true, true, 80);
            assert!(buttons.iter().any(|b| b.which == HeaderButton::CycleDone));
        }
    }

    #[test]
    fn centered_text_sits_in_the_middle_and_wraps_when_narrow() {
        let draw = |area: Rect, text: &str| {
            let mut buf = Buffer::empty(area);
            centered_text(area, text.into(), Style::new(), &mut buf);
            rows(&buf)
        };
        let wide = draw(Rect::new(0, 0, 10, 5), "abcd");
        assert_eq!(wide, ["", "", "   abcd", "", ""]);
        let narrow = draw(Rect::new(0, 0, 6, 5), "ab cd ef");
        assert_eq!(narrow, ["", " ab cd", "  ef", "", ""]);
        let tiny = draw(Rect::new(0, 0, 6, 1), "ab cd ef");
        assert_eq!(tiny, [" ab cd"]);
        assert_eq!(draw(Rect::new(0, 0, 6, 0), "x"), Vec::<String>::new());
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
        assert_eq!(column(&buf, 9), "   ██ ");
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
                        panel: ScrollPanel::Detail(nudo_core::model::TaskId::now_v7()),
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
    fn the_button_crosses_the_top_edge_set_off_by_a_blank_cell_on_each_side() {
        let area = Rect::new(0, 0, 20, 5);
        let mut buf = Buffer::empty(area);
        assert_eq!(
            button_on_frame(area, None, false, &mut buf, Theme::default()),
            None
        );
        let button = button_on_frame(area, Some(Nav::List), false, &mut buf, Theme::default());
        assert_eq!(button, Some((Rect::new(3, 0, 2, 1), Nav::List)));
        assert_eq!(buf[(2, 0)].symbol(), " ");
        assert_eq!(buf[(3, 0)].symbol(), "«");
        assert_eq!(buf[(4, 0)].symbol(), " ");
        assert_eq!(buf[(3, 0)].fg, Theme::default().accent());
    }

    #[test]
    fn the_maximize_button_sits_at_the_right_of_the_top_edge() {
        let area = Rect::new(0, 0, 20, 5);
        let mut buf = Buffer::empty(area);
        let button = maximize_button(false, false, area, &mut buf, Theme::default());
        assert_eq!(button, Rect::new(16, 0, 2, 1));
        assert_eq!(buf[(16, 0)].symbol(), "⤢");
        let button = maximize_button(true, false, area, &mut buf, Theme::default());
        assert_eq!(buf[(button.x, 0)].symbol(), "⤡");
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
