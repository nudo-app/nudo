//! The `/text` of a search being typed, which the header and the sidebar draw alike: the
//! text in the warning colour, a faint word while it is empty, and the part of it around
//! the cursor when it does not fit.

use ratatui::style::Style;
use ratatui::text::Span;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::tui::shared::theme::Theme;

/// A search drawn: its text with the `/` before it, the cursor's column within that text and
/// the faint word that says what it is for.
pub(super) struct SearchField {
    pub text: Span<'static>,
    /// Where the cursor is within `text`, when the search is being typed.
    pub caret: Option<usize>,
    /// Shown after `text` while it is typed and empty.
    pub hint: Option<Span<'static>>,
}

/// The search for `text`, with its cursor at byte `cursor` while it is typed. With a `room`,
/// the columns of its line, a text wider than it shows only the part around the cursor (see
/// [`window`]); `trailing` columns of that room go to what the caller adds after it.
pub(super) fn search_field(
    text: &str,
    cursor: Option<usize>,
    room: Option<usize>,
    trailing: usize,
    hint: &str,
    theme: Theme,
) -> SearchField {
    // The `/` before it, and what follows it.
    let around = 1 + trailing;
    let cursor = cursor.map(|at| at.min(text.len()));
    let (shown, caret) = match room {
        Some(room) => window(text, cursor.unwrap_or(0), room.saturating_sub(around)),
        None => {
            let at = cursor.unwrap_or(0);
            (text.to_string(), text.get(..at).unwrap_or(text).width())
        }
    };
    SearchField {
        text: Span::styled(format!("/{shown}"), Style::new().fg(theme.warning())),
        caret: cursor.map(|_| 1 + caret),
        // Empty while it is typed, a faint word says what it is for; it is not text.
        hint: (cursor.is_some() && text.is_empty())
            .then(|| Span::styled(hint.to_string(), theme.dim())),
    }
}

/// The part of `text` that fits `room` columns with the cursor, at byte `at`, in it, and
/// the cursor's column within that part. All of it when it fits with a column for a cursor
/// at its end; else a `…` stands for each cut side, and the part keeps as much as fits
/// before the cursor and then after it.
fn window(text: &str, at: usize, room: usize) -> (String, usize) {
    let (before, after) = text.split_at(at);
    if text.width() < room {
        return (text.to_string(), before.width());
    }
    let before: Vec<char> = before.chars().collect();
    let after: Vec<char> = after.chars().collect();
    let char_width = |c: char| c.width().unwrap_or(0);
    // The cell under the cursor: its character's, or a blank one after the text.
    let (mut start, mut end) = (before.len(), usize::from(!after.is_empty()));
    let mut used = after.first().map_or(1, |&c| char_width(c));
    let cuts = |start: usize, end: usize| usize::from(start > 0) + usize::from(end < after.len());
    while start > 0 {
        let w = char_width(before[start - 1]);
        if used + w + cuts(start - 1, end) > room {
            break;
        }
        used += w;
        start -= 1;
    }
    while end < after.len() {
        let w = char_width(after[end]);
        if used + w + cuts(start, end + 1) > room {
            break;
        }
        used += w;
        end += 1;
    }
    let mut shown = String::new();
    if start > 0 {
        shown.push('…');
    }
    shown.extend(&before[start..]);
    let caret = shown.width();
    shown.extend(&after[..end]);
    if end < after.len() {
        shown.push('…');
    }
    (shown, caret)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_fits_is_shown_whole() {
        assert_eq!(window("abc", 3, 5), ("abc".to_string(), 3));
        assert_eq!(window("abc", 1, 5), ("abc".to_string(), 1));
    }

    #[test]
    fn a_wider_text_keeps_the_part_around_the_cursor() {
        let (shown, caret) = window("abcdefghij", 5, 6);
        assert!(shown.starts_with('…') && shown.ends_with('…'), "{shown}");
        assert!(shown.width() <= 6, "{shown}");
        assert_eq!(shown.chars().take(caret).count(), caret);
    }

    #[test]
    fn the_faint_word_shows_only_while_it_is_typed_and_empty() {
        let theme = Theme::default();
        let typed = search_field("", Some(0), None, 0, "find", theme);
        assert_eq!(typed.text.content, "/");
        assert_eq!(typed.caret, Some(1));
        assert_eq!(
            typed.hint.map(|h| h.content.to_string()),
            Some("find".into())
        );
        let shown = search_field("", None, None, 0, "find", theme);
        assert!(shown.caret.is_none() && shown.hint.is_none());
        let text = search_field("ab", Some(1), None, 0, "find", theme);
        assert_eq!((text.text.content.as_ref(), text.caret), ("/ab", Some(2)));
        assert!(text.hint.is_none());
    }
}
