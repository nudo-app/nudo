//! Laying out text in terminal columns: wrapping and truncating.

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Columns the grapheme `g` takes in a terminal, measured as ratatui does when it draws it.
pub(in crate::tui) fn grapheme_width(g: &str) -> usize {
    UnicodeWidthStr::width(g)
}

/// The items of a hint the catalog writes as one text, such as «space check · enter save»:
/// split on ` · `, then each into its key and what it does on its first space.
pub(in crate::tui) fn split_hints(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.split(" · ")
        .map(|item| item.split_once(' ').unwrap_or((item, "")))
}

/// A count of columns or rows as a screen coordinate, saturating at `u16::MAX`: ratatui
/// clips whatever falls past the area it draws in.
pub(in crate::tui) fn to_u16(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

/// Splits text into lines of at most `width` columns, breaking between words; a word
/// longer than a line is split where it overflows.
pub(in crate::tui) fn wrap(text: &str, width: usize) -> Vec<String> {
    wrap_spaced(text, width)
        .into_iter()
        .map(|(row, _)| row)
        .collect()
}

/// How many rows [`wrap_spans_hanging`] splits `text` into and how wide the last one is,
/// counted without building them, with a first row of `first_width` columns and the rest
/// `width`. It takes the same breaks as [`RowWrap`] with one style and words a space
/// apart, and a test checks the two against each other. The list measures every title at
/// every frame.
pub(in crate::tui) fn wrap_count_hanging(
    text: &str,
    first_width: usize,
    width: usize,
) -> (usize, usize) {
    let mut count = RowCount::new(first_width, width);
    for word in text.split_whitespace() {
        count.word(word);
    }
    count.finish()
}

/// The rows of a plain text, counted: the same breaks [`RowWrap`] makes, without
/// building the rows.
struct RowCount {
    /// The rows laid out so far.
    rows: usize,
    /// The width of the row being filled.
    row_width: usize,
    /// Whether the row being filled holds no word yet.
    row_empty: bool,
    first_width: usize,
    width: usize,
}

impl RowCount {
    fn new(first_width: usize, width: usize) -> Self {
        Self {
            rows: 0,
            row_width: 0,
            row_empty: true,
            first_width,
            width,
        }
    }

    /// The width of the row being filled.
    fn limit(&self) -> usize {
        if self.rows == 0 {
            self.first_width
        } else {
            self.width
        }
    }

    /// A word, which may not fit on the row being filled.
    fn word(&mut self, word: &str) {
        let word_width = word.width();
        // The space before a word counts only after another word on its row.
        let gap = usize::from(!self.row_empty);
        // The word fits, after the gap.
        if self.row_width + gap + word_width <= self.limit() {
            self.row_width += gap + word_width;
            self.row_empty = false;
            return;
        }
        self.break_row(word_width);
        // The word starts a row,
        if word_width <= self.limit() {
            self.row_width = word_width;
            self.row_empty = false;
        } else {
            // or is cut where it overflows.
            self.cut_word(word);
        }
    }

    /// Ends the row before a word that does not fit on it.
    fn break_row(&mut self, word_width: usize) {
        // A first word too wide for a narrower first row moves to the next one whole,
        // unless no row fits it and it is cut anyway.
        let skip_first = self.rows == 0
            && self.first_width < self.width
            && (word_width <= self.width || self.first_width == 0);
        if !self.row_empty || skip_first {
            self.rows += 1;
            self.row_width = 0;
            self.row_empty = true;
        }
    }

    /// Counts the rows of a word wider than a row, cut wherever the row is full.
    fn cut_word(&mut self, word: &str) {
        for g in word.graphemes(true) {
            let w = grapheme_width(g);
            if self.row_width + w > self.limit() && self.row_width > 0 {
                self.rows += 1;
                self.row_width = 0;
            }
            self.row_width += w;
        }
        self.row_empty = false;
    }

    /// The rows there are, the last one included, and how wide the last one is.
    fn finish(mut self) -> (usize, usize) {
        if !self.row_empty || self.rows == 0 {
            self.rows += 1;
        }
        (self.rows, self.row_width)
    }
}

/// [`wrap`], with whether each row starts after a break between words; see
/// [`wrap_spans_spaced`].
pub(in crate::tui) fn wrap_spaced(text: &str, width: usize) -> Vec<(String, bool)> {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    wrap_spans_spaced(vec![Span::raw(words)], width)
        .into_iter()
        .map(|(row, spaced)| {
            (
                row.iter().map(|span| span.content.as_ref()).collect(),
                spaced,
            )
        })
        .collect()
}

/// How a row on screen follows the one above it, so that copying rows gives back the
/// text they were laid out from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Join {
    /// A line of its own.
    #[default]
    Break,
    /// A line of its own whose first `indent` columns are layout, as the margin that sets
    /// a comment's body under its date.
    Indented { indent: usize },
    /// A row that is drawing or spacing (a box around a title, a band of padding, a blank
    /// line between sections) and contributes nothing to the copied text: it adds no line
    /// break and has no text to select.
    Layout,
    /// The same line, wrapped. `indent` columns at the start of the row are layout (a
    /// hanging indent, a quote bar), not text; `space` tells a break between words from
    /// a word cut in two.
    Wrap { space: bool, indent: usize },
    /// A row inside a table whose borders are drawing: the text starts at column `indent`
    /// and ends before column `end`, and the two columns from `sep` on (a separator's
    /// `│ ` between two cells of the row) are drawing too. `wrap` is `None` for a row that
    /// is a line of its own, and `Some(space)` for one that wraps the cell above it, as
    /// [`Join::Wrap`] says.
    Table {
        indent: usize,
        sep: Option<usize>,
        end: usize,
        wrap: Option<bool>,
    },
}

