//! Selecting text in the task detail or the list with the mouse: the rows the detail laid
//! out, which of their cells a drag covers, and the text that copies. `App` holds the one
//! selection there is, and this module the `impl App` that reads and changes it.

use std::ops::Range;

use nudo_core::model::TaskId;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use unicode_width::UnicodeWidthStr;

use super::App;
use crate::tui::shared::links::OpenUrl;
use crate::tui::shared::text::Join;

/// A cell of the detail's text: its row from the top of the text, not of the screen,
/// so that it stays put while the detail scrolls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Point {
    pub row: usize,
    pub col: usize,
}

/// The panel a selection was made in. There is one selection at a time, so that a task
/// that is both selected in the list and open beside it does not paint the list's in the
/// detail too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextPanel {
    Detail,
    List,
}

/// Text selected with the mouse, from where the button went down (`anchor`) to where the
/// pointer is (`head`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub panel: TextPanel,
    /// The task (the open one, or the one in the list) and the panel's width when it
    /// started: it means nothing for another task or once the text is laid out again.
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

/// A row of the detail as plain text: one `String`, and where each grapheme is in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextRow {
    text: String,
    /// Each grapheme with the column it starts at and its byte range in `text`.
    cells: Vec<(usize, Range<usize>)>,
    pub join: Join,
}

impl TextRow {
    pub fn new(line: &Line, join: Join) -> Self {
        let mut col = 0;
        let mut text = String::new();
        let mut cells = Vec::new();
        // A layout row has no text: nothing of it is selected, reversed or copied.
        let spans = if join == Join::Layout {
            &[][..]
        } else {
            &line.spans[..]
        };
        for span in spans {
            for grapheme in span.styled_graphemes(Style::new()) {
                let start = text.len();
                let width = grapheme.symbol.width();
                // The borders of a table are drawing: they are not part of the text.
                if !drawn(join, col) {
                    text.push_str(grapheme.symbol);
                    cells.push((col, start..start + grapheme.symbol.len()));
                }
                col += width;
            }
        }
        Self { text, cells, join }
    }

    /// Whether column `col` is on the text, not on its indent or past its end.
    pub fn on_text(&self, col: usize) -> bool {
        col >= start_of(self.join, 0) && col < self.width() && !self.is_drawn(col)
    }

    /// The first column of its text, past the indent of a row that wraps another.
    pub fn text_start(&self) -> usize {
        start_of(self.join, 0)
    }

    /// The grapheme at `i`.
    fn cell(&self, i: usize) -> &str {
        &self.text[self.cells[i].1.clone()]
    }

    /// The column the grapheme at `i` starts at.
    fn col(&self, i: usize) -> usize {
        self.cells[i].0
    }

    /// The grapheme that covers column `col`; a wide one covers all of its columns.
    #[cfg(test)]
    pub fn symbol_at(&self, col: usize) -> Option<&str> {
        self.index_at(col).map(|i| self.cell(i))
    }

    /// Columns up to the end of its text, without the spaces that pad it.
    pub fn width(&self) -> usize {
        self.last_index()
            .map_or(0, |i| self.col(i) + self.cell(i).width())
    }

    /// The graphemes from column `from` to `to`, both included; a wide one counts if
    /// any of its columns is in. Without the spaces that pad it at the end.
    fn slice(&self, from: usize, to: usize) -> String {
        let text: String = (0..self.cells.len())
            .filter(|&i| self.col(i) <= to && self.col(i) + self.cell(i).width().max(1) > from)
            .map(|i| self.cell(i))
            .collect();
        text.trim_end().to_string()
    }

    /// The grapheme that covers column `col`; a wide one covers all of its columns.
    fn index_at(&self, col: usize) -> Option<usize> {
        (0..self.cells.len())
            .find(|&i| self.col(i) <= col && col < self.col(i) + self.cell(i).width().max(1))
    }

