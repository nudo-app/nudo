//! The fields of the open task in the detail: each one's label in a column, and its value
//! beside it, wrapped under itself when it does not fit.

use chrono::{NaiveDate, NaiveTime};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::detail::LABEL_WIDTH;
use crate::tui::shared::dates;
use crate::tui::shared::text::{Join, wrap_spaced, wrap_spans_spaced_hanging};
use crate::tui::shared::theme::Theme;
use crate::width::pad_to_width;

/// A line of the detail, with how it follows the one above, for copying a selection.
type DetailLine = (Line<'static>, Join);

/// The columns a value needs beside its label to wrap there; with less room it goes below.
pub(super) const MIN_VALUE: usize = 12;

/// A field of the task detail: its label, then the value beside it. A value too long for
/// the line wraps under itself, keeping its parts (a date, how far it is) whole where it
/// can; when even that leaves too little room, the value goes below the label.
/// Each line comes with how it follows the one above.
pub(super) fn field_lines(
    label: &Span<'static>,
    value: Vec<Span<'static>>,
    width: usize,
) -> Vec<DetailLine> {
    let label = Span::styled(pad_to_width(&label.content, LABEL_WIDTH), label.style);
    let value_width: usize = value.iter().map(|s| s.content.width()).sum();
    if LABEL_WIDTH + value_width <= width {
        let mut spans = vec![label];
        spans.extend(value);
        return vec![(Line::from(spans), Join::Break)];
    }
    let beside = width >= LABEL_WIDTH + MIN_VALUE;
    let indent = if beside { LABEL_WIDTH } else { 2 };
    let mut lines = Vec::new();
    if !beside {
        lines.push((Line::from(label.clone()), Join::Break));
    }
    for (row, space) in wrap_value(value, width.saturating_sub(indent)) {
        let (lead, join) = if lines.is_empty() {
            (label.clone(), Join::Break)
        } else {
            (Span::raw(" ".repeat(indent)), Join::Wrap { space, indent })
        };
        let mut spans = vec![lead];
        spans.extend(row);
        lines.push((Line::from(spans), join));
    }
    lines
}

/// `value` wrapped into rows of `room` columns, each with whether it follows the one above
/// with a space. A value's parts (its spans) are apart, and so are the words of one, unless a
/// word too long for a row was cut; a span that touches the one before it keeps to it, with
/// no space between them, and the row it starts follows the one above without one.
pub(super) fn wrap_value(
    value: Vec<Span<'static>>,
    room: usize,
) -> Vec<(Vec<Span<'static>>, bool)> {
    let mut wrap = ValueRows {
        rows: Vec::new(),
        row: Vec::new(),
        used: 0,
        space: true,
        room: room.max(1),
    };
    let mut touching = false;
    for span in value {
        let glued = touching && !span.content.starts_with(char::is_whitespace);
        for (i, (piece, spaced)) in wrap_spaced(&span.content, wrap.room)
            .into_iter()
            .enumerate()
        {
            let glue = glued && i == 0;
            let space = if i == 0 { !glue } else { spaced };
            wrap.push(piece, space, glue, span.style);
        }
        touching = !span.content.ends_with(char::is_whitespace);
    }
    wrap.finish()
}

/// The rows of [`wrap_value`] as they are laid out.
struct ValueRows {
    rows: Vec<(Vec<Span<'static>>, bool)>,
    row: Vec<Span<'static>>,
    /// The columns of `row` taken by the value.
    used: usize,
    /// Whether `row` follows the one above with a space.
    space: bool,
    room: usize,
}

impl ValueRows {
    /// Adds `piece` to the row, or to a new one if it does not fit, after a space if the row
    /// has some value already. `space` says whether a row it starts follows the one above
    /// with a space. `glue` says the piece touches the one before it: it goes without a
    /// space, and fits where a space would not.
    fn push(&mut self, piece: String, space: bool, glue: bool, style: Style) {
        let fits = self.used + piece.width() + usize::from(!glue) <= self.room;
        if self.used > 0 && !fits {
            self.rows.push((std::mem::take(&mut self.row), self.space));
            self.used = 0;
        }
        if self.row.is_empty() {
            self.space = space;
        }
        let text = if self.used > 0 && !glue {
            format!(" {piece}")
        } else {
            piece
        };
        self.used += text.width();
        self.row.push(Span::styled(text, style));
    }

    fn finish(mut self) -> Vec<(Vec<Span<'static>>, bool)> {
        if !self.row.is_empty() {
            self.rows.push((self.row, self.space));
        }
        self.rows
    }
}

/// A row of a value in a table's cell, and how it follows the row above (`None` for the first of an entry).
pub(super) struct CellRow {
    pub spans: Vec<Span<'static>>,
    pub wrap: Option<bool>,
}

/// `rows`, as [`wrap_value`] gives them, as the rows of a cell: never none.
pub(super) fn cell_rows(rows: Vec<(Vec<Span<'static>>, bool)>) -> Vec<CellRow> {
    let mut cell: Vec<CellRow> = (rows.into_iter().enumerate())
        .map(|(i, (spans, space))| CellRow {
            spans,
            wrap: (i > 0).then_some(space),
        })
        .collect();
    if cell.is_empty() {
        cell.push(CellRow {
            spans: Vec::new(),
            wrap: None,
        });
    }
    cell
}

/// The rows of `[id] title` in `room` columns: the title goes beside the id, and wraps
/// under the id, aligned with it. The first row leaves `reserve` columns free at its end,
/// for a button. Where the title would have fewer than [`MIN_VALUE`] columns, the whole
/// value wraps as [`wrap_value`] does, with no room kept.
pub(super) fn link_rows(
    lead: &[Span<'static>],
    title: &[Span<'static>],
    room: usize,
    reserve: usize,
) -> Vec<CellRow> {
    let hang: usize = lead.iter().map(|s| s.content.width()).sum();
    if room < hang + reserve + MIN_VALUE {
        let value = lead.iter().chain(title).cloned().collect();
        return cell_rows(wrap_value(value, room));
    }
    let mut rows = cell_rows(wrap_spans_spaced_hanging(
        title.to_vec(),
        room - hang - reserve,
        room,
    ));
    rows[0].spans.splice(0..0, lead.iter().cloned());
    rows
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

    /// The lines of a field, as text.
    fn lines_of(label: &str, value: Vec<Span<'static>>, width: usize) -> Vec<String> {
        field_lines(
            &Span::styled(label.to_string(), Theme::default().dim()),
            value,
            width,
        )
        .into_iter()
        .map(|(line, _)| {
            line.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
    }

    #[test]
    fn a_value_that_touches_its_parts_keeps_them_together() {
        let value = vec![
            Span::raw("["),
            Span::raw("abc123"),
            Span::raw("] "),
            Span::raw("long title words"),
        ];
        assert_eq!(
            lines_of("parent", value, 28),
            ["parent   [abc123]", "         long title words"]
        );
    }

    fn lead() -> Vec<Span<'static>> {
        vec![Span::raw("["), Span::raw("abc123"), Span::raw("] ")]
    }

    fn text_of(rows: &[CellRow]) -> Vec<String> {
        rows.iter()
            .map(|r| r.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect()
    }

    #[test]
    fn a_title_starts_beside_its_id_and_wraps_under_it() {
        let title = vec![Span::raw("long title words that wrap")];
        let rows = link_rows(&lead(), &title, 30, 0);
        assert_eq!(text_of(&rows), ["[abc123] long title words that", "wrap"]);
        assert_eq!(rows[1].wrap, Some(true));
    }

    #[test]
    fn a_title_with_no_room_beside_its_id_wraps_with_the_whole_value() {
        let title = vec![Span::raw("long title words")];
        let rows = link_rows(&lead(), &title, 20, 0);
        assert_eq!(text_of(&rows), ["[abc123]", "long title words"]);
    }

    #[test]
    fn two_spans_that_touch_keep_no_space_between_them() {
        let value = vec![Span::raw("foo"), Span::raw("bar")];
        assert_eq!(lines_of("x", value, 12), ["x", "  foobar"]);
    }

    #[test]
    fn a_date_field_wraps_as_it_did() {
        let value = date_value(
            day("2026-10-19"),
            None,
            day("2026-10-19"),
            Style::new(),
            Theme::default(),
        );
        assert_eq!(
            lines_of("due", value, 24),
            ["due      Mon 19 Oct 2026", "         · today"]
        );
    }

    #[test]
    fn a_reserve_shortens_the_first_row_only() {
        let title = vec![Span::raw("long title words that wrap around")];
        let rows = link_rows(&lead(), &title, 30, 3);
        assert_eq!(
            text_of(&rows),
            ["[abc123] long title words", "that wrap around"]
        );
    }
}
