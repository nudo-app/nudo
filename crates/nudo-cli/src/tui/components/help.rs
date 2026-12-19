//! The popup that lists the keys, read from the `keymap` table, and scrolls while it does
//! not fit. It knows nothing of `App`: the keys that move it are its own (they never close
//! it, even when it fits, so the wheel, which arrives as `↓`/`↑`, leaves it open), and any
//! other key closes it, which the caller does.

use std::convert::Infallible;

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use super::Outcome;
use super::panel::{PAD, Panel, PanelAreas};
use crate::tui::shared::keymap::{self, Action, PAGE_LINES};
use crate::tui::shared::text::{to_u16, wrap};
use crate::tui::shared::theme::Theme;

/// Width of the help, wider than the other popups so that most descriptions fit on one
/// row beside their keys, as far as the screen allows.
const HELP_WIDTH: u16 = 80;

/// The help popup and how far it is scrolled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Help {
    scroll: HelpScroll,
}

/// What a frame drew of the help: how far it scrolled, and where, for the scrollbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpDrawn {
    pub scroll: HelpScroll,
    pub popup: Rect,
    /// The rows of text, without the padding at the sides.
    pub text: Rect,
    /// Every row of the help, wrapped for this width.
    pub total: usize,
}

/// How far the help is scrolled. Only drawing knows the size of the window, so each frame
/// settles it for the window it draws in and [`Help::drawn`] keeps that: a window resized
/// while the help is open may leave less to scroll, or nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HelpScroll {
    /// First visible row.
    pub offset: usize,
    /// Largest `offset` for the window it was last drawn in, 0 when it fits (or before it
    /// is drawn).
    pub last: usize,
}

impl Help {
    /// The keys that move scroll it, within `[0, last]`, and are consumed even when it fits
    /// in full (then there is nothing to move). Any other key cancels it.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<Infallible> {
        let HelpScroll { offset: line, last } = self.scroll;
        let line = match keymap::action(key).map(Action::plain) {
            Some(Action::MoveDown) => line + 1,
            Some(Action::MoveUp) => line.saturating_sub(1),
            Some(Action::PageDown) => line + PAGE_LINES,
            Some(Action::PageUp) => line.saturating_sub(PAGE_LINES),
            Some(Action::Top) => 0,
            Some(Action::Bottom) => last,
            _ => return Outcome::Cancel,
        };
        self.scroll.offset = line.min(last);
        Outcome::Consumed
    }

    /// Scrolls so that `line` is the first visible row, as dragging its scrollbar does,
    /// within `[0, last]`.
    pub fn scroll_to(&mut self, line: usize) {
        self.scroll.offset = line.min(self.scroll.last);
    }

    /// Takes in how far the frame that drew it scrolled it (see [`Help::render`]).
    pub fn drawn(&mut self, scroll: HelpScroll) {
        self.scroll = scroll;
    }

    /// Draws the popup in the middle of `area`, scrolled as far as the keys took it and
    /// the window allows, and returns what it drew.
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: Theme) -> HelpDrawn {
        let room = Panel::room_in(area, HELP_WIDTH);
        // A blank column after the keys keeps them off the scrollbar.
        let lines = help_lines(room.saturating_sub(1), theme);
        let heading = fl!("tui-help-heading");
        let (close, scroll) = (fl!("tui-help-hint"), fl!("tui-help-hint-scroll"));
        let mut panel = Panel {
            heading: &heading,
            subtitle: None,
            search: None,
            hint: &close,
        };
        // Whether it scrolls decides the hint, which the panel needs before it is drawn.
        let available = usize::from(area.height).saturating_sub(panel.chrome_in(area, HELP_WIDTH));
        if lines.len() > available {
            panel.hint = &scroll;
        }
        let PanelAreas { popup, body, .. } =
            panel.render_in(area, buf, theme, lines.len(), HELP_WIDTH);
        // A window resized while the help is open may leave the offset past the end.
        let last = lines.len().saturating_sub(usize::from(body.height));
        let offset = self.scroll.offset.min(last);
        let text = Rect {
            x: body.x + PAD,
            width: to_u16(room),
            ..body
        };
        let total = lines.len();
        Paragraph::new(lines)
            .scroll((to_u16(offset), 0))
            .render(text, buf);
        HelpDrawn {
            scroll: HelpScroll { offset, last },
            popup,
            text,
            total,
        }
    }
}

