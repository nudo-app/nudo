//! The frame the popups share: no border, a surface of its own ([`Theme::popup`]), a bold
//! heading with a faint `esc` at the right, an optional subtitle and search field, the
//! popup's own rows, and its keys on the bottom rows, wrapped between entries, all two columns in from the edges.
//! The popup draws its rows in the area this hands back.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use crate::tui::shared::text::{split_hints, to_u16, truncate};
use crate::tui::shared::theme::Theme;

/// Width of a popup, as far as the screen allows.
pub(in crate::tui) const PANEL_WIDTH: u16 = 60;

/// Columns between a popup's edges and its text.
pub(in crate::tui) const PAD: u16 = 2;

/// What goes around a popup's rows.
pub(in crate::tui) struct Panel<'a> {
    pub heading: &'a str,
    /// Under the heading, wrapped to two rows at most.
    pub subtitle: Option<&'a str>,
    /// What is typed, when the popup has a search field.
    pub search: Option<&'a str>,
    /// The keys at the foot, such as «enter save · esc cancel». When they do not fit on
    /// one row they go on to the next, and the popup grows by those rows.
    pub hint: &'a str,
}

/// Where a drawn panel put things.
pub(in crate::tui) struct PanelAreas {
    pub popup: Rect,
    /// The rows' area: the popup's full width, so a selection fills the row. Text goes
    /// [`PAD`] columns in, `room` wide.
    pub body: Rect,
    pub room: usize,
    /// Where the terminal cursor goes after the search text, unless the screen is too
    /// short for the search row.
    pub cursor: Option<Position>,
    /// Where each entry of the hint is, in its order, to click it. Those with no room have
    /// none.
    pub keys: Vec<Rect>,
}

impl Panel<'_> {
    /// Columns of text in a popup on a screen of this size.
    pub fn room(area: Rect) -> usize {
        Self::room_in(area, PANEL_WIDTH)
    }

    /// Columns of text in a popup `width` columns wide, as far as the screen allows.
    pub fn room_in(area: Rect, width: u16) -> usize {
        usize::from(width.min(area.width).saturating_sub(2 * PAD))
    }

    /// The rows around the body of a popup `width` columns wide: a padding row, the
    /// heading, the subtitle, a blank row, the search field and a blank row when there is
    /// one, and below the body a blank row, the rows of keys (one or more) and a padding row.
    pub fn chrome_in(&self, area: Rect, width: u16) -> usize {
        let subtitle = self.subtitle_rows(Self::room_in(area, width)).len();
        1 + 1
            + subtitle
            + 1
            + if self.search.is_some() { 2 } else { 0 }
            + 2
            + self.hint_row_count(Self::room_in(area, width))
    }

    fn hint_row_count(&self, room: usize) -> usize {
        hint_rows(self.hint, room).len().max(1)
    }

    fn subtitle_rows(&self, room: usize) -> Vec<String> {
        self.subtitle
            .map_or_else(Vec::new, |s| wrap_words(s, room, 2))
    }

    /// Draws the panel centered in `area`, tall enough for `body_rows` rows as far as the
    /// screen allows, and clears what is under it.
    pub fn render(
        &self,
        area: Rect,
        buf: &mut Buffer,
        theme: Theme,
        body_rows: usize,
    ) -> PanelAreas {
        self.render_in(area, buf, theme, body_rows, PANEL_WIDTH)
    }

    /// [`Panel::render`] for a popup `width` columns wide, as far as the screen allows.
    pub fn render_in(
        &self,
        area: Rect,
        buf: &mut Buffer,
        theme: Theme,
        body_rows: usize,
        width: u16,
    ) -> PanelAreas {
        let room = Self::room_in(area, width);
        let width = width.min(area.width);
        let esc = fl!("tui-popup-esc");
        let heading = truncate(self.heading, room.saturating_sub(esc.width() + 2));
        let subtitle = self.subtitle_rows(room);
        let height = to_u16(self.chrome_in(area, width) + body_rows).min(area.height);
        let popup = Rect {
            x: area.x + (area.width - width) / 2,
            y: area.y + (area.height - height) / 2,
            width,
            height,
        };
        Clear.render(popup, buf);
        buf.set_style(popup, Style::new().bg(theme.popup()));
        let line_at = |row: usize| Rect {
            x: popup.x + PAD,
            y: popup.y + to_u16(row),
            width: to_u16(room),
            height: 1,
        };
        let fits = |row: usize| row < usize::from(popup.height);
        let mut row = 1;
        if fits(row) {
            let at = line_at(row);
            Paragraph::new(Line::styled(
                heading,
                theme.text().add_modifier(Modifier::BOLD),
            ))
            .render(at, buf);
            let esc_width = to_u16(esc.width());
            let esc_at = Rect {
                x: at.right().saturating_sub(esc_width),
                width: esc_width,
                ..at
            };
            Paragraph::new(Line::styled(esc, theme.dim())).render(esc_at, buf);
        }
        row += 1;
        for line in subtitle {
            if fits(row) {
                Paragraph::new(Line::styled(line, theme.dim())).render(line_at(row), buf);
            }
            row += 1;
        }
        row += 1;
        let mut cursor = None;
        if let Some(query) = self.search {
            let input = line_at(row);
            if fits(row) {
                let typed = if query.is_empty() {
                    Line::styled(fl!("tui-hint-search"), theme.dim())
                } else {
                    Line::styled(query.to_string(), theme.text())
                };
                Paragraph::new(typed).render(input, buf);
                let x = input.x.saturating_add(to_u16(query.width()));
                cursor = Some(Position::new(
                    x.min(input.right().saturating_sub(1)),
                    input.y,
                ));
            }
            row += 2;
        }
        let hints = hint_rows(self.hint, room);
        let hint_count = hints.len().max(1);
        let visible = usize::from(popup.height).saturating_sub(row + 2 + hint_count);
        let body = Rect {
            x: popup.x,
            y: popup.y + to_u16(row),
            width: popup.width,
            height: to_u16(visible),
        };
        let first_keys_row = usize::from(popup.height).saturating_sub(1 + hint_count);
        let keys = draw_hints(&hints, first_keys_row, row, line_at, buf, theme);
        PanelAreas {
            popup,
            body,
            room,
            cursor,
            keys,
        }
    }
}

