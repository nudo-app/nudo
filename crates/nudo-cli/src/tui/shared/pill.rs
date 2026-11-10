//! Pills: a short label in a colored box, such as a task's due date.
//!
//! [`pill`] builds the spans and [`width`] says how many columns they take, which is the
//! same in both styles, so a layout never depends on the icons setting.

use ratatui::style::{Color, Style};
use ratatui::text::Span;
use unicode_width::UnicodeWidthStr;

/// Powerline caps that round the ends of a pill; they need a Nerd Font.
const LEFT_CAP: &str = "\u{e0b6}";
const RIGHT_CAP: &str = "\u{e0b4}";

/// `text` on a `bg` box, written in `fg`. With `rounded` (a Nerd Font) the box has round
/// caps, drawn in `bg` on no background of their own, so they take the row's (plain,
/// highlighted or selected); otherwise it is a plain box padded by a space on each side.
pub(in crate::tui) fn pill(text: &str, bg: Color, fg: Color, rounded: bool) -> Vec<Span<'static>> {
    let body = Style::new().bg(bg).fg(fg);
    if rounded {
        let cap = Style::new().fg(bg);
        vec![
            Span::styled(LEFT_CAP, cap),
            Span::styled(text.to_string(), body),
            Span::styled(RIGHT_CAP, cap),
        ]
    } else {
        vec![Span::styled(format!(" {text} "), body)]
    }
}

/// Columns a pill of `text` takes: the label and one on each side, in either style.
pub(in crate::tui) fn width(text: &str) -> usize {
    text.width() + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_pill_is_one_padded_box() {
        assert_eq!(
            pill("14 Oct", Color::Red, Color::Black, false),
            [Span::styled(
                " 14 Oct ",
                Style::new().bg(Color::Red).fg(Color::Black)
            )]
        );
    }

    #[test]
    fn a_rounded_pill_has_caps_in_its_color_and_no_background() {
        let spans = pill("today", Color::Yellow, Color::Black, true);
        assert_eq!(
            spans,
            [
                Span::styled(LEFT_CAP, Style::new().fg(Color::Yellow)),
                Span::styled("today", Style::new().bg(Color::Yellow).fg(Color::Black)),
                Span::styled(RIGHT_CAP, Style::new().fg(Color::Yellow)),
            ]
        );
        assert_eq!(spans[0].style.bg, None);
    }

    #[test]
    fn both_styles_take_the_same_width() {
        for text in ["14 Oct", "today", "月曜日", ""] {
            for rounded in [false, true] {
                let spans = pill(text, Color::Gray, Color::Black, rounded);
                let columns: usize = spans.iter().map(Span::width).sum();
                assert_eq!(columns, width(text), "{text:?} rounded={rounded}");
            }
        }
    }
}