/// The rows of the help `room` columns wide: each group under its title in the dim colour,
/// a blank row before every group but the first, and in each row a bullet, the description,
/// wrapped short of the row's keys and under itself, and the keys at the right end of its first
/// line.
fn help_lines(room: usize, theme: Theme) -> Vec<Line<'static>> {
    const BULLET: &str = "• ";
    let mut lines = Vec::new();
    for (i, (title, rows)) in keymap::help_groups().enumerate() {
        if i > 0 {
            lines.push(Line::raw(""));
        }
        lines.push(Line::styled(title, theme.dim()));
        for (keys, what) in rows {
            // The bullet and its space before the description, and a gap of two columns
            // between it and the row's keys.
            let text_room = room
                .saturating_sub(BULLET.width() + keys.width() + 2)
                .max(1);
            let mut text = wrap(&what, text_room).into_iter();
            let first = text.next().unwrap_or_default();
            let pad = room.saturating_sub(BULLET.width() + first.width() + keys.width());
            let mut line = vec![
                Span::styled(BULLET, theme.dim()),
                Span::raw(first),
                Span::raw(" ".repeat(pad)),
            ];
            line.extend(key_spans(keys, theme));
            lines.push(Line::from(line));
            let indent = " ".repeat(BULLET.width());
            lines.extend(text.map(|row| Line::raw(format!("{indent}{row}"))));
        }
    }
    lines
}

