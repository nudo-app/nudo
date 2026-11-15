//! Markdown tables in notes and comments: the widths of their columns and the screen rows
//! of a grid, with no frame around it. A table that cannot fit its columns at
//! [`MIN_COL`] columns each is drawn stacked instead, a `Header: value` line per cell, by
//! the renderer ([`layout`] gives `None`).

use std::iter;

use pulldown_cmark::Alignment;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::hyperlink::{Marks, OpenLinks};
use crate::tui::shared::text::{self, Join};
use crate::tui::shared::theme::DIM;

/// The narrowest a column of a grid may get; under it the table is stacked.
pub(super) const MIN_COL: usize = 6;

/// What goes between two columns.
const SEPARATOR: &str = " │ ";

/// The columns [`SEPARATOR`] takes.
pub(super) const SEPARATOR_WIDTH: usize = 3;

/// A cell as read: its spans and the links in them, by the chars they cover.
#[derive(Debug, Default, Clone)]
pub(super) struct Cell {
    pub spans: Vec<Span<'static>>,
    pub open: OpenLinks,
}

impl Cell {
    /// The chars of its text.
    pub(super) fn chars(&self) -> usize {
        self.spans.iter().map(|s| s.content.chars().count()).sum()
    }
}

/// A table being read, with the cells of its open row.
#[derive(Debug)]
pub(super) struct Reading {
    table: Table,
    row: Vec<Cell>,
}

impl Reading {
    pub(super) fn new(aligns: Vec<Alignment>) -> Self {
        let (head, rows, row) = (Vec::new(), Vec::new(), Vec::new());
        Self {
            table: Table { aligns, head, rows },
            row,
        }
    }

    pub(super) fn cell(&mut self, cell: Cell) {
        self.row.push(cell);
    }

    /// The open row is the header, in bold.
    pub(super) fn end_head(&mut self) {
        self.table.head = std::mem::take(&mut self.row);
        let spans = self.table.head.iter_mut().flat_map(|c| &mut c.spans);
        spans.for_each(|span| span.style = span.style.bold());
    }

    /// The open row is a data row, padded with empty cells to the header's.
    pub(super) fn end_row(&mut self) {
        let mut row = std::mem::take(&mut self.row);
        row.resize_with(self.table.head.len(), Cell::default);
        self.table.rows.push(row);
    }

    pub(super) fn finish(self) -> Table {
        self.table
    }
}

/// A table as read: the alignment of each column, the header cells and the data rows,
/// each with as many cells as the header.
#[derive(Debug)]
pub(super) struct Table {
    pub aligns: Vec<Alignment>,
    pub head: Vec<Cell>,
    pub rows: Vec<Vec<Cell>>,
}