/// Draws the rows of keys from row `first` of the popup down, those below row `below`, and
/// returns where each entry is.
fn draw_hints(
    hints: &[Vec<(&str, &str)>],
    first: usize,
    below: usize,
    line_at: impl Fn(usize) -> Rect,
    buf: &mut Buffer,
    theme: Theme,
) -> Vec<Rect> {
    let mut keys = Vec::new();
    for (i, entries) in hints.iter().enumerate() {
        let keys_row = first + i;
        if keys_row > below {
            let line = line_at(keys_row);
            Paragraph::new(key_hints(entries, theme)).render(line, buf);
            let mut x = line.x;
            for (key, what) in entries {
                let width = to_u16(entry_width(key, what));
                keys.push(Rect { x, width, ..line }.intersection(line));
                x = x.saturating_add(width + to_u16(HINT_GAP));
            }
        }
    }
    keys
}

/// `text` in lines of up to `width` columns, broken between words, at most `max` of them;
/// the last one ends in `…` when the text goes on.
pub(super) fn wrap_words(text: &str, width: usize, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let wanted = if line.is_empty() {
            word.width()
        } else {
            line.width() + 1 + word.width()
        };
        if wanted > width && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    if lines.len() > max {
        let rest = lines.split_off(max - 1).join(" ");
        lines.push(truncate(&format!("{rest} …"), width));
        lines.truncate(max);
    }
    lines.into_iter().map(|l| truncate(&l, width)).collect()
}

/// Columns between two entries of a popup's keys.
const HINT_GAP: usize = 3;

/// Columns an entry of the keys takes: the key and, when there is one, a space and what it does.
fn entry_width(key: &str, what: &str) -> usize {
    key.width() + if what.is_empty() { 0 } else { 1 + what.width() }
}

/// The entries of a popup's keys laid out in rows of up to `room` columns, broken between
/// entries and never inside one. An entry wider than a row goes alone on its own row and
/// is cut on the right when drawn: the only case where anything is cut.
fn hint_rows(hint: &str, room: usize) -> Vec<Vec<(&str, &str)>> {
    let mut rows: Vec<Vec<(&str, &str)>> = Vec::new();
    let mut used = 0;
    for (key, what) in split_hints(hint) {
        let width = entry_width(key, what);
        match rows.last_mut() {
            Some(row) if used + HINT_GAP + width <= room => {
                row.push((key, what));
                used += HINT_GAP + width;
            }
            _ => {
                rows.push(vec![(key, what)]);
                used = width;
            }
        }
    }
    rows
}