/// The keys of a row in the accent colour, and the ` | ` and ` / ` between them in the dim
/// one. A `/` that is a key, as in `s | /`, has no spaces on both sides.
fn key_spans(keys: &'static str, theme: Theme) -> Vec<Span<'static>> {
    let accent = Style::new().fg(theme.accent());
    let mut spans = Vec::new();
    let mut rest = keys;
    while let Some(at) = [" | ", " / "].iter().filter_map(|sep| rest.find(sep)).min() {
        spans.push(Span::styled(&rest[..at], accent));
        spans.push(Span::styled(&rest[at..at + 3], theme.dim()));
        rest = &rest[at + 3..];
    }
    spans.push(Span::styled(rest, accent));
    spans
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};

    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn press(help: &mut Help, code: KeyCode) -> Outcome<Infallible> {
        help.handle_key(key(code))
    }

    /// The help drawn over a blank screen of this size, as text, scrolled as that frame
    /// left it.
    fn draw(help: &mut Help, width: u16, height: u16) -> String {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        let drawn = help.render(area, &mut buf, Theme::default());
        help.drawn(drawn.scroll);
        (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The description of the first key and of the last one.
    fn first_and_last() -> (String, String) {
        let rows: Vec<_> = keymap::help_rows().collect();
        let first = rows.first().unwrap().1.clone();
        let last = rows.last().unwrap().1.clone();
        (first, last)
    }

    /// The first word of `text`, which shows even when the rest wraps.
    fn word(text: &str) -> &str {
        text.split_whitespace().next().unwrap()
    }

    #[test]
    fn a_help_that_does_not_fit_says_it_scrolls_and_starts_at_the_top() {
        let mut help = Help::default();
        let screen = draw(&mut help, 60, 12);
        assert!(screen.contains("↑↓ scroll"), "{screen}");
        let (first, _) = first_and_last();
        assert!(screen.contains(word(&first)), "{screen}");
    }

    #[test]
    fn the_arrows_scroll_and_come_back() {
        let mut help = Help::default();
        draw(&mut help, 60, 12);
        for code in [KeyCode::Down, KeyCode::Down] {
            assert_eq!(press(&mut help, code), Outcome::Consumed, "{code:?}");
        }
        assert_eq!(help.scroll.offset, 2);
        for code in [KeyCode::Up, KeyCode::Up, KeyCode::Up] {
            assert_eq!(press(&mut help, code), Outcome::Consumed, "{code:?}");
        }
        assert_eq!(help.scroll.offset, 0, "it stops at the top");
    }

    #[test]
    fn end_goes_to_the_last_row_and_down_there_keeps_it_open() {
        let mut help = Help::default();
        draw(&mut help, 60, 12);
        assert_eq!(press(&mut help, KeyCode::End), Outcome::Consumed);
        let last = help.scroll.last;
        assert!(last > 0);
        assert_eq!(help.scroll.offset, last);
        assert_eq!(press(&mut help, KeyCode::Down), Outcome::Consumed);
        assert_eq!(help.scroll.offset, last, "it stops at the bottom");
        let screen = draw(&mut help, 60, 12);
        let (_, quit) = first_and_last();
        assert!(screen.contains(word(&quit)), "{screen}");

        assert_eq!(press(&mut help, KeyCode::Home), Outcome::Consumed);
        assert_eq!(help.scroll.offset, 0);
    }

    #[test]
    fn the_page_keys_scroll_ten_rows_within_the_ends() {
        let mut help = Help::default();
        draw(&mut help, 60, 8);
        let last = help.scroll.last;
        assert!(last > 10, "{last}");
        assert_eq!(press(&mut help, KeyCode::PageDown), Outcome::Consumed);
        assert_eq!(help.scroll.offset, 10);
        assert_eq!(press(&mut help, KeyCode::PageUp), Outcome::Consumed);
        assert_eq!(press(&mut help, KeyCode::PageUp), Outcome::Consumed);
        assert_eq!(help.scroll.offset, 0);
    }

    #[test]
    fn a_taller_window_brings_the_offset_back_and_movement_keeps_it_open() {
        let mut help = Help::default();
        draw(&mut help, 60, 12);
        press(&mut help, KeyCode::End);
        assert!(help.scroll.offset > 0);

        let screen = draw(&mut help, 60, 80);
        assert_eq!(help.scroll.offset, 0);
        assert!(screen.contains("esc close"), "{screen}");
        assert!(!screen.contains("↑↓ scroll"), "{screen}");
        assert_eq!(press(&mut help, KeyCode::Down), Outcome::Consumed);
        assert_eq!(help.scroll.offset, 0);
        assert_eq!(press(&mut help, KeyCode::Char('x')), Outcome::Cancel);
    }

    #[test]
    fn scroll_to_goes_to_the_row_within_the_ends() {
        let mut help = Help::default();
        draw(&mut help, 60, 12);
        let last = help.scroll.last;
        help.scroll_to(3);
        assert_eq!(help.scroll.offset, 3);
        help.scroll_to(last + 50);
        assert_eq!(help.scroll.offset, last);
    }

    #[test]
    fn a_key_that_does_not_move_closes_it() {
        let mut help = Help::default();
        draw(&mut help, 60, 12);
        for code in [KeyCode::Char('x'), KeyCode::Esc, KeyCode::Enter] {
            assert_eq!(press(&mut help, code), Outcome::Cancel, "{code:?}");
        }
    }

    #[test]
    fn before_it_is_drawn_movement_keeps_it_open_and_other_keys_close_it() {
        let mut help = Help::default();
        assert_eq!(press(&mut help, KeyCode::Down), Outcome::Consumed);
        assert_eq!(help.scroll.offset, 0);
        assert_eq!(press(&mut help, KeyCode::Char('x')), Outcome::Cancel);
    }

    #[test]
    fn every_key_shows_when_it_fits() {
        let mut help = Help::default();
        let screen = draw(&mut help, 120, 60);
        for (keys, what) in keymap::help_rows() {
            assert!(
                (screen.lines())
                    .any(|l| l.contains(&format!("• {what} ")) && l.trim_end().ends_with(keys)),
                "{keys} {what} in:\n{screen}"
            );
        }
    }

    #[test]
    fn it_has_no_border_and_is_eighty_columns_wide() {
        let mut help = Help::default();
        let screen = draw(&mut help, 100, 60);
        assert!(!screen.contains(['│', '┌', '└', '─']), "{screen}");
        let area = Rect::new(0, 0, 100, 60);
        let mut buf = Buffer::empty(area);
        let drawn = help.render(area, &mut buf, Theme::default());
        assert_eq!(drawn.popup.width, 80);
        let drawn = help.render(Rect::new(0, 0, 40, 60), &mut buf, Theme::default());
        assert_eq!(drawn.popup.width, 40);
    }

    #[test]
    fn the_heading_has_esc_and_the_hint_is_on_the_bottom_row() {
        let mut help = Help::default();
        let screen = draw(&mut help, 100, 60);
        let rows: Vec<&str> = screen.lines().collect();
        let heading = rows.iter().find(|r| r.contains("Keys")).unwrap();
        assert!(heading.trim_end().ends_with("esc"), "{screen}");
        let hint = rows.iter().rposition(|r| r.contains("esc close")).unwrap();
        let last = rows.iter().rposition(|r| !r.trim().is_empty()).unwrap();
        assert_eq!(hint, last, "{screen}");
    }
}