/// A cell wrapped at the width of its column: the text it was wrapped from and its rows,
/// as [`text::wrap_spans_spaced`] gives them.
#[derive(Debug)]
pub(super) struct Laid {
    pub source: String,
    pub rows: Vec<(Vec<Span<'static>>, bool)>,
}

/// A table laid out as a grid: the width of each column and the wrapped cells of each
/// row, the header first.
#[derive(Debug)]
pub(super) struct Grid {
    aligns: Vec<Alignment>,
    widths: Vec<usize>,
    pub rows: Vec<Vec<Laid>>,
}

/// The widths of columns as wide as `natural` in `avail` columns, the separators left
/// out: their natural widths if they all fit; otherwise the widest ones are cut down to
/// the same width, as wide as fits, and the columns left over go one each to the cut
/// ones, from the left. `None` if that width is under [`MIN_COL`]; a single column
/// never gives `None`.
pub(super) fn widths(natural: &[usize], avail: usize) -> Option<Vec<usize>> {
    if natural.iter().sum::<usize>() <= avail {
        return Some(natural.to_vec());
    }
    if let [only] = natural {
        return Some(vec![(*only).min(avail).max(1)]);
    }
    let fits = |cap: usize| natural.iter().map(|w| (*w).min(cap)).sum::<usize>() <= avail;
    let mut cap = 0;
    while fits(cap + 1) {
        cap += 1;
    }
    if cap < MIN_COL {
        return None;
    }
    let mut widths: Vec<usize> = natural.iter().map(|w| (*w).min(cap)).collect();
    let mut left = avail - widths.iter().sum::<usize>();
    for (width, natural) in widths.iter_mut().zip(natural) {
        if left > 0 && *natural > cap {
            *width += 1;
            left -= 1;
        }
    }
    Some(widths)
}

/// Lays `table` out as a grid in `avail` columns, the separators left out; `None` if it
/// has to be stacked (see [`widths`]).
pub(super) fn layout(table: &Table, avail: usize) -> Option<Grid> {
    let rows: Vec<&Vec<Cell>> = iter::once(&table.head).chain(&table.rows).collect();
    let natural: Vec<usize> = (0..table.head.len())
        .map(|col| {
            let width = |row: &&Vec<Cell>| row.get(col).map_or(0, |c| spans_width(&c.spans));
            rows.iter().map(width).max().unwrap_or(0).max(1)
        })
        .collect();
    let widths = widths(&natural, avail)?;
    let rows = rows
        .into_iter()
        .map(|row| {
            (row.iter().zip(&widths))
                .map(|(cell, width)| Laid {
                    source: cell.spans.iter().map(|s| &*s.content).collect(),
                    rows: text::wrap_spans_spaced(cell.spans.clone(), *width),
                })
                .collect()
        })
        .collect();
    Some(Grid {
        aligns: table.aligns.clone(),
        widths,
        rows,
    })
}

/// The rows of `table` stacked: for each data row (or the header alone if there are
/// none), each header cell followed by `": "` if it is not empty, with the cell under it.
pub(super) fn stacked(table: Table) -> Vec<Vec<(Cell, Cell)>> {
    let labels: Vec<Cell> = (table.head.into_iter())
        .map(|mut label| {
            if !label.spans.is_empty() {
                label.spans.push(Span::styled(": ", Style::new()));
            }
            label
        })
        .collect();
    let rows = match table.rows {
        rows if rows.is_empty() => vec![Vec::new()],
        rows => rows,
    };
    (rows.into_iter())
        .map(|row| {
            let cells = row.into_iter().chain(iter::repeat_with(Cell::default));
            labels.iter().cloned().zip(cells).collect()
        })
        .collect()
}

fn spans_width(spans: &[Span]) -> usize {
    spans.iter().map(Span::width).sum()
}

impl Grid {
    /// The screen rows of row `row` (0 is the header), as many as its tallest cell has,
    /// and for each cell the column where each of its rows starts.
    pub(super) fn lines(&self, row: usize) -> (Vec<Vec<Span<'static>>>, Vec<Vec<usize>>) {
        let cells = &self.rows[row];
        let height = cells.iter().map(|c| c.rows.len()).max().unwrap_or(0).max(1);
        let mut starts = vec![Vec::new(); cells.len()];
        let lines = (0..height)
            .map(|k| {
                let mut line = Vec::new();
                let mut col = 0;
                for (j, cell) in cells.iter().enumerate() {
                    if j > 0 {
                        line.push(Span::styled(SEPARATOR, DIM));
                        col += SEPARATOR_WIDTH;
                    }
                    let content = cell.rows.get(k).map_or(&[][..], |(spans, _)| spans);
                    let pad = self.widths[j].saturating_sub(spans_width(content));
                    let (before, after) = match self.aligns.get(j) {
                        Some(Alignment::Right) => (pad, 0),
                        Some(Alignment::Center) => (pad / 2, pad - pad / 2),
                        _ => (0, pad),
                    };
                    if k < cell.rows.len() {
                        starts[j].push(col + before);
                    }
                    line.push(Span::raw(" ".repeat(before)));
                    line.extend(content.iter().cloned());
                    if j + 1 < cells.len() {
                        line.push(Span::raw(" ".repeat(after)));
                    }
                    col += self.widths[j];
                }
                trim_end(&mut line);
                line
            })
            .collect();
        (lines, starts)
    }

    /// Draws the rows of `table`, as laid out, into `lines`, with the container prefix
    /// (the first one for the first line, the second for the others) in front, and places
    /// the links of each cell with `marks`. Every line breaks from the one above: a cell's
    /// rows alternate with its neighbours', so they are copied as seen.
    pub(super) fn draw(
        &self,
        table: Table,
        prefixes: &(Vec<Span<'static>>, Vec<Span<'static>>),
        lines: &mut Vec<(Line<'static>, Join)>,
        marks: &mut Marks,
    ) {
        let indent: usize = prefixes.1.iter().map(Span::width).sum();
        let start = lines.len();
        let push = |lines: &mut Vec<_>, spans: Vec<Span<'static>>| {
            let prefix = if lines.len() == start {
                &prefixes.0
            } else {
                &prefixes.1
            };
            let mut line = prefix.clone();
            line.extend(spans);
            lines.push((Line::from(line), Join::Break));
        };
        let rows = iter::once(table.head).chain(table.rows);
        for (r, (cells, laid)) in rows.zip(&self.rows).enumerate() {
            let (screen, starts) = self.lines(r);
            let first = lines.len();
            for spans in screen {
                push(lines, spans);
            }
            for ((cell, laid), starts) in cells.into_iter().zip(laid).zip(starts) {
                let indents: Vec<usize> = starts.iter().map(|start| start + indent).collect();
                marks.restore_open(cell.open, 0);
                marks.place(&laid.source, &laid.rows, first, &indents);
            }
            if r == 0 {
                push(lines, vec![self.rule()]);
            }
        }
    }