/// One row of a popup's keys, such as «space check · enter save»: each key in the text's
/// color and what it does faint, a wide gap between them.
fn key_hints(entries: &[(&str, &str)], theme: Theme) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, (key, what)) in entries.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(" ".repeat(HINT_GAP)));
        }
        spans.push(Span::styled(
            (*key).to_string(),
            theme.text().add_modifier(Modifier::BOLD),
        ));
        if !what.is_empty() {
            spans.push(Span::styled(format!(" {what}"), theme.dim()));
        }
    }
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel<'a>(search: Option<&'a str>, subtitle: Option<&'a str>) -> Panel<'a> {
        Panel {
            heading: "Heading",
            subtitle,
            search,
            hint: "enter ok · esc cancel",
        }
    }

    fn text(buf: &Buffer, y: u16) -> String {
        (0..buf.area.width)
            .map(|x| buf[(x, y)].symbol())
            .collect::<String>()
    }

    #[test]
    fn esc_is_at_the_right_of_the_heading_and_the_hints_two_rows_from_the_bottom() {
        let area = Rect::new(0, 0, 80, 30);
        let mut buf = Buffer::empty(area);
        let areas = panel(None, None).render(area, &mut buf, Theme::default(), 3);
        let popup = areas.popup;
        let heading = text(&buf, popup.y + 1);
        assert!(heading.contains("Heading"), "{heading}");
        assert!(heading.trim_end().ends_with("esc"), "{heading}");
        let hints = text(&buf, popup.bottom() - 2);
        assert!(hints.contains("enter ok"), "{hints}");
        assert_eq!(areas.body.height, 3);
        assert_eq!(areas.body.width, popup.width);
        assert!(areas.cursor.is_none());
    }

    #[test]
    fn the_popup_is_sixty_columns_wide_or_the_screen_and_centered() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 100, 30));
        let wide = panel(None, None).render(buf.area, &mut buf, Theme::default(), 1);
        assert_eq!((wide.popup.width, wide.popup.x), (PANEL_WIDTH, 20));
        assert_eq!(wide.room, 56);
        let mut buf = Buffer::empty(Rect::new(0, 0, 30, 30));
        let narrow = panel(None, None).render(buf.area, &mut buf, Theme::default(), 1);
        assert_eq!((narrow.popup.width, narrow.popup.x), (30, 0));
    }

    #[test]
    fn a_search_field_puts_the_cursor_after_the_text() {
        let area = Rect::new(0, 0, 80, 30);
        let mut buf = Buffer::empty(area);
        let areas = panel(Some("abc"), Some("sub")).render(area, &mut buf, Theme::default(), 2);
        let cursor = areas.cursor.unwrap();
        assert_eq!(cursor.x, areas.popup.x + PAD + 3);
        assert!(text(&buf, cursor.y).contains("abc"));
        assert!(text(&buf, areas.popup.y + 2).contains("sub"));
    }

    #[test]
    fn the_hints_stay_on_one_row_when_they_fit() {
        let rows = hint_rows("enter ok · esc cancel", 40);
        assert_eq!(rows, vec![vec![("enter", "ok"), ("esc", "cancel")]]);
    }

    #[test]
    fn the_hints_break_between_entries_when_they_do_not_fit() {
        // "enter ok" is 8 columns, "esc cancel" 10 and the gap 3: 21 fit; "tab next" does not.
        let rows = hint_rows("enter ok · esc cancel · tab next", 21);
        assert_eq!(
            rows,
            vec![
                vec![("enter", "ok"), ("esc", "cancel")],
                vec![("tab", "next")]
            ]
        );
    }

    #[test]
    fn an_entry_wider_than_the_row_goes_alone_and_whole() {
        let rows = hint_rows("enter ok · esc cancel everything", 6);
        assert_eq!(
            rows,
            vec![vec![("enter", "ok")], vec![("esc", "cancel everything")]]
        );
    }

    #[test]
    fn hints_flow_onto_more_rows_and_the_popup_grows() {
        let hint = "enter ok · esc cancel · tab next · space check";
        let wrapped = Panel {
            hint,
            ..panel(None, None)
        };
        let render = |width: u16| {
            let area = Rect::new(0, 0, width, 30);
            let mut buf = Buffer::empty(area);
            let areas = wrapped.render(area, &mut buf, Theme::default(), 3);
            (areas, buf)
        };
        let (wide, _) = render(80);
        let (narrow, buf) = render(30);
        assert_eq!(wide.body.height, 3);
        assert_eq!(narrow.body.height, 3);
        assert!(narrow.popup.height > wide.popup.height);
        let foot: String = (narrow.body.bottom()..narrow.popup.bottom())
            .map(|y| text(&buf, y))
            .collect();
        assert!(foot.contains("esc cancel"), "{foot}");
        assert!(foot.contains("space check"), "{foot}");
    }

    #[test]
    fn a_tiny_screen_draws_without_panic_and_without_a_cursor() {
        let area = Rect::new(0, 0, 10, 5);
        let mut buf = Buffer::empty(area);
        let areas =
            panel(Some("x"), Some("a long subtitle")).render(area, &mut buf, Theme::default(), 20);
        assert!(areas.popup.height <= 5);
        assert!(areas.cursor.is_none());
    }
}
