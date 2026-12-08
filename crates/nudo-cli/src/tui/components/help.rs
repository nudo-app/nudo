//! The popup that lists the keys, read from the `keymap` table, and scrolls while it does
//! not fit. It knows nothing of `App`: the keys that scroll it are its own, and any other
//! key closes it, which the caller does.

use std::convert::Infallible;

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Widget};

use super::{Outcome, POPUP_WIDTH, popup_area};
use crate::tui::shared::keymap::{self, Action, PAGE_LINES};
use crate::tui::shared::text::{to_u16, wrap};
use crate::tui::shared::theme::Theme;

/// The help popup and how far it is scrolled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Help {
    scroll: HelpScroll,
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
    /// While the help does not fit, the keys that move scroll it and are consumed. Any
    /// other key, and every key while it fits, cancels it.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<Infallible> {
        let HelpScroll { offset: line, last } = self.scroll;
        if last == 0 {
            return Outcome::Cancel;
        }
        let line = match keymap::action(key) {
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

    /// Takes in how far the frame that drew it scrolled it (see [`Help::render`]).
    pub fn drawn(&mut self, scroll: HelpScroll) {
        self.scroll = scroll;
    }

    /// Draws the popup in the middle of `area`, scrolled as far as the keys took it and
    /// the window allows, and returns how far that is.
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: Theme) -> (HelpScroll, Rect) {
        // A leading space and the key padded to `KEY_COLUMN` come before each description.
        const KEY_COLUMN: usize = 10;
        let indent = 1 + KEY_COLUMN;
        let width = POPUP_WIDTH.min(area.width) as usize;
        // Two columns for the borders.
        let room = width.saturating_sub(2 + indent).max(1);
        let mut lines: Vec<Line> = Vec::new();
        for (k, what) in keymap::help_rows() {
            let mut rows = wrap(&what, room).into_iter();
            let key = Span::styled(
                format!(" {k:<KEY_COLUMN$}"),
                Style::new().fg(theme.accent()),
            );
            lines.push(Line::from(vec![
                key,
                Span::raw(rows.next().unwrap_or_default()),
            ]));
            for row in rows {
                lines.push(Line::from(vec![
                    Span::raw(" ".repeat(indent)),
                    Span::raw(row),
                ]));
            }
        }
        let popup = popup_area(area, lines.len());
        let height = popup.height;
        // The borders take two rows. A window resized while the help is open may leave the
        // offset past the end.
        let last = lines
            .len()
            .saturating_sub(height.saturating_sub(2) as usize);
        let offset = self.scroll.offset.min(last);
        let title = if last == 0 {
            format!(" {} ", fl!("tui-help-title"))
        } else {
            format!(" {} ", fl!("tui-help-title-scroll"))
        };
        Clear.render(popup, buf);
        Paragraph::new(lines)
            .scroll((to_u16(offset), 0))
            .block(
                Block::bordered()
                    .border_style(Style::new().fg(theme.accent()))
                    .title(title),
            )
            .render(popup, buf);
        (HelpScroll { offset, last }, popup)
    }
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
        let (scroll, _) = help.render(area, &mut buf, Theme::default());
        help.drawn(scroll);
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
        assert!(screen.contains(&fl!("tui-help-title-scroll")), "{screen}");
        let (first, _) = first_and_last();
        assert!(screen.contains(word(&first)), "{screen}");
    }

    #[test]
    fn the_arrows_and_j_k_scroll_and_come_back() {
        let mut help = Help::default();
        draw(&mut help, 60, 12);
        for code in [KeyCode::Down, KeyCode::Char('j')] {
            assert_eq!(press(&mut help, code), Outcome::Consumed, "{code:?}");
        }
        assert_eq!(help.scroll.offset, 2);
        for code in [KeyCode::Up, KeyCode::Char('k'), KeyCode::Up] {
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
    fn a_taller_window_brings_the_offset_back_and_then_any_key_closes_it() {
        let mut help = Help::default();
        draw(&mut help, 60, 12);
        press(&mut help, KeyCode::End);
        assert!(help.scroll.offset > 0);

        let screen = draw(&mut help, 60, 40);
        assert_eq!(help.scroll.offset, 0);
        assert!(screen.contains(&fl!("tui-help-title")), "{screen}");
        assert!(!screen.contains(&fl!("tui-help-title-scroll")), "{screen}");
        assert_eq!(press(&mut help, KeyCode::Down), Outcome::Cancel);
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
    fn before_it_is_drawn_any_key_closes_it() {
        let mut help = Help::default();
        assert_eq!(press(&mut help, KeyCode::Down), Outcome::Cancel);
    }

    #[test]
    fn every_key_shows_when_it_fits() {
        let mut help = Help::default();
        let screen = draw(&mut help, 120, 60);
        for (keys, what) in keymap::help_rows() {
            assert!(screen.contains(&format!(" {keys:<10}{what}")), "{screen}");
        }
    }
}