    /// The first grapheme of its text, past the indent of a row that wraps another.
    fn first_index(&self) -> usize {
        let indent = start_of(self.join, 0);
        self.cells
            .iter()
            .position(|(col, _)| *col >= indent)
            .unwrap_or(self.cells.len())
    }

    /// The last grapheme of its text, without the spaces that pad it.
    fn last_index(&self) -> Option<usize> {
        (0..self.cells.len())
            .rev()
            .find(|&i| !self.cell(i).trim().is_empty())
    }

    /// Whether the grapheme at `i` is part of a word.
    fn is_word(&self, i: usize) -> bool {
        i < self.cells.len() && is_word(self.cell(i))
    }

    /// Whether it is the rest of a word the row above it cut in two.
    fn continues_word(&self) -> bool {
        matches!(
            self.join,
            Join::Wrap { space: false, .. }
                | Join::Table {
                    wrap: Some(false),
                    ..
                }
        )
    }

    /// Whether column `col` of the row is drawing, not text: the borders of a table.
    pub fn is_drawn(&self, col: usize) -> bool {
        drawn(self.join, col)
    }
}

/// Whether a grapheme belongs to a word, for a double click. Besides letters, digits and
/// `_`, the characters that ids, dates, paths, URLs and emails are made of, so that those
/// select whole; spaces and `,;()[]{}"'!` end a word.
fn is_word(grapheme: &str) -> bool {
    grapheme
        .chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '_' || "-./:@~%+#=&?".contains(c))
}

/// Characters a word may end with that are rather the sentence's: `end.` selects `end`.
fn is_trailing(grapheme: &str) -> bool {
    matches!(grapheme, "." | ":" | "?")
}

/// Where a link leads: another task, or a web, mail or file address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTo {
    Task(TaskId),
    Url(OpenUrl),
}

/// A piece of a link on one row of the detail's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkPiece {
    pub row: usize,
    /// Its first column, and the column after its last.
    pub from: usize,
    pub to: usize,
}

impl LinkPiece {
    fn contains(&self, at: Point) -> bool {
        self.row == at.row && (self.from..self.to).contains(&at.col)
    }
}

/// A link in the detail's text, where it was laid out: the short id of another task, or
/// the text of a web, mail or file link, which may wrap over several rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// Never empty, top to bottom.
    pub pieces: Vec<LinkPiece>,
    pub to: LinkTo,
}

impl Link {
    /// Its first piece, where it starts.
    pub fn first(&self) -> LinkPiece {
        self.pieces[0]
    }
}

/// A grapheme of the detail's text: its row and its index in that row.
type Grapheme = (usize, usize);

/// A text as it was drawn, for the mouse: the detail's, or the title of a task of the list. The
/// detail's is built from [`DetailLines`] when the mouse needs its rows.
#[derive(Debug, Clone, Default)]
pub struct DetailText {
    pub task: TaskId,
    /// Where its rows are drawn.
    pub inner: Rect,
    pub rows: Vec<TextRow>,
}

/// The title of a task of the list as the last frame drew it: the id and the title, to
/// select them. `text.inner` is where its visible rows are on screen.
#[derive(Debug, Clone, Default)]
pub struct ListText {
    pub text: DetailText,
    /// How many of its rows the top of the list hides.
    pub top: usize,
}

impl ListText {
    /// The cell of the text at screen row `y` and column `x`, which `x` clamps to the
    /// text. Above its rows it stands for the start of the text, and below them for the
    /// end of it, so that a drag that leaves the task stays in it.
    pub fn point_at(&self, x: u16, y: u16) -> Point {
        let inner = self.text.inner;
        let last = self.text.rows.len().saturating_sub(1);
        if y < inner.y {
            return Point {
                row: 0,
                col: self.text.rows.first().map_or(0, TextRow::text_start),
            };
        }
        if y >= inner.bottom() {
            return Point {
                row: last,
                col: usize::MAX,
            };
        }
        let row = (self.top + usize::from(y - inner.y)).min(last);
        let x = x.clamp(inner.x, inner.right().saturating_sub(1));
        let start = self.text.rows.get(row).map_or(0, TextRow::text_start);
        Point {
            row,
            col: usize::from(x - inner.x).max(start),
        }
    }

