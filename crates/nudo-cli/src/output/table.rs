//! Aligned columns for the commands that print rows. A cell may carry colour: its width is
//! measured on the text without the escape sequences, so the columns line up with or
//! without a [`Style`](super::Style).
//!
//! ```ignore
//! let mut table = Table::new(2).right(1);
//! table.row([Cell::new("inbox"), Cell::painted("3", style.accent("3"))]);
//! table.row([Cell::new("收件箱"), Cell::new("12")]);
//! let text = table.render();
//! ```

use crate::width::display_width;

/// One cell: the text that is measured and what is printed in its place.
pub(crate) struct Cell {
    width: usize,
    printed: String,
}

#[allow(dead_code, reason = "used by the commands that follow in this series")]
impl Cell {
    /// A cell of `text`, as it is.
    pub(crate) fn new(text: &str) -> Self {
        Self::painted(text, text.to_string())
    }

    /// A cell that prints `painted`, which is `text` with colour around it. `text` is
    /// what gives the width.
    pub(crate) fn painted(text: &str, painted: String) -> Self {
        Self {
            width: display_width(text),
            printed: painted,
        }
    }
}

/// Rows of cells, lined up by column.
pub(crate) struct Table {
    gap: usize,
    right: Vec<usize>,
    rows: Vec<Vec<Cell>>,
}

#[allow(dead_code, reason = "used by the commands that follow in this series")]
impl Table {
    /// An empty table whose columns are `gap` spaces apart.
    pub(crate) fn new(gap: usize) -> Self {
        Self {
            gap,
            right: Vec::new(),
            rows: Vec::new(),
        }
    }

    /// Aligns column `column` (from 0) to the right, as numbers are.
    #[must_use]
    pub(crate) fn right(mut self, column: usize) -> Self {
        self.right.push(column);
        self
    }

    /// Adds a row. Rows may have different numbers of cells.
    pub(crate) fn row(&mut self, cells: impl IntoIterator<Item = Cell>) {
        self.rows.push(cells.into_iter().collect());
    }

    /// The rows, one per line, without a line break at the end. The last cell of a row is
    /// never padded, so a line has no trailing spaces.
    pub(crate) fn render(&self) -> String {
        let columns = self.rows.iter().map(Vec::len).max().unwrap_or(0);
        let widths: Vec<usize> = (0..columns)
            .map(|c| {
                self.rows
                    .iter()
                    .filter_map(|row| row.get(c))
                    .map(|cell| cell.width)
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        let gap = " ".repeat(self.gap);
        self.rows
            .iter()
            .map(|row| {
                let last = row.len().saturating_sub(1);
                let mut line = String::new();
                for (c, cell) in row.iter().enumerate() {
                    if c > 0 {
                        line.push_str(&gap);
                    }
                    let pad = " ".repeat(widths[c] - cell.width);
                    if self.right.contains(&c) {
                        line.push_str(&pad);
                        line.push_str(&cell.printed);
                    } else {
                        line.push_str(&cell.printed);
                        if c != last {
                            line.push_str(&pad);
                        }
                    }
                }
                line
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_line_up_by_display_width() {
        let mut table = Table::new(2).right(1);
        table.row([Cell::new("inbox"), Cell::new("3"), Cell::new("a")]);
        table.row([Cell::new("收件箱"), Cell::new("12"), Cell::new("b")]);
        assert_eq!(table.render(), "inbox    3  a\n收件箱  12  b");
    }

    #[test]
    fn colour_does_not_count_in_the_width() {
        let mut table = Table::new(1);
        table.row([
            Cell::painted("ab", "\x1b[1mab\x1b[0m".into()),
            Cell::new("x"),
        ]);
        table.row([Cell::new("abcd"), Cell::new("y")]);
        assert_eq!(table.render(), "\x1b[1mab\x1b[0m   x\nabcd y");
    }

    #[test]
    fn the_last_cell_is_not_padded_and_rows_may_be_short() {
        let mut table = Table::new(2);
        table.row([Cell::new("a"), Cell::new("long")]);
        table.row([Cell::new("bbb")]);
        assert_eq!(table.render(), "a    long\nbbb");
        assert_eq!(Table::new(2).render(), "");
    }
}
