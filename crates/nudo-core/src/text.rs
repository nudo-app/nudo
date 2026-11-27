//! Control characters in user text: which ones the store refuses, and how clients show
//! the ones stored before that rule (ADR 0028 in `docs/adr/`).
//!
//! - **Task titles and project names** are one-line labels. They refuse every `Cc`
//!   character ([`char::is_control`]: C0, `DEL` and C1, so line breaks and tabs too) and the
//!   bidi embedding, override and isolate controls ([`is_bidi_control`]), which make the
//!   text on screen differ from the stored one. The bidi marks (LRM, RLM, ALM) stay
//!   allowed: they cannot reorder text around them.
//! - **Notes and comments** are free text. They refuse `Cc` except line breaks and tabs. Before checking,
//!   the store rewrites `\r\n` and a lone `\r` as `\n` ([`normalize_line_breaks`]), so text copied with CRLF line ends
//!   still goes in. Bidi controls stay allowed there, for right-to-left writing.
//! - **Clients escape** what these rules refuse when they print text for a person, as
//!   `\u{1b}` (like [`char::escape_unicode`]), field by field. So rows stored before the rules
//!   cannot send terminal sequences. `--json` prints the stored text: JSON escapes control
//!   characters itself.

use std::borrow::Cow;
use std::fmt::Write;

/// The bidi embedding, override and isolate controls: U+202A–U+202E and U+2066–U+2069.
pub fn is_bidi_control(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Whether a task title or a project name may not contain `c`.
pub fn forbidden_in_line(c: char) -> bool {
    c.is_control() || is_bidi_control(c)
}

/// Whether task notes may not contain `c`: a control character other than `\n` and `\t`.
pub fn forbidden_in_notes(c: char) -> bool {
    c.is_control() && c != '\n' && c != '\t'
}

/// `text` with `\r\n` and a lone `\r` rewritten as `\n` (ADR 0028, point 2). Borrowed when
/// there is no `\r`.
pub fn normalize_line_breaks(text: &str) -> Cow<'_, str> {
    if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

/// `text` with every character that [`forbidden_in_line`] refuses written as `\u{…}`, for
/// a title, a project name or any other one-line text printed for a person.
pub fn escape_line(text: &str) -> Cow<'_, str> {
    escape(text, forbidden_in_line)
}

/// `text` with every character that [`forbidden_in_notes`] refuses written as `\u{…}`:
/// line breaks and tabs stay.
pub fn escape_notes(text: &str) -> Cow<'_, str> {
    escape(text, forbidden_in_notes)
}

/// `text` with each character that `forbidden` refuses as `\u{<lowercase hex>}`. Borrowed
/// when there is none. The escapes are printable ASCII, so escaping twice changes nothing.
fn escape(text: &str, forbidden: fn(char) -> bool) -> Cow<'_, str> {
    if !text.chars().any(forbidden) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 8);
    for c in text.chars() {
        if forbidden(c) {
            write!(out, "\\u{{{:x}}}", u32::from(c)).expect("writing to a String never fails");
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_without_carriage_returns_is_borrowed() {
        assert!(matches!(
            normalize_line_breaks("a\nb"),
            Cow::Borrowed("a\nb")
        ));
    }

    #[test]
    fn crlf_and_lone_cr_become_line_feeds() {
        assert_eq!(normalize_line_breaks("a\r\nb\rc"), "a\nb\nc");
    }

    #[test]
    fn lines_refuse_c0_del_c1_and_bidi_controls() {
        for c in [
            '\0', '\u{7}', '\t', '\n', '\r', '\u{1b}', '\u{7f}', '\u{80}', '\u{85}', '\u{9f}',
            '\u{202a}', '\u{202e}', '\u{2066}', '\u{2069}',
        ] {
            assert!(forbidden_in_line(c), "{c:?}");
        }
        for c in [
            'a', ' ', 'ñ', '項', '🦀', '\u{200e}', '\u{200f}', '\u{61c}', '\u{a0}',
        ] {
            assert!(!forbidden_in_line(c), "{c:?}");
        }
    }

    #[test]
    fn notes_keep_line_breaks_tabs_and_bidi_controls() {
        for c in ['\n', '\t', '\u{202e}', '\u{2066}', 'a'] {
            assert!(!forbidden_in_notes(c), "{c:?}");
        }
        for c in ['\0', '\r', '\u{1b}', '\u{7f}', '\u{85}'] {
            assert!(forbidden_in_notes(c), "{c:?}");
        }
    }

    #[test]
    fn escaping_writes_each_forbidden_character_as_its_code_point() {
        let title = "x\u{1b}]0;pwned\u{7}y\u{1b}[2Jz\u{1b}[31mfake\u{202e}";
        let escaped = escape_line(title);
        assert_eq!(
            escaped,
            "x\\u{1b}]0;pwned\\u{7}y\\u{1b}[2Jz\\u{1b}[31mfake\\u{202e}"
        );
        assert!(!escaped.chars().any(forbidden_in_line));
        // Already escaped text is printable, so it stays as it is.
        assert_eq!(escape_line(&escaped), escaped);

        assert_eq!(escape_notes("a\n\tb\u{1b}c\r"), "a\n\tb\\u{1b}c\\u{d}");
        assert_eq!(escape_line("a\nb"), "a\\u{a}b");
    }

    #[test]
    fn clean_text_is_borrowed() {
        assert!(matches!(escape_line("plain 項 🦀"), Cow::Borrowed(_)));
        assert!(matches!(
            escape_notes("two\nlines\tand tabs"),
            Cow::Borrowed(_)
        ));
        assert!(matches!(escape_line(""), Cow::Borrowed(_)));
    }
}
