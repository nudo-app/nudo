//! Laying out text in terminal columns: wrapping and truncating.

use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Columns `c` takes in a terminal.
pub(in crate::tui) fn char_width(c: char) -> usize {
    UnicodeWidthChar::width(c).unwrap_or(0)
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

/// How many rows [`wrap`] splits `text` into, counted without building them: the list
/// measures every title at every frame. It takes the same breaks as [`wrap_rows`] with one
/// style and words a space apart (each step is marked with the one it stands for), and a
/// test checks the two against each other.
pub(in crate::tui) fn wrap_count(text: &str, width: usize) -> usize {
    let mut rows = 0;
    let mut row_width = 0;
    let mut row_empty = true;
    for word in text.split_whitespace() {
        // The space before a word counts only after another word on its row.
        let gap = usize::from(!row_empty);
        let word_width = word.width();
        // The word fits, after the gap.
        if row_width + gap + word_width <= width {
            row_width += gap + word_width;
            row_empty = false;
            continue;
        }
        // Else it starts a row,
        if !row_empty {
            rows += 1;
            row_width = 0;
        }
        row_empty = false;
        // whole if it fits one,
        if word_width <= width {
            row_width = word_width;
            continue;
        }
        // or cut where it overflows.
        for c in word.chars() {
            let w = char_width(c);
            if row_width + w > width && row_width > 0 {
                rows += 1;
                row_width = 0;
            }
            row_width += w;
        }
    }
    if !row_empty || rows == 0 {
        rows += 1;
    }
    rows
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
    /// The same line, wrapped. `indent` columns at the start of the row are layout (a
    /// hanging indent, a quote bar), not text; `space` tells a break between words from
    /// a word cut in two.
    Wrap { space: bool, indent: usize },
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
    // Words and the spaces between them, each a run of spans.
    let mut tokens: Vec<(bool, Vec<Span<'static>>)> = Vec::new();
    for span in spans {
        for c in span.content.chars() {
            let space = c.is_whitespace();
            let c = if space { ' ' } else { c };
            match tokens.last_mut() {
                Some((kind, run)) if *kind == space => match run.last_mut() {
                    Some(last) if last.style == span.style => last.content.to_mut().push(c),
                    _ => run.push(Span::styled(c.to_string(), span.style)),
                },
                _ => tokens.push((space, vec![Span::styled(c.to_string(), span.style)])),
            }
        }
    }

    let run_width = |run: &[Span]| run.iter().map(Span::width).sum::<usize>();
    let mut rows = Vec::new();
    let mut row: Vec<Span<'static>> = Vec::new();
    let mut row_width = 0;
    // Whether `row` starts after a break between words.
    let mut spaced = false;
    let mut gap: Vec<Span<'static>> = Vec::new();
    for (space, run) in tokens {
        if space {
            if !row.is_empty() {
                gap = run;
            }
            continue;
        }
        let word_width = run_width(&run);
        let gap_width = run_width(&gap);
        let limit = |rows: &[(Vec<Span>, bool)]| if rows.is_empty() { first_width } else { width };
        if row_width + gap_width + word_width <= limit(&rows) {
            row_width += gap_width + word_width;
            row.append(&mut gap);
            row.extend(run);
            continue;
        }
        let after_gap = !gap.is_empty();
        gap.clear();
        // A first word too wide for a narrower first row moves to the next one whole,
        // unless no row fits it and it is cut anyway.
        let skip_first =
            rows.is_empty() && first_width < width && (word_width <= width || first_width == 0);
        if !row.is_empty() || skip_first {
            rows.push((std::mem::take(&mut row), spaced));
            spaced = after_gap;
            row_width = 0;
        }
        if word_width <= limit(&rows) {
            row_width = word_width;
            row = run;
            continue;
        }
        for span in run {
            for c in span.content.chars() {
                let w = char_width(c);
                if row_width + w > limit(&rows) && row_width > 0 {
                    rows.push((std::mem::take(&mut row), spaced));
                    spaced = false;
                    row_width = 0;
                }
                match row.last_mut() {
                    Some(last) if last.style == span.style => last.content.to_mut().push(c),
                    _ => row.push(Span::styled(c.to_string(), span.style)),
                }
                row_width += w;
            }
        }
    }
    if !row.is_empty() || rows.is_empty() {
        rows.push((row, spaced));
    }
    rows
}

/// Cuts `text` into pieces of at most `width` columns.
pub(in crate::tui) fn split_width(text: &str, width: usize) -> Vec<String> {
    let mut rows = vec![String::new()];
    let mut row_width = 0;
    for c in text.chars() {
        let w = char_width(c);
        if row_width + w > width && row_width > 0 {
            rows.push(String::new());
            row_width = 0;
        }
        rows.last_mut().unwrap().push(c);
        row_width += w;
    }
    rows
}

/// Cuts `text` to `width` columns, with an ellipsis if it does not fit.
pub(in crate::tui) fn truncate(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = char_width(c);
        if used + w + 1 > width {
            break;
        }
        out.push(c);
        used += w;
    }
    if width > 0 {
        out.push('…');
    }
    out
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
/// character, so that the cursor (a position in `chars`) has a place in the rows: a
/// space past the end hangs off its row, which keeps words aligned, and after a full
/// row the cursor starts a new one.
pub(in crate::tui) fn input_rows(
    chars: &[char],
    start: usize,
    cursor: usize,
    width: usize,
) -> InputRows {
    let mut rows = vec![String::new()];
    let mut column = start;
    let mut cursor_at = (0, start);
    for (i, &c) in chars.iter().enumerate() {
        if c == '\n' {
            // A hard break: the line break itself is never part of a row.
            if i == cursor {
                cursor_at = (rows.len() - 1, column.min(width.saturating_sub(1)));
            }
            rows.push(String::new());
            column = 0;
            continue;
        }
        let w = char_width(c);
        let starts_word = !c.is_whitespace() && (i == 0 || chars[i - 1].is_whitespace());
        let word: usize = chars[i..]
            .iter()
            .take_while(|c| starts_word && !c.is_whitespace())
            .copied()
            .map(char_width)
            .sum();
        let word_moves = starts_word && word <= width && column + word > width;
        if column > 0 && (word_moves || (column + w > width && !c.is_whitespace())) {
            rows.push(String::new());
            column = 0;
        }
        if i == cursor {
            cursor_at = (rows.len() - 1, column);
        }
        rows.last_mut().unwrap().push(c);
        column += w;
    }
    if cursor >= chars.len() {
        if column >= width {
            rows.push(String::new());
            column = 0;
        }
        cursor_at = (rows.len() - 1, column);
    }
    InputRows {
        rows,
        cursor_row: cursor_at.0,
        cursor_column: cursor_at.1,
    }
}

#[cfg(test)]
mod tests {
    use ratatui::style::{Modifier, Style};

    use super::*;

    #[test]
    fn wrap_count_counts_the_rows_of_wrap() {
        // Words of every kind: wide, zero-width, combining, an emoji that a variation
        // selector widens, and long enough to be cut.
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
            "x☺",
            "\u{fe0f}",
            " ",
            " ",
            "  ",
            "\t",
            "\u{3000}",
        ];
        // A fixed sequence, so that every run tries the same texts.
        let mut seed: u64 = 0x5eed;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) as usize % n
        };
        for _ in 0..3_000 {
            let text: String = (0..next(14)).map(|_| PIECES[next(PIECES.len())]).collect();
            for width in 0..=14 {
                assert_eq!(
                    wrap_count(&text, width),
                    wrap(&text, width).len(),
                    "{text:?} in {width} columns: {:?}",
                    wrap(&text, width)
                );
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

    #[test]
    fn split_width_cuts_by_columns() {
        assert_eq!(split_width("", 3), [""]);
        assert_eq!(split_width("abcdefg", 3), ["abc", "def", "g"]);
        assert_eq!(split_width("日本語", 3), ["日", "本", "語"]);
    }

    fn layout(text: &str, start: usize, cursor: usize, width: usize) -> InputRows {
        let chars: Vec<char> = text.chars().collect();
        input_rows(&chars, start, cursor, width)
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
        let at = layout("日本語", 0, 2, 4);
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
        let at = layout("日\n日本語", 0, 6, 4);
        assert_eq!(at.rows, ["日", "日本", "語"]);
        assert_eq!((at.cursor_row, at.cursor_column), (2, 2));
        // The first row's start only counts before the first break.
        assert_eq!(layout("a\nbcdef", 6, 7, 8).rows, ["a", "bcdef"]);
    }

    #[test]
    fn truncate_adds_an_ellipsis_only_when_needed() {
        assert_eq!(truncate("short", 10), "short");
        assert_eq!(truncate("a longer name", 6), "a lon…");
        assert_eq!(truncate("日本語です", 6), "日本…");
        assert_eq!(truncate("abc", 0), "");
    }
}
