//! Laying out text in terminal columns: wrapping and truncating.

use ratatui::text::Span;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Columns `c` takes in a terminal.
pub(super) fn char_width(c: char) -> usize {
    UnicodeWidthChar::width(c).unwrap_or(0)
}

/// Splits text into lines of at most `width` columns, breaking between words; a word
/// longer than a line is split where it overflows.
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    wrap_spans(vec![Span::raw(words)], width)
        .into_iter()
        .map(|row| row.iter().map(|span| span.content.as_ref()).collect())
        .collect()
}

/// Splits styled text into rows of at most `width` columns, breaking between words;
/// a word longer than a row is cut.
pub(super) fn wrap_spans(spans: Vec<Span<'static>>, width: usize) -> Vec<Vec<Span<'static>>> {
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

    let run_width = |run: &[Span]| run.iter().map(|s| s.width()).sum::<usize>();
    let mut rows = Vec::new();
    let mut row: Vec<Span<'static>> = Vec::new();
    let mut row_width = 0;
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
        if row_width + gap_width + word_width <= width {
            row_width += gap_width + word_width;
            row.append(&mut gap);
            row.extend(run);
            continue;
        }
        gap.clear();
        if !row.is_empty() {
            rows.push(std::mem::take(&mut row));
            row_width = 0;
        }
        if word_width <= width {
            row_width = word_width;
            row = run;
            continue;
        }
        for span in run {
            for c in span.content.chars() {
                let w = char_width(c);
                if row_width + w > width && row_width > 0 {
                    rows.push(std::mem::take(&mut row));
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
        rows.push(row);
    }
    rows
}

/// Cuts `text` into pieces of at most `width` columns.
pub(super) fn split_width(text: &str, width: usize) -> Vec<String> {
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
pub(super) fn truncate(text: &str, width: usize) -> String {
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

#[cfg(test)]
mod tests {
    use ratatui::style::{Modifier, Style};

    use super::*;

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

    #[test]
    fn split_width_cuts_by_columns() {
        assert_eq!(split_width("", 3), [""]);
        assert_eq!(split_width("abcdefg", 3), ["abc", "def", "g"]);
        assert_eq!(split_width("日本語", 3), ["日", "本", "語"]);
    }

    #[test]
    fn truncate_adds_an_ellipsis_only_when_needed() {
        assert_eq!(truncate("short", 10), "short");
        assert_eq!(truncate("a longer name", 6), "a lon…");
        assert_eq!(truncate("日本語です", 6), "日本…");
        assert_eq!(truncate("abc", 0), "");
    }
}
