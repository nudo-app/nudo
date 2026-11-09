//! The `@date` that can end the text typed to add a task: `buy milk @tomorrow` adds `buy
//! milk`, due tomorrow. The add input counts its title without it (see
//! [`crate::tui::components::text_input::Count`]), and `App` splits it off on Enter.

use chrono::NaiveDate;

/// Byte offset of the trailing `@date` word in the text typed to add a task. Only a
/// last word that starts with `@` and has something after it counts; anything else,
/// including a lone `@` or an `@` inside a word like `a@b.com`, belongs to the title.
pub(in crate::tui) fn due_suffix_start(text: &str) -> Option<usize> {
    at_word_start(text).filter(|&start| text.trim_end().len() > start + 1)
}

/// Byte offset of the last word if it starts with `@`, a lone `@` included.
pub(in crate::tui) fn at_word_start(text: &str) -> Option<usize> {
    let text = text.trim_end();
    let start = text
        .char_indices()
        .rfind(|(_, c)| c.is_whitespace())
        .map_or(0, |(i, c)| i + c.len_utf8());
    text[start..].starts_with('@').then_some(start)
}

/// Splits a trailing `@date` word (see `due_suffix_start`) off the text typed to add a
/// task.
pub(in crate::tui) fn split_due(
    text: &str,
    today: NaiveDate,
) -> nudo_core::Result<(String, Option<NaiveDate>)> {
    let text = text.trim();
    match due_suffix_start(text) {
        Some(start) => {
            let due = nudo_core::due::parse_due(&text[start + 1..], today)?;
            Ok((text[..start].trim().to_string(), Some(due)))
        }
        None => Ok((text.to_string(), None)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn a_trailing_at_word_starts_the_date() {
        assert_eq!(due_suffix_start("buy milk @tomorrow"), Some(9));
        assert_eq!(at_word_start("buy milk @tomorrow"), Some(9));
        // Spaces after it do not hide it.
        assert_eq!(due_suffix_start("buy milk @fri  "), Some(9));
        assert_eq!(due_suffix_start("@fri"), Some(0));
        // After a multibyte char, the offset is in bytes.
        assert_eq!(due_suffix_start("ñu @fri"), Some(4));
    }

    #[test]
    fn a_lone_at_is_a_word_but_not_a_date() {
        assert_eq!(at_word_start("buy milk @"), Some(9));
        assert_eq!(at_word_start("buy milk @ "), Some(9));
        assert_eq!(due_suffix_start("buy milk @"), None);
        assert_eq!(due_suffix_start("@"), None);
    }

    #[test]
    fn an_at_inside_a_word_or_before_the_end_belongs_to_the_title() {
        assert_eq!(at_word_start("mail a@b.com"), None);
        assert_eq!(due_suffix_start("mail a@b.com"), None);
        assert_eq!(due_suffix_start("ask @ana about it"), None);
        assert_eq!(at_word_start(""), None);
        assert_eq!(due_suffix_start("   "), None);
    }

    #[test]
    fn split_due_takes_the_date_off_the_title() {
        let today = day("2026-10-19");
        assert_eq!(
            split_due("  buy milk   @2026-10-24 ", today).unwrap(),
            ("buy milk".to_string(), Some(day("2026-10-24")))
        );
        assert_eq!(
            split_due("buy milk @tomorrow", today).unwrap(),
            ("buy milk".to_string(), Some(day("2026-10-20")))
        );
    }

    #[test]
    fn split_due_keeps_a_title_without_a_date_whole() {
        let today = day("2026-10-19");
        assert_eq!(
            split_due(" mail a@b.com ", today).unwrap(),
            ("mail a@b.com".to_string(), None)
        );
        assert_eq!(
            split_due("buy milk @", today).unwrap(),
            ("buy milk @".to_string(), None)
        );
    }

    #[test]
    fn split_due_of_only_a_date_leaves_an_empty_title() {
        let today = day("2026-10-19");
        assert_eq!(
            split_due("@today", today).unwrap(),
            (String::new(), Some(today))
        );
    }

    #[test]
    fn split_due_refuses_a_date_it_cannot_read() {
        assert!(split_due("buy milk @someday", day("2026-10-19")).is_err());
    }
}