/// Splits styled text into rows of at most `width` columns, breaking between words;
/// a word longer than a row is cut.
pub(in crate::tui) fn wrap_spans(
    spans: Vec<Span<'static>>,
    width: usize,
) -> Vec<Vec<Span<'static>>> {
    wrap_spans_hanging(spans, width, width)
}

/// Puts a one-column margin in front of each row, as the footer draws its rows.
pub(in crate::tui) fn margined(rows: Vec<Vec<Span<'static>>>) -> Vec<Line<'static>> {
    rows.into_iter()
        .map(|row| {
            let mut spans = vec![Span::raw(" ")];
            spans.extend(row);
            Line::from(spans)
        })
        .collect()
}

/// [`wrap_spans`], with whether each row starts after a break between words (`true`)
/// rather than inside a word that was cut; `false` for the first.
pub(in crate::tui) fn wrap_spans_spaced(
    spans: Vec<Span<'static>>,
    width: usize,
) -> Vec<(Vec<Span<'static>>, bool)> {
    wrap_rows(spans, width, width)
}

/// [`wrap_spans_spaced`] with a first row of only `first_width` columns, for text that
/// shares its first row with something before it. A first word that does not fit there
/// but fits a whole row starts on the second row, which leaves the first one empty.
pub(in crate::tui) fn wrap_spans_spaced_hanging(
    spans: Vec<Span<'static>>,
    first_width: usize,
    width: usize,
) -> Vec<(Vec<Span<'static>>, bool)> {
    wrap_rows(spans, first_width, width)
}

/// [`wrap_spans`] with a first row of only `first_width` columns, for text that shares
/// its first row with something before it. A first word that does not fit there but
/// fits a whole row starts on the second row, which leaves the first one empty.
pub(in crate::tui) fn wrap_spans_hanging(
    spans: Vec<Span<'static>>,
    first_width: usize,
    width: usize,
) -> Vec<Vec<Span<'static>>> {
    wrap_rows(spans, first_width, width)
        .into_iter()
        .map(|(row, _)| row)
        .collect()
}

fn wrap_rows(
    spans: Vec<Span<'static>>,
    first_width: usize,
    width: usize,
) -> Vec<(Vec<Span<'static>>, bool)> {
    let mut wrap = RowWrap::new(first_width, width);
    for (space, run) in tokens(spans) {
        if space {
            wrap.space(run);
        } else {
            wrap.word(run);
        }
    }
    wrap.finish()
}

