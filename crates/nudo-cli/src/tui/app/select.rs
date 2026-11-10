//! Selecting text in the task detail with the mouse: the rows the detail laid out, which
//! of their cells a drag covers, and the text that copies.

use nudo_core::model::TaskId;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use unicode_width::UnicodeWidthStr;

use crate::tui::shared::text::Join;

/// A cell of the detail's text: its row from the top of the text, not of the screen,
/// so that it stays put while the detail scrolls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Point {
    pub row: usize,
    pub col: usize,
}

/// Text selected with the mouse in the detail, from where the button went down
/// (`anchor`) to where the pointer is (`head`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    /// The open task and the detail's width when it started: it means nothing for
    /// another task or once the text is laid out again.
    pub task: TaskId,
    pub width: u16,
    pub anchor: Point,
    pub head: Point,
    /// The pointer has moved with the button down; a click alone selects nothing.
    pub dragged: bool,
    /// The button is still down.
    pub held: bool,
}

impl Selection {
    /// Its ends in reading order.
    pub fn range(&self) -> (Point, Point) {
        (self.anchor.min(self.head), self.anchor.max(self.head))
    }

    /// The columns it covers on `row`, both included; `usize::MAX` for to the end.
    pub fn columns(&self, row: usize) -> Option<(usize, usize)> {
        let (start, end) = self.range();
        if row < start.row || row > end.row {
            return None;
        }
        let from = if row == start.row { start.col } else { 0 };
        let to = if row == end.row { end.col } else { usize::MAX };
        Some((from, to))
    }
}

/// A row of the detail as plain text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextRow {
    /// Each grapheme with the column it starts at.
    pub cells: Vec<(usize, String)>,
    pub join: Join,
}

impl TextRow {
    pub fn new(line: &Line, join: Join) -> Self {
        let mut col = 0;
        let mut cells = Vec::new();
        for span in &line.spans {
            for grapheme in span.styled_graphemes(Style::new()) {
                cells.push((col, grapheme.symbol.to_string()));
                col += grapheme.symbol.width();
            }
        }
        Self { cells, join }
    }

    /// Columns up to the end of its text, without the spaces that pad it.
    pub fn width(&self) -> usize {
        self.cells
            .iter()
            .rev()
            .find(|(_, s)| !s.trim().is_empty())
            .map_or(0, |(col, s)| col + s.width())
    }

    /// The graphemes from column `from` to `to`, both included; a wide one counts if
    /// any of its columns is in. Without the spaces that pad it at the end.
    fn slice(&self, from: usize, to: usize) -> String {
        let text: String = self
            .cells
            .iter()
            .filter(|(col, s)| *col <= to && col + s.width().max(1) > from)
            .map(|(_, s)| s.as_str())
            .collect();
        text.trim_end().to_string()
    }
}

/// The detail as the last frame laid it out, for the mouse.
#[derive(Debug, Clone, Default)]
pub struct DetailText {
    pub task: TaskId,
    /// Where its rows are drawn.
    pub inner: Rect,
    /// The largest scroll it can take.
    pub last: usize,
    pub rows: Vec<TextRow>,
}

impl DetailText {
    /// The text from `start` to `end`, both included. A row that only wraps the one
    /// above it is joined to it, without its indent, as the text it was laid out from.
    pub fn copy(&self, start: Point, end: Point) -> String {
        let mut out = String::new();
        for (row, text) in self
            .rows
            .iter()
            .enumerate()
            .take(end.row + 1)
            .skip(start.row)
        {
            let from = if row == start.row { start.col } else { 0 };
            let to = if row == end.row { end.col } else { usize::MAX };
            if row > start.row {
                join_to(&mut out, text.join);
            }
            out.push_str(&text.slice(start_of(text.join, from), to));
        }
        out
    }
}

/// The first column of a row to copy from `col` on: a row that wraps the one above starts
/// past its indent.
fn start_of(join: Join, col: usize) -> usize {
    match join {
        Join::Break => col,
        Join::Wrap { indent, .. } => col.max(indent),
    }
}

/// Writes what goes between the text copied so far and a row that follows it with `join`:
/// a line break, or for a wrapped row the space it was cut at, if any.
fn join_to(out: &mut String, join: Join) {
    match join {
        Join::Break => out.push('\n'),
        Join::Wrap { space, .. } => {
            if space && !out.is_empty() && !out.ends_with('\n') {
                out.push(' ');
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::text::Line;

    use super::*;

    fn rows(rows: &[(&str, Join)]) -> DetailText {
        DetailText {
            rows: rows
                .iter()
                .map(|(text, join)| TextRow::new(&Line::raw(*text), *join))
                .collect(),
            ..DetailText::default()
        }
    }

    fn at(row: usize, col: usize) -> Point {
        Point { row, col }
    }

    const WRAP: Join = Join::Wrap {
        space: true,
        indent: 2,
    };

    #[test]
    fn wrapped_rows_join_into_their_line() {
        let text = rows(&[
            ("○ a title that", Join::Break),
            ("  wraps twice", WRAP),
            ("────", Join::Break),
            ("next line   ", Join::Break),
        ]);
        assert_eq!(
            text.copy(at(0, 0), at(3, usize::MAX)),
            "○ a title that wraps twice\n────\nnext line"
        );
        // From the middle of one row to the middle of the next.
        assert_eq!(text.copy(at(0, 4), at(1, 6)), "title that wraps");
        // Starting on a wrapped row leaves its indent out.
        assert_eq!(text.copy(at(1, 0), at(1, usize::MAX)), "wraps twice");
    }

    #[test]
    fn a_word_cut_in_two_joins_without_a_space() {
        let cut = Join::Wrap {
            space: false,
            indent: 0,
        };
        let text = rows(&[("abcdef", Join::Break), ("ghi", cut)]);
        assert_eq!(text.copy(at(0, 2), at(1, 1)), "cdefgh");
    }

    #[test]
    fn a_wide_character_counts_when_any_of_its_columns_is_in() {
        let text = rows(&[("日本語", Join::Break)]);
        assert_eq!(text.copy(at(0, 1), at(0, 2)), "日本");
        assert_eq!(text.row_width(0), 6);
    }

    #[test]
    fn the_range_reads_forwards_whichever_way_it_was_dragged() {
        let selection = Selection {
            task: TaskId::from_uuid(uuid::Uuid::nil()),
            width: 10,
            anchor: at(3, 2),
            head: at(1, 5),
            dragged: true,
            held: false,
        };
        assert_eq!(selection.range(), (at(1, 5), at(3, 2)));
        assert_eq!(selection.columns(1), Some((5, usize::MAX)));
        assert_eq!(selection.columns(2), Some((0, usize::MAX)));
        assert_eq!(selection.columns(3), Some((0, 2)));
        assert_eq!(selection.columns(4), None);
    }

    impl DetailText {
        fn row_width(&self, row: usize) -> usize {
            self.rows[row].width()
        }
    }
}
