//! The title of a section of the detail (subtasks, notes, comments) in a tab on a rule
//! across it, like a folder's: the title in capitals, a dim counter after it, a button near
//! the right end if there is one and it fits, and a blank line under it.
//!
//! ```text
//! ╭─────────────╮
//! │ COMMENTS  3 ╰───────────────────── + comment ─
//! ```
//!
//! Its lines are layout: they are drawn but not copied (ADR 0070).

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::tui::shared::text::{Join, truncate};
use crate::tui::shared::theme::Theme;

/// Columns the tab and its rule take around the title at the least: the tab's side, a space
/// and the corner `╰` after the title, and three dashes of the rule. (The side is moved a
/// column out into the margin, which leaves a space before the title.)
const RULE: usize = 6;

/// The narrowest a tab can be: its sides, its dashes and a column of title.
const MIN_WIDTH: usize = RULE + 1;

/// Columns between the end of the button and the right edge of its line: a space and a
/// dash.
pub(super) const BUTTON_RIGHT: usize = 2;

/// Blank lines above a section's title, to set it apart from what comes before.
pub(super) const SECTION_LEAD: usize = 1;

/// Whether a section's title at `width` columns is drawn as a tab, two lines, and not as a
/// title alone.
pub(super) fn has_tab(width: usize) -> bool {
    width >= MIN_WIDTH
}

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
    if !has_tab(width) {
        return SectionHeader {
            lines: vec![(
                Line::styled(truncate(&title, width), Style::new().bold()),
                Join::Layout,
            )],
            button: None,
        };
    }
    let rule = theme.dim();
    // The tab's sides and the spaces in it, and at least three dashes after it.
    let room = width - RULE;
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
    let shown = button.filter(|(text, _)| text.width() + 3 <= room - used);
    let button_width = shown.as_ref().map(|(text, _)| text.width());
    // `│ TITLE  3 ╰──── + comment ─`: the button keeps a space on each side and a dash
    // after it.
    let dashes = room - used - button_width.map_or(0, |w| w + 3) + 3;
    let mut spans = vec![
        // The detail moves the tab's left side a column out, into its margin, which
        // leaves the space before the title (`detail_margin::reach_the_margin`).
        Span::styled("│", rule),
        Span::styled(title, Style::new().bold()),
        Span::styled(extra, theme.dim()),
        Span::styled(format!(" ╰{}", "─".repeat(dashes)), rule),
    ];
    if let Some((text, style)) = shown {
        spans.push(Span::raw(" "));
        spans.push(Span::styled(text, style));
        spans.push(Span::styled(" ─", rule));
    }
    let top = format!("╭{}╮", "─".repeat(used + 1));
    SectionHeader {
        lines: vec![
            (Line::styled(top, rule), Join::Layout),
            (Line::from(spans), Join::Layout),
            // A blank line between the tab and what the section holds.
            (Line::default(), Join::Layout),
        ],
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

    fn rows(h: &SectionHeader) -> Vec<String> {
        h.lines.iter().map(|(l, _)| text(l)).collect()
    }

    #[test]
    fn the_tab_sits_on_a_rule_as_wide_as_asked_with_the_button_near_its_right_end() {
        let h = header(30, true);
        assert_eq!(
            rows(&h),
            ["╭────────────╮", "│COMMENTS  3 ╰──── + comment ─", "",]
        );
        // The detail moves the tab's side out into its margin, one column left.
        assert_eq!(h.lines[1].0.width(), 30);
        assert_eq!(h.button, Some((1, 9)));
        assert!(h.lines.iter().all(|(_, join)| *join == Join::Layout));
    }

    #[test]
    fn without_a_button_the_rule_runs_to_the_right_edge() {
        let h = header(20, false);
        assert_eq!(rows(&h), ["╭────────────╮", "│COMMENTS  3 ╰──────", ""]);
        assert_eq!(h.button, None);
    }

    #[test]
    fn the_button_is_left_out_when_it_does_not_fit_with_a_space_and_a_dash_around_it() {
        // The room is 14 columns: the title and counter take 11, the button needs 12.
        let h = header(20, true);
        assert_eq!(h.button, None);
        assert_eq!(text(&h.lines[1].0), "│COMMENTS  3 ╰──────");
        // At 29 columns it just fits, and at 28 it does not.
        assert_eq!(header(29, true).button, Some((1, 9)));
        assert_eq!(header(28, true).button, None);
        assert_eq!(header(29, true).lines[1].0.width(), 29);
    }

    #[test]
    fn the_counter_goes_before_the_title_is_cut() {
        let h = header(15, false);
        assert_eq!(rows(&h)[..2], ["╭─────────╮", "│COMMENTS ╰────"]);
        let h = header(13, false);
        assert_eq!(rows(&h)[..2], ["╭────────╮", "│COMMEN… ╰───"]);
    }

    #[test]
    fn below_seven_columns_there_is_only_the_title_cut() {
        let h = header(6, true);
        assert_eq!(rows(&h), ["COMME…"]);
        assert_eq!(h.button, None);
        let h = header(4, true);
        assert_eq!(rows(&h), ["COM…"]);
        assert_eq!(h.button, None);
        let h = header(7, false);
        assert_eq!(h.lines.len(), 3);
        assert_eq!(text(&h.lines[1].0), "│… ╰───");
    }

    #[test]
    fn the_title_is_bold_the_counter_and_the_rule_dim_and_the_button_its_own() {
        let theme = Theme::default();
        let button = Style::new().italic();
        let h = section_header(
            "Notes",
            "2/5",
            Some(("+ note".to_string(), button)),
            40,
            theme,
        );
        let spans = &h.lines[1].0.spans;
        assert_eq!(spans[0].content, "│");
        assert_eq!(spans[0].style, theme.dim());
        assert_eq!(spans[1].content, "NOTES");
        assert_eq!(spans[1].style, Style::new().bold());
        assert_eq!(spans[2].content, "  2/5");
        assert_eq!(spans[2].style, theme.dim());
        assert!(spans[3].content.starts_with(" ╰─"));
        assert_eq!(spans[3].style, theme.dim());
        assert_eq!(spans[5].content, "+ note");
        assert_eq!(spans[5].style, button);
        assert_eq!(spans[6].content, " ─");
        assert_eq!(spans[6].style, theme.dim());
        assert_eq!(h.lines[0].0.style, theme.dim());
    }
}