/// The words of `spans` and the spaces between them, each a run of spans with whether it
/// is a space. Any whitespace counts as a space.
fn tokens(spans: Vec<Span<'static>>) -> Vec<(bool, Vec<Span<'static>>)> {
    let mut tokens: Vec<(bool, Vec<Span<'static>>)> = Vec::new();
    for span in spans {
        for g in span.content.graphemes(true) {
            for (space, text) in split_blanks(g) {
                match tokens.last_mut() {
                    Some((kind, run)) if *kind == space => push_styled(run, &text, span.style),
                    _ => tokens.push((space, vec![Span::styled(text, span.style)])),
                }
            }
        }
    }
    tokens
}

/// A grapheme as the pieces [`tokens`] takes: if it starts with whitespace, a space for
/// each of its whitespace chars and then a word for what is left of it.
fn split_blanks(g: &str) -> Vec<(bool, String)> {
    let at = g.find(|c: char| !c.is_whitespace()).unwrap_or(g.len());
    let (blanks, rest) = g.split_at(at);
    [
        (true, " ".repeat(blanks.chars().count())),
        (false, rest.to_string()),
    ]
    .into_iter()
    .filter(|(_, text)| !text.is_empty())
    .collect()
}

/// Adds `text` to `run`, in its last span if that has the same style.
fn push_styled(run: &mut Vec<Span<'static>>, text: &str, style: Style) {
    match run.last_mut() {
        Some(last) if last.style == style => last.content.to_mut().push_str(text),
        _ => run.push(Span::styled(text.to_string(), style)),
    }
}

fn run_width(run: &[Span]) -> usize {
    run.iter().map(Span::width).sum()
}

/// The rows [`wrap_rows`] has laid out so far, and the one it is filling.
struct RowWrap {
    rows: Vec<(Vec<Span<'static>>, bool)>,
    row: Vec<Span<'static>>,
    row_width: usize,
    /// Whether `row` starts after a break between words.
    spaced: bool,
    /// The space after the last word of `row`, kept until the next word shows whether
    /// it fits on the row.
    gap: Vec<Span<'static>>,
    first_width: usize,
    width: usize,
}

impl RowWrap {
    fn new(first_width: usize, width: usize) -> Self {
        Self {
            rows: Vec::new(),
            row: Vec::new(),
            row_width: 0,
            spaced: false,
            gap: Vec::new(),
            first_width,
            width,
        }
    }

    /// The width of the row being filled.
    fn limit(&self) -> usize {
        if self.rows.is_empty() {
            self.first_width
        } else {
            self.width
        }
    }

    /// A space at the start of a row is dropped.
    fn space(&mut self, run: Vec<Span<'static>>) {
        if !self.row.is_empty() {
            self.gap = run;
        }
    }

    fn word(&mut self, run: Vec<Span<'static>>) {
        let word_width = run_width(&run);
        let gap_width = run_width(&self.gap);
        if self.row_width + gap_width + word_width <= self.limit() {
            self.row_width += gap_width + word_width;
            self.row.append(&mut self.gap);
            self.row.extend(run);
            return;
        }
        self.break_row(word_width);
        if word_width <= self.limit() {
            self.row_width = word_width;
            self.row = run;
        } else {
            self.cut_word(run);
        }
    }

    /// Ends the row before a word that does not fit on it, dropping the gap.
    fn break_row(&mut self, word_width: usize) {
        let after_gap = !self.gap.is_empty();
        self.gap.clear();
        // A first word too wide for a narrower first row moves to the next one whole,
        // unless no row fits it and it is cut anyway.
        let skip_first = self.rows.is_empty()
            && self.first_width < self.width
            && (word_width <= self.width || self.first_width == 0);
        if !self.row.is_empty() || skip_first {
            self.rows.push((std::mem::take(&mut self.row), self.spaced));
            self.spaced = after_gap;
            self.row_width = 0;
        }
    }

    /// Lays out a word wider than a row, cut wherever the row is full.
    fn cut_word(&mut self, run: Vec<Span<'static>>) {
        for span in run {
            for g in span.content.graphemes(true) {
                let w = grapheme_width(g);
                if self.row_width + w > self.limit() && self.row_width > 0 {
                    self.rows.push((std::mem::take(&mut self.row), self.spaced));
                    self.spaced = false;
                    self.row_width = 0;
                }
                push_styled(&mut self.row, g, span.style);
                self.row_width += w;
            }
        }
    }

    fn finish(mut self) -> Vec<(Vec<Span<'static>>, bool)> {
        if !self.row.is_empty() || self.rows.is_empty() {
            self.rows.push((self.row, self.spaced));
        }
        self.rows
    }
}

/// Cuts `text` to `width` columns, with an ellipsis if it does not fit.
pub(in crate::tui) fn truncate(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut out = String::new();
    let mut used = 0;
    for g in text.graphemes(true) {
        let w = grapheme_width(g);
        if used + w + 1 > width {
            break;
        }
        out.push_str(g);
        used += w;
    }
    if width > 0 {
        out.push('…');
    }
    out
}

/// Cuts the start of `text` to leave `width` columns, with an ellipsis if it does not fit.
pub(in crate::tui) fn truncate_start(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut kept = Vec::new();
    let mut used = 0;
    for g in text.graphemes(true).rev() {
        let w = grapheme_width(g);
        if used + w + 1 > width {
            break;
        }
        kept.push(g);
        used += w;
    }
    if width > 0 {
        kept.push("…");
    }
    kept.into_iter().rev().collect()
}

/// An input laid out in rows, with where its cursor falls.
#[derive(Debug, PartialEq)]
pub(in crate::tui) struct InputRows {
    pub rows: Vec<String>,
    pub cursor_row: usize,
    pub cursor_column: usize,
}

/// Lays out editable text in rows of at most `width` columns, the first of which
/// starts at column `start`. Breaks between words like `wrap`, but keeps every
/// grapheme, so that the cursor (a byte offset on a grapheme boundary) has a place in
/// the rows: a space past the end hangs off its row, which keeps words aligned, and
/// after a full row the cursor starts a new one.
pub(in crate::tui) fn input_rows(
    text: &str,
    start: usize,
    cursor: usize,
    width: usize,
) -> InputRows {
    let InputLayout {
        mut rows,
        positions,
        ..
    } = lay_out(text, start, width);
    let at = positions
        .partition_point(|p| p.0 <= cursor)
        .saturating_sub(1);
    let (_, cursor_row, cursor_column) = positions[at];
    // A cursor past a full last row starts a row of its own.
    if cursor_row == rows.len() {
        rows.push(String::new());
    }
    InputRows {
        rows,
        cursor_row,
        cursor_column,
    }
}

/// Where [`input_rows`] draws the cursor at each grapheme boundary of the text, the end
/// included, as (byte offset, row, column). Columns count display width, the first row's
/// from `start`.
pub(in crate::tui) fn input_positions(
    text: &str,
    start: usize,
    width: usize,
) -> Vec<(usize, usize, usize)> {
    lay_out(text, start, width).positions
}

/// Whether `g`, a grapheme, starts with whitespace.
fn is_blank(g: &str) -> bool {
    g.chars().next().is_some_and(char::is_whitespace)
}

/// The rows of `text` and where each cursor position falls on them. The position past
/// the end may fall on a row of its own, after a full last row, which `rows` leaves out.
fn lay_out(text: &str, start: usize, width: usize) -> InputLayout {
    let mut layout = InputLayout {
        rows: vec![String::new()],
        column: start,
        positions: Vec::new(),
        width,
    };
    let mut after_blank = true;
    for (at, g) in text.grapheme_indices(true) {
        if matches!(g, "\n" | "\r\n") {
            layout.hard_break(at);
        } else {
            let word = if after_blank && !is_blank(g) {
                word_width(&text[at..])
            } else {
                0
            };
            layout.put(at, g, word);
        }
        after_blank = is_blank(g);
    }
    layout.finish(text.len());
    layout
}

/// The width of the word that `text` starts with.
fn word_width(text: &str) -> usize {
    text.graphemes(true)
        .take_while(|g| !is_blank(g))
        .map(grapheme_width)
        .sum()
}

/// The rows [`lay_out`] has laid out so far, and where each cursor position fell.
struct InputLayout {
    rows: Vec<String>,
    /// Where the next grapheme goes on the last row.
    column: usize,
    /// (byte offset, row, column) of the cursor at each boundary laid out so far.
    positions: Vec<(usize, usize, usize)>,
    width: usize,
}

impl InputLayout {
    /// A line break at byte `at`, which is never part of a row itself. A cursor on it
    /// stays within the row.
    fn hard_break(&mut self, at: usize) {
        let column = self.column.min(self.width.saturating_sub(1));
        self.positions.push((at, self.rows.len() - 1, column));
        self.new_row();
    }

    /// Puts the grapheme `g`, at byte `at`, on the rows, on a new one if a word that
    /// starts with it (`word` columns wide, 0 if none does) fits a whole row but not the
    /// rest of this one, or if `g` itself does not fit. A space never breaks: it hangs
    /// off its row.
    fn put(&mut self, at: usize, g: &str, word: usize) {
        let w = grapheme_width(g);
        let word_moves = word > 0 && word <= self.width && self.column + word > self.width;
        let overflows = self.column + w > self.width && !is_blank(g);
        if self.column > 0 && (word_moves || overflows) {
            self.new_row();
        }
        self.positions.push((at, self.rows.len() - 1, self.column));
        self.rows.last_mut().expect("a row").push_str(g);
        self.column += w;
    }

    fn new_row(&mut self) {
        self.rows.push(String::new());
        self.column = 0;
    }

    /// Adds the position at byte `end`, past the end of the text: after a full row, at
    /// the start of the next one, which is left out of `rows`.
    fn finish(&mut self, end: usize) {
        let (row, column) = if self.column >= self.width {
            (self.rows.len(), 0)
        } else {
            (self.rows.len() - 1, self.column)
        };
        self.positions.push((end, row, column));
    }
}

#[cfg(test)]
mod tests {
    use ratatui::style::{Modifier, Style};

    use super::*;

    /// Words of every kind: wide, zero-width, combining, an emoji that a variation
    /// selector widens, and long enough to be cut.
    const PIECES: &[&str] = &[
        "a",
        "bb",
        "ccc",
        "dddddddd",
        "日本",
        "語",
        "\u{200b}",
        "e\u{301}",
        "☺\u{fe0f}",
        "🎉",
        "👨\u{200d}👩\u{200d}👧",
        "x☺",
        "\u{fe0f}",
        " ",
        " ",
        "  ",
        "\t",
        "\u{3000}",
    ];

    /// The first `count` texts of a fixed sequence, so that every run tries the same ones.
    fn seeded_texts(count: usize) -> Vec<String> {
        let mut seed: u64 = 0x5eed;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) as usize % n
        };
        (0..count)
            .map(|_| (0..next(14)).map(|_| PIECES[next(PIECES.len())]).collect())
            .collect()
    }

    #[test]
    fn wrap_count_hanging_counts_the_rows_of_wrap() {
        for text in seeded_texts(3_000) {
            for width in 0..=14 {
                assert_eq!(
                    wrap_count_hanging(&text, width, width).0,
                    wrap(&text, width).len(),
                    "{text:?} in {width} columns: {:?}",
                    wrap(&text, width)
                );
            }
        }
    }

    #[test]
    fn wrap_count_hanging_counts_the_rows_of_a_hanging_wrap() {
        // The `first x width` grid makes each text cost 225 wraps, so fewer texts here.
        for text in seeded_texts(300) {
            // The words of the text, a space apart, as the wrapper sees them.
            let words: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
            for first in 0..=14 {
                for width in 0..=14 {
                    let rows = wrap_spans_hanging(vec![Span::raw(words.clone())], first, width);
                    let (count, _) = wrap_count_hanging(&text, first, width);
                    assert_eq!(
                        count,
                        rows.len(),
                        "{text:?} in {first} and {width} columns: {rows:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn wrap_collapses_whitespace() {
        assert_eq!(wrap("  a   b  ", 10), ["a b"]);
        assert_eq!(wrap(" \t ", 10), [""]);
    }

    #[test]
    fn wrap_splits_wide_characters_at_the_column_limit() {
        assert_eq!(wrap("日本語です", 4), ["日本", "語で", "す"]);
        assert_eq!(wrap("ab 日本語", 5), ["ab", "日本", "語"]);
    }

    #[test]
    fn wrap_spans_keeps_styles_across_a_break() {
        let bold = Style::new().add_modifier(Modifier::BOLD);
        let rows = wrap_spans(vec![Span::raw("one "), Span::styled("two three", bold)], 7);
        assert_eq!(
            rows,
            [
                vec![Span::raw("one"), Span::raw(" "), Span::styled("two", bold)],
                vec![Span::styled("three", bold)],
            ]
        );
    }

    /// Hanging-wrapped rows as plain text.
    fn hanging(text: &str, first_width: usize, width: usize) -> Vec<String> {
        wrap_spans_hanging(vec![Span::raw(text.to_string())], first_width, width)
            .into_iter()
            .map(|row| row.iter().map(|span| span.content.as_ref()).collect())
            .collect()
    }

    #[test]
    fn a_hanging_wrap_narrows_only_the_first_row() {
        assert_eq!(hanging("one two three", 4, 9), ["one", "two three"]);
        // A first word too wide for the first row starts on the second.
        assert_eq!(hanging("three two", 4, 9), ["", "three two"]);
        assert_eq!(hanging("one two", 0, 9), ["", "one two"]);
        // One too wide for any row is cut from the first row on.
        assert_eq!(hanging("abcdefghij", 2, 4), ["ab", "cdef", "ghij"]);
        assert_eq!(hanging("abcdef", 0, 4), ["", "abcd", "ef"]);
    }

    fn layout(text: &str, start: usize, cursor: usize, width: usize) -> InputRows {
        input_rows(text, start, cursor, width)
    }

    #[test]
    fn input_rows_break_between_words_and_keep_the_spaces() {
        let at = layout("one two  three", 0, 14, 8);
        assert_eq!(at.rows, ["one two  ", "three"]);
        assert_eq!((at.cursor_row, at.cursor_column), (1, 5));
    }

    #[test]
    fn input_rows_hang_every_space_past_the_end() {
        let at = layout("abcdefghij   k", 0, 14, 10);
        assert_eq!(at.rows, ["abcdefghij   ", "k"]);
        assert_eq!((at.cursor_row, at.cursor_column), (1, 1));
    }

    #[test]
    fn input_rows_leave_the_start_of_the_first_row_to_the_prompt() {
        let at = layout("abc defg", 5, 0, 10);
        assert_eq!(at.rows, ["abc ", "defg"]);
        assert_eq!((at.cursor_row, at.cursor_column), (0, 5));
        // A word that does not fit after the prompt goes to the next row.
        assert_eq!(layout("abcdefgh", 5, 8, 10).rows, ["", "abcdefgh"]);
    }

    #[test]
    fn input_rows_split_a_word_longer_than_a_row() {
        let at = layout("abcdefgh", 0, 4, 3);
        assert_eq!(at.rows, ["abc", "def", "gh"]);
        assert_eq!((at.cursor_row, at.cursor_column), (1, 1));
    }

    #[test]
    fn input_rows_open_a_row_for_a_cursor_after_a_full_one() {
        let at = layout("abc", 0, 3, 3);
        assert_eq!(at.rows, ["abc", ""]);
        assert_eq!((at.cursor_row, at.cursor_column), (1, 0));
        // On the last character it stays on the row.
        let at = layout("abc", 0, 2, 3);
        assert_eq!((at.cursor_row, at.cursor_column), (0, 2));
    }

    #[test]
    fn input_rows_count_columns_for_wide_characters() {
        let at = layout("日本語", 0, 6, 4);
        assert_eq!(at.rows, ["日本", "語"]);
        assert_eq!((at.cursor_row, at.cursor_column), (1, 0));
    }

    #[test]
    fn input_rows_of_an_empty_text_put_the_cursor_after_the_prompt() {
        let at = layout("", 5, 0, 10);
        assert_eq!(at.rows, [""]);
        assert_eq!((at.cursor_row, at.cursor_column), (0, 5));
    }

    #[test]
    fn input_rows_break_at_line_breaks() {
        let at = layout("ab\ncd", 0, 2, 10);
        assert_eq!(at.rows, ["ab", "cd"]);
        assert_eq!((at.cursor_row, at.cursor_column), (0, 2));
        let at = layout("ab\ncd", 0, 3, 10);
        assert_eq!((at.cursor_row, at.cursor_column), (1, 0));
        let at = layout("ab\ncd", 0, 5, 10);
        assert_eq!((at.cursor_row, at.cursor_column), (1, 2));
    }

    #[test]
    fn input_rows_open_a_row_after_a_trailing_break() {
        let at = layout("ab\n", 0, 3, 10);
        assert_eq!(at.rows, ["ab", ""]);
        assert_eq!((at.cursor_row, at.cursor_column), (1, 0));
        // Blank lines stay.
        assert_eq!(layout("a\n\nb", 0, 5, 10).rows, ["a", "", "b"]);
    }

    #[test]
    fn input_rows_wrap_and_count_wide_characters_after_a_break() {
        let at = layout("日\n日本語", 0, 13, 4);
        assert_eq!(at.rows, ["日", "日本", "語"]);
        assert_eq!((at.cursor_row, at.cursor_column), (2, 2));
        // The first row's start only counts before the first break.
        assert_eq!(layout("a\nbcdef", 6, 7, 8).rows, ["a", "bcdef"]);
    }

    fn positions(text: &str, start: usize, width: usize) -> Vec<(usize, usize)> {
        (input_positions(text, start, width).into_iter())
            .map(|(_, row, column)| (row, column))
            .collect()
    }

    #[test]
    fn input_positions_are_where_input_rows_draws_the_cursor() {
        const PIECES: &[&str] = &[
            "a",
            "bb",
            "dddddddd",
            "日本",
            "🎉",
            "👨\u{200d}👩\u{200d}👧",
            "e\u{301}",
            "☺\u{fe0f}",
            " ",
            "  ",
            "\n",
        ];
        let mut seed: u64 = 0x5eed;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) as usize % n
        };
        for _ in 0..300 {
            let text: String = (0..next(10)).map(|_| PIECES[next(PIECES.len())]).collect();
            for start in [0, 3] {
                for width in 1..=14 {
                    let all = input_positions(&text, start, width);
                    assert_eq!(all.len(), text.graphemes(true).count() + 1, "{text:?}");
                    for &(cursor, row, column) in &all {
                        let rows = input_rows(&text, start, cursor, width);
                        assert_eq!(
                            (row, column),
                            (rows.cursor_row, rows.cursor_column),
                            "{text:?} at {cursor}, start {start}, {width} columns"
                        );
                        assert!(rows.cursor_row < rows.rows.len());
                    }
                    // Each position is on the row of the one before it or below.
                    assert!(
                        all.windows(2).all(|w| w[0].1 <= w[1].1),
                        "{text:?}: {all:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn input_positions_follow_the_rows() {
        // A word that does not fit moves to the next row; the space hangs.
        assert_eq!(
            positions("ab cd", 0, 4),
            [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]
        );
        // A word longer than a row is split.
        assert_eq!(
            positions("abcde", 0, 3),
            [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]
        );
        // A hard break ends its row within it; one at the end opens a row.
        assert_eq!(
            positions("abc\n", 0, 3),
            [(0, 0), (0, 1), (0, 2), (0, 2), (1, 0)]
        );
        // After a full last row, the end is on the next row.
        assert_eq!(positions("ab", 0, 2), [(0, 0), (0, 1), (1, 0)]);
        // The prompt pushes the first row, and wide chars take two columns.
        assert_eq!(positions("日本", 3, 6), [(1, 0), (1, 2), (1, 4)]);
        assert_eq!(positions("a日", 3, 10), [(0, 3), (0, 4), (0, 6)]);
    }

    #[test]
    fn wrap_measures_an_emoji_sequence_as_one_two_column_grapheme() {
        let family = "👨\u{200d}👩\u{200d}👧";
        assert_eq!(
            wrap(&format!("{family}{family}"), 4),
            [format!("{family}{family}")]
        );
    }

    #[test]
    fn input_rows_put_the_cursor_after_a_zwj_sequence_two_columns_on() {
        let family = "👨\u{200d}👩\u{200d}👧";
        let text = format!("{family}x");
        assert_eq!(layout(&text, 0, family.len(), 10).cursor_column, 2);
    }

    #[test]
    fn truncate_never_splits_a_grapheme() {
        let family = "👨\u{200d}👩\u{200d}👧";
        assert_eq!(
            truncate(&format!("{family}{family}{family}"), 5),
            format!("{family}{family}…")
        );
    }

    #[test]
    fn truncate_adds_an_ellipsis_only_when_needed() {
        assert_eq!(truncate("short", 10), "short");
        assert_eq!(truncate("a longer name", 6), "a lon…");
        assert_eq!(truncate("日本語です", 6), "日本…");
        assert_eq!(truncate("abc", 0), "");
    }

    #[test]
    fn truncate_start_keeps_the_end() {
        assert_eq!(truncate_start("abcdef", 6), "abcdef");
        assert_eq!(truncate_start("abcdef", 4), "…def");
        assert_eq!(truncate_start("abcdef", 0), "");
    }
}