    /// The rule under the header: a line under each column, crossed at the separators.
    pub(super) fn rule(&self) -> Span<'static> {
        let rules: Vec<String> = self.widths.iter().map(|w| "─".repeat(*w)).collect();
        Span::styled(rules.join("─┼─"), DIM)
    }
}

/// Drops the empty spans of `line` and the spaces at its end.
fn trim_end(line: &mut Vec<Span<'static>>) {
    line.retain(|span| !span.content.is_empty());
    while let Some(last) = line.last_mut() {
        let trimmed = last.content.trim_end_matches(' ');
        if !trimmed.is_empty() {
            last.content = trimmed.to_string().into();
            return;
        }
        line.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(text: &str) -> Cell {
        Cell {
            spans: vec![Span::raw(text.to_string())],
            open: Vec::new(),
        }
    }

    fn table(aligns: Vec<Alignment>, head: &[&str], rows: &[&[&str]]) -> Table {
        Table {
            aligns,
            head: head.iter().map(|t| cell(t)).collect(),
            rows: (rows.iter())
                .map(|row| row.iter().map(|t| cell(t)).collect())
                .collect(),
        }
    }

    fn text(lines: &[Vec<Span>]) -> Vec<String> {
        (lines.iter())
            .map(|l| l.iter().map(|s| &*s.content).collect())
            .collect()
    }

    #[test]
    fn natural_widths_when_they_fit() {
        assert_eq!(widths(&[3, 10, 4], 17), Some(vec![3, 10, 4]));
        assert_eq!(widths(&[3, 10, 4], 40), Some(vec![3, 10, 4]));
    }

    #[test]
    fn the_widest_columns_shrink_first() {
        // A cap of 8 takes 3 + 8 + 4 + 8 = 23; the 2 left over go to the cut columns.
        assert_eq!(widths(&[3, 20, 4, 30], 25), Some(vec![3, 9, 4, 9]));
        assert_eq!(widths(&[3, 20, 4, 30], 24), Some(vec![3, 9, 4, 8]));
        assert_eq!(widths(&[10, 10], 15), Some(vec![8, 7]));
    }

    #[test]
    fn columns_under_the_minimum_stack() {
        assert_eq!(widths(&[20, 20, 20], 17), None);
        assert_eq!(widths(&[20, 20, 20], 18), Some(vec![6, 6, 6]));
        assert_eq!(widths(&[50], 4), Some(vec![4]));
        assert_eq!(widths(&[50], 0), Some(vec![1]));
    }

    #[test]
    fn every_row_fits_the_width() {
        let wide = "a fairly long cell with words that will have to wrap";
        let three = table(
            vec![Alignment::None, Alignment::Center, Alignment::Right],
            &["one", "two", "three"],
            &[&["short", wide, "x"], &[wide, "mid sized", wide]],
        );
        let heads = ["a", "b", "c", "d", "e", "f"];
        let six = table(vec![Alignment::Left; 6], &heads, &[&[wide; 6], &["x"; 6]]);
        for table in [three, six] {
            let gaps = SEPARATOR_WIDTH * (table.head.len() - 1);
            for width in 20..=80 {
                let Some(grid) = layout(&table, width - gaps) else {
                    continue;
                };
                for row in 0..grid.rows.len() {
                    for line in grid.lines(row).0 {
                        assert!(spans_width(&line) <= width, "{width}: {:?}", text(&[line]));
                    }
                }
            }
        }
    }

    #[test]
    fn cells_are_aligned_and_the_last_column_is_not_padded() {
        let aligns = vec![Alignment::Left, Alignment::Center, Alignment::Right];
        let grid = layout(
            &table(aligns, &["a", "b", "c"], &[&["xxxx", "xxxx", "xxxx"]]),
            40,
        )
        .unwrap();
        assert_eq!(text(&grid.lines(0).0), ["a    │  b   │    c"]);
        assert_eq!(grid.lines(0).1, [vec![0], vec![8], vec![17]]);
        assert_eq!(grid.rule().content, "─────┼──────┼─────");
        let grid = layout(&table(vec![Alignment::None], &["only"], &[]), 40).unwrap();
        assert_eq!(grid.rule().content, "────");
    }

    #[test]
    fn a_short_cell_leaves_its_rows_blank() {
        let two = vec![Alignment::None; 2];
        let grid = layout(&table(two.clone(), &["k", "v"], &[&["", "one two"]]), 10).unwrap();
        assert_eq!(text(&grid.lines(1).0), ["  │ one two"]);
        let grid = layout(&table(two, &["key", "v"], &[&["a b c d e f g h", "x"]]), 12).unwrap();
        assert_eq!(text(&grid.lines(1).0), ["a b c d e f │ x", "g h         │"]);
        assert_eq!(grid.lines(1).1, [vec![0, 0], vec![14]]);
    }
}