    /// The cell at screen column `x` and row `y` when it is on the id or the title.
    pub fn text_at(&self, x: u16, y: u16) -> Option<Point> {
        let inner = self.text.inner;
        if !inner.contains(ratatui::layout::Position::new(x, y)) {
            return None;
        }
        let row = self.top + usize::from(y - inner.y);
        let col = usize::from(x - inner.x);
        self.text
            .rows
            .get(row)?
            .on_text(col)
            .then_some(Point { row, col })
    }
}

/// The link of `links` under `at`, if there is one.
fn link_in(links: &[Link], at: Point) -> Option<&LinkTo> {
    links
        .iter()
        .find(|link| link.pieces.iter().any(|piece| piece.contains(at)))
        .map(|link| &link.to)
}

/// The rows to select and copy from the lines of the detail in `range` (the whole text, or
/// the rows on screen), the title's last line as `title` says (the line without the labels
/// beside it), if it does.
pub fn text_rows(
    lines: &[(Line<'static>, Join)],
    title: Option<&(usize, Line<'static>)>,
    range: Range<usize>,
) -> Vec<TextRow> {
    let range = range.start.min(lines.len())..range.end.min(lines.len());
    (lines[range.clone()].iter().zip(range))
        .map(|((line, join), at)| match title {
            Some((title, plain)) if *title == at => TextRow::new(plain, *join),
            _ => TextRow::new(line, *join),
        })
        .collect()
}

/// The text of the open task as the frame laid it out, before turning it into the
/// [`TextRow`]s that select and copy it: building them costs as much as a frame does with a
/// long note, so the frame keeps these lines and the mouse builds the rows when it needs
/// them ([`Self::text`]). Most of what it asks (where a link is, how long the text is) needs
/// none.
#[derive(Debug, Clone, Default)]
pub struct DetailLines {
    pub task: TaskId,
    /// Where its rows are drawn.
    pub inner: Rect,
    /// The largest scroll it can take.
    pub last: usize,
    /// Every line, with how it follows the one above.
    pub lines: Vec<(Line<'static>, Join)>,
    /// The last line of the title without the labels beside it, and its row.
    pub title: Option<(usize, Line<'static>)>,
    /// The links in it, in reading order.
    pub links: Vec<Link>,
}

impl DetailLines {
    /// Where the link under `at` leads, if there is one.
    pub fn link_at(&self, at: Point) -> Option<&LinkTo> {
        link_in(&self.links, at)
    }

    /// The text with a row for every line, to copy it or find a word in it.
    pub fn text(&self) -> DetailText {
        DetailText {
            task: self.task,
            inner: self.inner,
            rows: text_rows(&self.lines, self.title.as_ref(), 0..self.lines.len()),
        }
    }
}

impl DetailText {
    /// The text from `start` to `end`, both included. A row that only wraps the one
    /// above it is joined to it, without its indent, as the text it was laid out from.
    pub fn copy(&self, start: Point, end: Point) -> String {
        let mut out = String::new();
        // Whether a row with text has been copied: layout rows before it add no break.
        let mut started = false;
        for (row, text) in self
            .rows
            .iter()
            .enumerate()
            .take(end.row + 1)
            .skip(start.row)
        {
            let from = if row == start.row { start.col } else { 0 };
            let to = if row == end.row { end.col } else { usize::MAX };
            if text.join == Join::Layout {
                continue;
            }
            if row > start.row && started {
                join_to(&mut out, text.join);
            }
            started = true;
            out.push_str(&text.slice(start_of(text.join, from), to));
        }
        out
    }

    /// The word under `at`, for a double click: its first and its last cell, as
    /// [`Self::copy`] takes them. A word that wrapping cut in two goes on in the row
    /// above or below. Nothing on a space, past the end of the text or on punctuation.
    pub fn word_at(&self, at: Point) -> Option<(Point, Point)> {
        let row = self.rows.get(at.row)?;
        let i = row.index_at(at.col)?;
        if i < row.first_index() || !row.is_word(i) {
            return None;
        }
        let clicked = (at.row, i);
        let start = self.word_start(clicked);
        let end = self.trim_end(self.word_end(clicked), clicked);
        Some((self.point(start), self.point(end)))
    }

    /// The first grapheme of the word that `cell` is in.
    fn word_start(&self, (mut row, mut i): Grapheme) -> Grapheme {
        loop {
            let text = &self.rows[row];
            let first = text.first_index();
            while i > first && text.is_word(i - 1) {
                i -= 1;
            }
            match self.cut_before((row, i)) {
                Some(cell) => (row, i) = cell,
                None => return (row, i),
            }
        }
    }

    /// The last grapheme of the word that `cell` is in.
    fn word_end(&self, (mut row, mut i): Grapheme) -> Grapheme {
        loop {
            let text = &self.rows[row];
            while text.is_word(i + 1) {
                i += 1;
            }
            match self.cut_after((row, i)) {
                Some(cell) => (row, i) = cell,
                None => return (row, i),
            }
        }
    }

    /// The last grapheme of the row above, when `cell` starts the rest of a word that
    /// wrapping cut there.
    fn cut_before(&self, (row, i): Grapheme) -> Option<Grapheme> {
        let text = &self.rows[row];
        if i != text.first_index() || !text.continues_word() {
            return None;
        }
        let above = row.checked_sub(1)?;
        let last = self.rows[above].last_index()?;
        self.rows[above].is_word(last).then_some((above, last))
    }

    /// The first grapheme of the row below, when `cell` ends a row whose word wrapping
    /// cut there.
    fn cut_after(&self, (row, i): Grapheme) -> Option<Grapheme> {
        if self.rows[row].last_index() != Some(i) {
            return None;
        }
        let below = self.rows.get(row + 1).filter(|r| r.continues_word())?;
        let first = below.first_index();
        below.is_word(first).then_some((row + 1, first))
    }

    /// `end` without the trailing `.`, `:` or `?` of a sentence, never before `clicked`.
    fn trim_end(&self, mut end: Grapheme, clicked: Grapheme) -> Grapheme {
        while end > clicked && is_trailing(self.rows[end.0].cell(end.1)) {
            let Some(before) = self.before(end) else {
                break;
            };
            end = before;
        }
        end
    }

    /// The grapheme before `cell` in the same word.
    fn before(&self, (row, i): Grapheme) -> Option<Grapheme> {
        if i > self.rows[row].first_index() {
            Some((row, i - 1))
        } else {
            self.cut_before((row, i))
        }
    }

    fn point(&self, (row, i): Grapheme) -> Point {
        Point {
            row,
            col: self.rows[row].col(i),
        }
    }
}

/// The first column of a row to copy from `col` on: a row with an indent (one that wraps
/// the one above, or an indented line of its own) starts past it.
fn start_of(join: Join, col: usize) -> usize {
    match join {
        Join::Break => col,
        Join::Layout => usize::MAX,
        Join::Indented { indent } | Join::Wrap { indent, .. } | Join::Table { indent, .. } => {
            col.max(indent)
        }
    }
}

/// Whether column `col` of a row joined with `join` is drawing: the border of a table, or
/// what comes before the text of its cell.
fn drawn(join: Join, col: usize) -> bool {
    match join {
        Join::Table {
            indent, sep, end, ..
        } => col < indent || col >= end || sep.is_some_and(|sep| (sep..sep + 2).contains(&col)),
        _ => false,
    }
}

/// Writes what goes between the text copied so far and a row that follows it with `join`:
/// a line break, or for a wrapped row the space it was cut at, if any.
fn join_to(out: &mut String, join: Join) {
    match join {
        Join::Break | Join::Indented { .. } | Join::Table { wrap: None, .. } => out.push('\n'),
        Join::Layout => {}
        Join::Wrap { space, .. }
        | Join::Table {
            wrap: Some(space), ..
        } => {
            if space && !out.is_empty() && !out.ends_with('\n') {
                out.push(' ');
            }
        }
    }
}

impl App {
    /// The text selected with the mouse, while the button is down or since it came up.
    pub fn text_selection(&self) -> Option<Selection> {
        self.text_selection
    }

    /// Forgets the text selected with the mouse.
    pub(in crate::tui) fn clear_text_selection(&mut self) {
        self.text_selection = None;
    }

    /// Selects text with the mouse, in place of what was selected.
    pub(in crate::tui) fn select_text(&mut self, selection: Selection) {
        self.text_selection = Some(selection);
    }

    /// The text dragged over in the detail, while it shows `task`. It means nothing at
    /// another width than its own, which only drawing knows.
    pub fn detail_selection(&self, task: TaskId) -> Option<&Selection> {
        (self.text_selection.as_ref())
            .filter(|s| s.panel == TextPanel::Detail && s.task == task && s.dragged)
    }

    /// The text dragged over in a task of the list, if that is the selection.
    pub fn list_selection(&self) -> Option<&Selection> {
        (self.text_selection.as_ref()).filter(|s| s.panel == TextPanel::List && s.dragged)
    }
}

#[cfg(test)]
mod tests {
    use ratatui::text::Line;

    use super::*;
    use crate::tui::tests::fixture::{local_noon, open_url};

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
    fn layout_rows_add_nothing_to_the_copy_and_have_no_text() {
        let text = rows(&[
            ("above", Join::Break),
            ("", Join::Layout),
            ("╭───╮", Join::Layout),
            ("│ A │", Join::Layout),
            ("╰───╯", Join::Layout),
            ("below", Join::Break),
        ]);
        assert_eq!(text.copy(at(0, 0), at(5, usize::MAX)), "above\nbelow");
        assert_eq!(text.copy(at(2, 0), at(3, usize::MAX)), "");
        assert_eq!(text.rows[3].width(), 0, "nothing to select or reverse");
        assert!(!text.rows[3].on_text(2));
        assert_eq!(text.word_at(at(3, 2)), None);
    }

    #[test]
    fn an_indented_line_copies_without_its_indent() {
        let indented = Join::Indented { indent: 2 };
        let text = rows(&[
            ("date", Join::Break),
            ("  first paragraph", indented),
            ("  ", indented),
            ("  second", indented),
        ]);
        assert_eq!(
            text.copy(at(0, 0), at(3, usize::MAX)),
            "date\nfirst paragraph\n\nsecond"
        );
        assert_eq!(text.copy(at(3, 0), at(3, 4)), "sec");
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

    /// The word a double click at `at` selects, as it copies.
    fn word(text: &DetailText, at: Point) -> Option<String> {
        text.word_at(at).map(|(start, end)| text.copy(start, end))
    }

    #[test]
    fn a_double_click_selects_the_word_under_it() {
        let text = rows(&[("alpha bravo charlie", Join::Break)]);
        assert_eq!(text.word_at(at(0, 8)), Some((at(0, 6), at(0, 10))));
        assert_eq!(word(&text, at(0, 6)).as_deref(), Some("bravo"));
        assert_eq!(word(&text, at(0, 0)).as_deref(), Some("alpha"));
        assert_eq!(word(&text, at(0, 18)).as_deref(), Some("charlie"));
    }

    #[test]
    fn a_double_click_on_a_space_or_past_the_text_selects_nothing() {
        let text = rows(&[("alpha bravo   ", Join::Break), ("  x", WRAP)]);
        assert_eq!(text.word_at(at(0, 5)), None);
        assert_eq!(text.word_at(at(0, 12)), None);
        assert_eq!(text.word_at(at(0, 40)), None);
        assert_eq!(text.word_at(at(1, 0)), None);
        assert_eq!(text.word_at(at(5, 0)), None);
    }

    #[test]
    fn punctuation_ends_a_word_and_selects_nothing_itself() {
        let text = rows(&[("(foo, bar!) \"baz\"", Join::Break)]);
        assert_eq!(word(&text, at(0, 2)).as_deref(), Some("foo"));
        assert_eq!(word(&text, at(0, 7)).as_deref(), Some("bar"));
        assert_eq!(word(&text, at(0, 14)).as_deref(), Some("baz"));
        assert_eq!(text.word_at(at(0, 4)), None);
        assert_eq!(text.word_at(at(0, 0)), None);
    }

    #[test]
    fn a_trailing_full_stop_is_the_sentence_s() {
        let text = rows(&[("the end. Why? See: x", Join::Break)]);
        assert_eq!(word(&text, at(0, 5)).as_deref(), Some("end"));
        assert_eq!(word(&text, at(0, 10)).as_deref(), Some("Why"));
        assert_eq!(word(&text, at(0, 15)).as_deref(), Some("See"));
        // Never past the grapheme clicked.
        assert_eq!(word(&text, at(0, 7)).as_deref(), Some("end."));
    }

    #[test]
    fn urls_paths_dates_and_emails_select_whole() {
        for whole in [
            "https://example.com/a?b=c&d=e#f",
            "~/src/nudo/README.md",
            "2026-12-01",
            "me@example.com",
            "faf5e0",
        ] {
            let text = rows(&[(&format!("see {whole}, then"), Join::Break)]);
            assert_eq!(word(&text, at(0, 6)).as_deref(), Some(whole));
        }
    }

    #[test]
    fn a_wide_character_is_part_of_a_word_on_any_of_its_columns() {
        let text = rows(&[("日本語 x", Join::Break)]);
        // The second column of 本.
        assert_eq!(text.word_at(at(0, 3)), Some((at(0, 0), at(0, 4))));
        assert_eq!(word(&text, at(0, 3)).as_deref(), Some("日本語"));
        assert_eq!(word(&text, at(0, 7)).as_deref(), Some("x"));
    }

    #[test]
    fn a_word_cut_by_wrapping_selects_across_its_rows() {
        let cut = Join::Wrap {
            space: false,
            indent: 2,
        };
        let text = rows(&[("x abcdef", Join::Break), ("  ghi.", cut), ("  ", cut)]);
        assert_eq!(text.word_at(at(0, 4)), Some((at(0, 2), at(1, 4))));
        assert_eq!(word(&text, at(0, 4)).as_deref(), Some("abcdefghi"));
        assert_eq!(word(&text, at(1, 3)).as_deref(), Some("abcdefghi"));
        // The indent is layout.
        assert_eq!(text.word_at(at(1, 1)), None);
    }

    #[test]
    fn a_trailing_full_stop_after_a_cut_trims_back_into_the_row_above() {
        let cut = Join::Wrap {
            space: false,
            indent: 0,
        };
        let text = rows(&[("abc", Join::Break), (".", cut)]);
        assert_eq!(word(&text, at(0, 0)).as_deref(), Some("abc"));
        assert_eq!(text.word_at(at(0, 1)), Some((at(0, 0), at(0, 2))));
    }

    #[test]
    fn rows_wrapped_between_words_or_broken_select_one_word() {
        let text = rows(&[
            ("alpha", Join::Break),
            ("  bravo", WRAP),
            ("charlie", Join::Break),
        ]);
        assert_eq!(word(&text, at(0, 4)).as_deref(), Some("alpha"));
        assert_eq!(word(&text, at(1, 2)).as_deref(), Some("bravo"));
        assert_eq!(word(&text, at(2, 0)).as_deref(), Some("charlie"));
    }

    #[test]
    fn a_wide_character_counts_when_any_of_its_columns_is_in() {
        let text = rows(&[("日本語", Join::Break)]);
        assert_eq!(text.copy(at(0, 1), at(0, 2)), "日本");
        assert_eq!(text.row_width(0), 6);
    }

    #[test]
    fn a_row_slices_combined_and_wide_graphemes_whole() {
        // `e` with a combining accent is one grapheme of one column; each CJK one, two.
        let text = rows(&[("e\u{301}a 日本 b", Join::Break)]);
        assert_eq!(text.row_width(0), 9);
        assert_eq!(text.copy(at(0, 0), at(0, 0)), "e\u{301}");
        assert_eq!(text.copy(at(0, 0), at(0, 1)), "e\u{301}a");
        assert_eq!(text.copy(at(0, 3), at(0, 3)), "日");
        assert_eq!(text.copy(at(0, 4), at(0, 5)), "日本");
        assert_eq!(text.copy(at(0, 5), at(0, 8)), "本 b");
        assert_eq!(text.rows[0].symbol_at(1), Some("a"));
        assert_eq!(text.rows[0].symbol_at(4), Some("日"));
    }

    #[test]
    fn the_range_reads_forwards_whichever_way_it_was_dragged() {
        let selection = Selection {
            panel: TextPanel::Detail,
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

    #[test]
    fn a_link_covers_its_columns_on_each_of_its_rows() {
        let task = LinkTo::Task(TaskId::from_uuid(uuid::Uuid::from_u128(7)));
        let web = LinkTo::Url(open_url("https://example.com"));
        let piece = |row, from, to| LinkPiece { row, from, to };
        let text = DetailLines {
            links: vec![
                Link {
                    pieces: vec![piece(2, 4, 10)],
                    to: task.clone(),
                },
                Link {
                    pieces: vec![piece(3, 6, 12), piece(4, 0, 3)],
                    to: web.clone(),
                },
            ],
            ..DetailLines::default()
        };
        assert_eq!(text.link_at(at(2, 4)), Some(&task));
        assert_eq!(text.link_at(at(2, 9)), Some(&task));
        assert_eq!(text.link_at(at(2, 3)), None);
        assert_eq!(text.link_at(at(2, 10)), None);
        assert_eq!(text.link_at(at(1, 5)), None);
        assert_eq!(text.link_at(at(3, 11)), Some(&web), "its first row");
        assert_eq!(text.link_at(at(4, 0)), Some(&web), "the row it wraps onto");
        assert_eq!(text.link_at(at(4, 3)), None);
    }

    #[test]
    fn detail_lines_build_the_same_rows_as_the_frame_did() {
        let lines = vec![
            (
                Line::raw("○ a title that wraps, with its labels"),
                Join::Break,
            ),
            (Line::raw("  twice"), WRAP),
            (Line::raw("   "), Join::Layout),
            (Line::raw("plain"), Join::Break),
        ];
        // The title's last line is copied without the labels beside it.
        let title = Some((0, Line::raw("○ a title that wraps,")));
        let all = DetailLines {
            lines: lines.clone(),
            title,
            ..DetailLines::default()
        };
        let text = all.text();
        let expected = [
            TextRow::new(&Line::raw("○ a title that wraps,"), Join::Break),
            TextRow::new(&Line::raw("  twice"), WRAP),
            TextRow::new(&Line::raw("   "), Join::Layout),
            TextRow::new(&Line::raw("plain"), Join::Break),
        ];
        assert_eq!(text.rows, expected);
        assert_eq!(text.rows[2].width(), 0, "a layout row has no text");
        assert_eq!(
            text_rows(&all.lines, all.title.as_ref(), 1..3),
            expected[1..3],
            "the rows of a window are the same ones"
        );
        assert_eq!(text_rows(&all.lines, None, 3..9), expected[3..]);
    }

    impl DetailText {
        fn row_width(&self, row: usize) -> usize {
            self.rows[row].width()
        }
    }

    /// A table 18 columns wide: the label up to column 5, a separator at 5 and 6, the
    /// value from 7 and the right border in column 17.
    const FIRST: Join = Join::Table {
        indent: 2,
        sep: Some(5),
        end: 17,
        wrap: None,
    };
    const NEXT: Join = Join::Table {
        indent: 7,
        sep: None,
        end: 17,
        wrap: None,
    };
    const CONTINUED: Join = Join::Table {
        indent: 7,
        sep: None,
        end: 17,
        wrap: Some(true),
    };

    fn table() -> DetailText {
        rows(&[
            ("╭────┬───────────╮", Join::Layout),
            ("│ id │ abc123    │", FIRST),
            ("├────┼───────────┤", Join::Layout),
            ("│ to │ one two   │", FIRST),
            ("│    │ three     │", CONTINUED),
            ("│    │ four      │", NEXT),
            ("╰────┴───────────╯", Join::Layout),
        ])
    }

    #[test]
    fn a_layout_row_is_not_copied() {
        let text = table();
        assert_eq!(
            text.copy(at(0, 0), at(6, usize::MAX)),
            "id abc123\nto one two three\nfour"
        );
        assert_eq!(text.copy(at(2, 0), at(2, usize::MAX)), "");
    }

    #[test]
    fn a_cell_row_copies_without_its_borders() {
        let text = table();
        assert_eq!(text.copy(at(1, 0), at(1, usize::MAX)), "id abc123");
        // From the middle of the label to the middle of the value.
        assert_eq!(text.copy(at(1, 3), at(1, 8)), "d ab");
        assert!(!text.rows[1].on_text(0));
        assert!(!text.rows[1].on_text(5));
        assert!(!text.rows[1].on_text(17));
        assert!(text.rows[1].on_text(7));
    }

    #[test]
    fn a_wrapped_cell_row_joins_with_or_without_a_space() {
        let cut = Join::Table {
            indent: 7,
            sep: None,
            end: 17,
            wrap: Some(false),
        };
        let text = rows(&[("│ id │ abc", FIRST), ("│    │ def", cut)]);
        assert_eq!(
            text.copy(at(0, 0), at(1, usize::MAX)),
            "id abc".to_string() + "def"
        );
        assert_eq!(
            table().copy(at(3, 0), at(4, usize::MAX)),
            "to one two three"
        );
    }

    #[test]
    fn a_double_click_on_a_border_selects_nothing() {
        let text = table();
        assert_eq!(text.word_at(at(1, 5)), None);
        assert_eq!(text.word_at(at(1, 0)), None);
        assert_eq!(text.word_at(at(1, 9)), Some((at(1, 7), at(1, 12))));
    }

    #[test]
    fn only_a_dragged_selection_of_the_task_shown_counts() {
        let mut app = App::new(None, local_noon("2026-10-19").date_naive(), "test".into());
        let task = TaskId::now_v7();
        let point = Point { row: 0, col: 0 };
        let pressed = Selection {
            panel: TextPanel::Detail,
            task,
            width: 40,
            anchor: point,
            head: point,
            dragged: false,
            held: true,
        };
        app.select_text(pressed);
        assert_eq!(app.detail_selection(task), None, "not dragged yet");
        let dragged = Selection {
            dragged: true,
            ..pressed
        };
        app.select_text(dragged);
        assert_eq!(app.detail_selection(task), Some(&dragged));
        assert_eq!(app.detail_selection(TaskId::now_v7()), None);
        assert_eq!(app.text_selection(), Some(dragged));
        assert_eq!(app.list_selection(), None, "not the list's");
        let listed = Selection {
            panel: TextPanel::List,
            ..dragged
        };
        app.select_text(listed);
        assert_eq!(app.detail_selection(task), None, "not the detail's");
        assert_eq!(app.list_selection(), Some(&listed));
        app.clear_text_selection();
        assert_eq!(app.text_selection(), None);
    }
}
