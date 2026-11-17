//! The fields of the open task in the detail: each one's label in a column, and its value
//! beside it, wrapped under itself when it does not fit.

use chrono::{NaiveDate, NaiveTime};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::detail::LABEL_WIDTH;
use crate::tui::shared::dates;
use crate::tui::shared::text::{Join, wrap_spaced};
use crate::tui::shared::theme::Theme;
use crate::width::pad_to_width;

/// A line of the detail, with how it follows the one above, for copying a selection.
type DetailLine = (Line<'static>, Join);

/// A field of the task detail: its label, then the value beside it. A value too long for
/// the line wraps under itself, keeping its parts (a date, how far it is) whole where it
/// can; when even that leaves too little room, the value goes below the label.
/// Each line comes with how it follows the one above.
pub(super) fn field_lines(
    label: &str,
    value: Vec<Span<'static>>,
    width: usize,
    theme: Theme,
) -> Vec<DetailLine> {
    let label = Span::styled(pad_to_width(label, LABEL_WIDTH), theme.dim());
    let value_width: usize = value.iter().map(|s| s.content.width()).sum();
    if LABEL_WIDTH + value_width <= width {
        let mut spans = vec![label];
        spans.extend(value);
        return vec![(Line::from(spans), Join::Break)];
    }
    let mut wrap = FieldWrap::new(label, width);
    for span in value {
        let pieces = wrap_spaced(&span.content, wrap.room);
        for (i, (piece, spaced)) in pieces.into_iter().enumerate() {
            // Parts of a value are apart, and so are the words of one, unless a word too
            // long for a row was cut.
            wrap.push_piece(piece, i == 0 || spaced, span.style);
        }
    }
    wrap.finish()
}

/// The lines of a field whose value wraps, as [`field_lines`] lays them out.
struct FieldWrap {
    lines: Vec<DetailLine>,
    line: Vec<Span<'static>>,
    /// How `line` follows the one above.
    join: Join,
    /// The columns of `line` taken by the value.
    used: usize,
    /// The columns before the value on every line but the first.
    indent: usize,
    /// The columns the value has on a line.
    room: usize,
    label: Span<'static>,
}

impl FieldWrap {
    /// The value goes beside the label when it leaves it some room, or else below it.
    fn new(label: Span<'static>, width: usize) -> Self {
        let (lines, indent) = if width >= LABEL_WIDTH + 12 {
            (Vec::new(), LABEL_WIDTH)
        } else {
            (vec![(Line::from(label.clone()), Join::Break)], 2)
        };
        Self {
            lines,
            line: Vec::new(),
            join: Join::Break,
            used: 0,
            indent,
            room: width.saturating_sub(indent).max(1),
            label,
        }
    }

    /// Adds `piece` to the line, or to a new one if it does not fit, after a space if the
    /// line has some value already. `space` says whether a line it starts follows the one
    /// above with a space.
    fn push_piece(&mut self, piece: String, space: bool, style: Style) {
        if self.used > 0 && self.used + 1 + piece.width() > self.room {
            self.lines
                .push((Line::from(std::mem::take(&mut self.line)), self.join));
            self.used = 0;
        }
        if self.line.is_empty() {
            self.start_line(space);
        }
        let text = if self.used > 0 {
            format!(" {piece}")
        } else {
            piece
        };
        self.used += text.width();
        self.line.push(Span::styled(text, style));
    }

    /// Starts a line with the label, if it is the first one, or else with the indent.
    fn start_line(&mut self, space: bool) {
        if self.lines.is_empty() {
            self.join = Join::Break;
            self.line.push(self.label.clone());
        } else {
            self.join = Join::Wrap {
                space,
                indent: self.indent,
            };
            self.line.push(Span::raw(" ".repeat(self.indent)));
        }
    }

    fn finish(mut self) -> Vec<DetailLine> {
        if !self.line.is_empty() {
            self.lines.push((Line::from(self.line), self.join));
        }
        self.lines
    }
}

/// A date in full, followed by how far it is from today.
pub(super) fn date_value(
    date: NaiveDate,
    time: Option<NaiveTime>,
    today: NaiveDate,
    style: Style,
    theme: Theme,
) -> Vec<Span<'static>> {
    let days = (date - today).num_days();
    let relative = match days {
        0 => fl!("tui-today"),
        1 => fl!("tui-tomorrow"),
        -1 => fl!("tui-yesterday"),
        d if d > 0 => fl!("tui-in-days", count = d),
        d => {
            let ago = -d;
            fl!("tui-days-ago", count = ago)
        }
    };
    vec![
        Span::styled(
            time.map_or_else(
                || dates::full(date),
                |time| dates::with_time(&dates::full(date), time),
            ),
            style,
        ),
        Span::styled(format!(" · {relative}"), theme.dim()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn relative(date: &str) -> String {
        let spans = date_value(
            day(date),
            None,
            day("2026-10-19"),
            Style::new(),
            Theme::default(),
        );
        spans[1].content.to_string()
    }

    #[test]
    fn a_time_follows_the_date_in_full() {
        let at = |time| {
            date_value(
                day("2026-10-20"),
                time,
                day("2026-10-19"),
                Style::new(),
                Theme::default(),
            )[0]
            .content
            .to_string()
        };
        assert_eq!(at(None), "Tue 20 Oct 2026");
        assert_eq!(
            at(NaiveTime::from_hms_opt(18, 30, 0)),
            "Tue 20 Oct 2026 18:30"
        );
    }

    #[test]
    fn relative_dates_use_the_right_plural() {
        assert_eq!(relative("2026-10-19"), " · today");
        assert_eq!(relative("2026-10-20"), " · tomorrow");
        assert_eq!(relative("2026-10-18"), " · yesterday");
        assert_eq!(relative("2026-10-21"), " · in 2 days");
        assert_eq!(relative("2026-10-17"), " · 2 days ago");
        assert_eq!(relative("2029-07-16"), " · in 1001 days");
    }
}
