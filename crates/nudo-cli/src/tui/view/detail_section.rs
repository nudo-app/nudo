//! The title of a section of the detail (subtasks, notes, comments) in a rounded box: the
//! title in capitals, a dim counter after it, and a button at the right end if there is
//! one and it fits.
//!
//! ```text
//! ╭────────────────────────────────────────────╮
//! │ COMMENTS  3                      + comment │
//! ╰────────────────────────────────────────────╯
//! ```
//!
//! The rows of the box are layout: they are drawn but not copied (ADR 0070).

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::tui::shared::text::{Join, truncate};
use crate::tui::shared::theme::Theme;

/// Columns the box takes on each side of what it holds: the border and a space.
const SIDE: usize = 2;

/// The narrowest a box can be: both sides and a column to hold.
const MIN_WIDTH: usize = 2 * SIDE + 1;

/// Columns between the end of the button and the right edge of its line.
pub(super) const BUTTON_RIGHT: usize = SIDE;

/// Blank lines above a section's box, to set it apart from what comes before.
pub(super) const SECTION_LEAD: usize = 2;

/// What a section's title is drawn as.
pub(super) struct SectionHeader {
    /// Its lines, each with the join that leaves it out of the copy.
    pub lines: Vec<(Line<'static>, Join)>,
    /// The line (among `lines`) and the columns of the button, when it fits.
    pub button: Option<(usize, usize)>,
}

/// The box of a section called `title`, `width` columns wide, with `extra` (a count) dim
/// after the title and `button` (its text and style) at the right end. The counter is left
/// out when it does not fit whole, the button when it does not fit with a column between
/// it and what comes before; the title is cut to fit. Below [`MIN_WIDTH`] columns there is
/// no box, only the title cut to the width.
pub(super) fn section_header(
    title: &str,
    extra: &str,
    button: Option<(String, Style)>,
    width: usize,
    theme: Theme,
) -> SectionHeader {
    let title = title.to_uppercase();
    if width < MIN_WIDTH {
        return SectionHeader {
            lines: vec![(
                Line::styled(truncate(&title, width), Style::new().bold()),
                Join::Layout,
            )],
            button: None,
        };
    }
    let border = theme.dim();
    let room = width - 2 * SIDE;
    let title = truncate(&title, room);
    let extra = if extra.is_empty() {
        String::new()
    } else {
        format!("  {extra}")
    };
    let extra = if title.width() + extra.width() <= room {
        extra
    } else {
        String::new()
    };
    let used = title.width() + extra.width();
    let shown = button.filter(|(text, _)| text.width() < room - used);
    let button_width = shown.as_ref().map(|(text, _)| text.width());
    let mut spans = vec![
        Span::styled("│", border),
        Span::raw(" "),
        Span::styled(title, Style::new().bold()),
        Span::styled(extra, theme.dim()),
        Span::raw(" ".repeat(room - used - button_width.unwrap_or(0))),
    ];
    if let Some((text, style)) = shown {
        spans.push(Span::styled(text, style));
    }
    spans.push(Span::raw(" "));
    spans.push(Span::styled("│", border));
    let dashes = "─".repeat(width - 2);
    let lines = vec![
        (Line::styled(format!("╭{dashes}╮"), border), Join::Layout),
        (Line::from(spans), Join::Layout),
        (Line::styled(format!("╰{dashes}╯"), border), Join::Layout),
    ];
    SectionHeader {
        lines,
        button: button_width.map(|w| (1, w)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    fn header(width: usize, button: bool) -> SectionHeader {
        let button = button.then(|| ("+ comment".to_string(), Style::new()));
        section_header("Comments", "3", button, width, Theme::default())
    }

    #[test]
    fn the_box_is_as_wide_as_asked_with_the_button_at_the_right_end() {
        let h = header(30, true);
        let rows: Vec<String> = h.lines.iter().map(|(l, _)| text(l)).collect();
        assert_eq!(
            rows,
            [
                "╭────────────────────────────╮",
                "│ COMMENTS  3      + comment │",
                "╰────────────────────────────╯",
            ]
        );
        assert!(rows.iter().all(|r| r.width() == 30));
        assert_eq!(h.button, Some((1, 9)));
        assert!(h.lines.iter().all(|(_, join)| *join == Join::Layout));
    }

    #[test]
    fn without_a_button_the_box_holds_the_title_and_the_counter() {
        let h = header(20, false);
        assert_eq!(text(&h.lines[1].0), "│ COMMENTS  3      │");
        assert_eq!(h.button, None);
    }

    #[test]
    fn the_button_is_left_out_when_it_does_not_fit_with_a_gap() {
        // The room is 16 columns: the title and counter take 11, the button 9.
        let h = header(20, true);
        assert_eq!(h.button, None);
        assert_eq!(text(&h.lines[1].0).width(), 20);
    }

    #[test]
    fn the_counter_goes_before_the_title_is_cut() {
        let h = header(13, false);
        assert_eq!(text(&h.lines[1].0), "│ COMMENTS  │");
        let h = header(10, false);
        assert_eq!(text(&h.lines[1].0), "│ COMME… │");
    }

    #[test]
    fn below_five_columns_there_is_no_box() {
        let h = header(4, true);
        assert_eq!(h.lines.len(), 1);
        assert_eq!(text(&h.lines[0].0), "COM…");
        assert_eq!(h.button, None);
        let h = header(5, false);
        assert_eq!(h.lines.len(), 3);
        assert_eq!(text(&h.lines[1].0), "│ … │");
    }

    #[test]
    fn the_title_is_bold_the_counter_and_the_borders_dim() {
        let theme = Theme::default();
        let h = section_header("Notes", "2/5", None, 30, theme);
        let spans = &h.lines[1].0.spans;
        assert_eq!(spans[0].style, theme.dim());
        assert_eq!(spans[2].content, "NOTES");
        assert_eq!(spans[2].style, Style::new().bold());
        assert_eq!(spans[3].content, "  2/5");
        assert_eq!(spans[3].style, theme.dim());
        assert_eq!(h.lines[0].0.style, theme.dim());
    }
}
