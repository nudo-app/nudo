//! A yes/no question in the footer about a subject, such as the task or project to delete:
//! the message, the subject in it, and the action that `y` answers with. It knows nothing
//! of `App` or of what is asked; the caller builds the message and the action, and does
//! the action once it comes back.

use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::Outcome;
use crate::tui::shared::text::{margined, truncate, truncate_start, wrap_spans};
use crate::tui::shared::theme::Theme;

/// Where the subject goes in the message. A private-use character that no subject has, so
/// that a translation can put the subject anywhere and the message is split there.
const SUBJECT: &str = "\u{E000}";

/// A question about `subject` that does `on_yes` when answered with `y`.
#[derive(Debug, Clone, PartialEq)]
pub struct Confirm<A> {
    subject: String,
    /// The message before the subject.
    before: String,
    /// The message after the subject.
    after: String,
    on_yes: A,
    /// Whether a subject that does not fit loses its start rather than its end.
    keeps_end: bool,
}

impl<A: Clone> Confirm<A> {
    /// Asks `message` about `subject`. `message` builds the question around the text it is
    /// given, which stands for the subject: the subject is drawn there, bold and in
    /// quotes. A message that leaves it out gets the subject at its end.
    pub fn new(subject: String, message: impl FnOnce(&str) -> String, on_yes: A) -> Self {
        let message = message(SUBJECT);
        let (before, after) = message.split_once(SUBJECT).unwrap_or((&message, ""));
        Self {
            before: before.to_string(),
            after: after.to_string(),
            subject,
            on_yes,
            keeps_end: false,
        }
    }

    /// Asks `message`, which is about nothing in particular, so it has no subject.
    pub fn plain(message: String, on_yes: A) -> Self {
        Self {
            subject: String::new(),
            before: message,
            after: String::new(),
            on_yes,
            keeps_end: false,
        }
    }

    /// Shortens a subject that does not fit at its start, for one whose end matters most,
    /// as that of a path.
    pub fn keeping_end(mut self) -> Self {
        self.keeps_end = true;
        self
    }

    /// The action the question does on yes.
    #[cfg(test)]
    pub fn on_yes(&self) -> &A {
        &self.on_yes
    }

    /// `y` or `Y` submits the action, `n` and Esc cancel, and every other key is consumed,
    /// so the question waits for an answer.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<A> {
        if is_yes(key) {
            return Outcome::Submit(self.on_yes.clone());
        }
        match key.code {
            KeyCode::Char('n') | KeyCode::Esc => Outcome::Cancel,
            _ => Outcome::Consumed,
        }
    }

    /// The question, wrapped at `width` columns, each row after a one-column margin. A
    /// subject too long for `max_rows` is shortened, so that the end of the message, which
    /// says how to answer, stays in view.
    pub fn lines(&self, width: usize, max_rows: usize, theme: Theme) -> Vec<Line<'static>> {
        let red = Style::new().fg(theme.danger());
        let question = |subject: String| {
            let spans = if self.subject.is_empty() {
                vec![Span::styled(self.before.clone(), red)]
            } else {
                vec![
                    Span::styled(self.before.clone(), red),
                    Span::styled(format!("“{subject}”"), Style::new().bold()),
                    Span::styled(self.after.clone(), red),
                ]
            };
            wrap_spans(spans, width)
        };
        let mut rows = question(self.subject.clone());
        let mut room = self.subject.width().min(width * max_rows);
        while rows.len() > max_rows && room > 0 {
            room -= 1;
            let cut = if self.keeps_end {
                truncate_start
            } else {
                truncate
            };
            rows = question(cut(&self.subject, room));
        }
        // Too narrow even without the subject: the end is what says how to answer.
        let hidden = rows.len().saturating_sub(max_rows);
        margined(rows.split_off(hidden))
    }
}

/// Whether `key` answers a question with yes.
pub fn is_yes(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char('y' | 'Y'))
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::KeyModifiers;

    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    /// The question to delete `name`, with the subject at the end of the first part.
    fn question(name: &str) -> Confirm<u8> {
        Confirm::new(
            name.to_string(),
            |name| format!("Delete project {name} and its 1 task (1 open)? y/n"),
            7,
        )
    }

    fn texts(lines: &[Line]) -> Vec<String> {
        lines.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_subject_can_lose_its_start_instead_of_its_end() {
        let confirm = question("/a/very/long/path/to/some/file.command").keeping_end();
        let text = texts(&confirm.lines(29, 3, Theme::default())).concat();
        assert!(text.contains("file.command”"), "{text}");
        assert!(text.contains('…'), "{text}");
    }

    #[test]
    fn y_submits_the_action_and_n_or_esc_cancel() {
        let mut confirm = question("nudo");
        for code in [KeyCode::Char('y'), KeyCode::Char('Y')] {
            assert_eq!(
                confirm.handle_key(key(code)),
                Outcome::Submit(7),
                "{code:?}"
            );
        }
        for code in [KeyCode::Char('n'), KeyCode::Esc] {
            assert_eq!(confirm.handle_key(key(code)), Outcome::Cancel, "{code:?}");
        }
    }

    #[test]
    fn other_keys_are_consumed_and_keep_the_question() {
        let mut confirm = question("nudo");
        let asked = confirm.clone();
        for code in [
            KeyCode::Char('x'),
            KeyCode::Char('j'),
            KeyCode::Char('N'),
            KeyCode::Delete,
            KeyCode::Enter,
        ] {
            assert_eq!(confirm.handle_key(key(code)), Outcome::Consumed, "{code:?}");
            assert_eq!(confirm, asked, "{code:?}");
        }
        assert_eq!(*confirm.on_yes(), 7);
    }

    #[test]
    fn only_y_is_yes() {
        assert!(is_yes(key(KeyCode::Char('y'))));
        assert!(is_yes(key(KeyCode::Char('Y'))));
        assert!(is_yes(KeyEvent::new(
            KeyCode::Char('y'),
            KeyModifiers::SHIFT
        )));
        for code in [
            KeyCode::Char('n'),
            KeyCode::Esc,
            KeyCode::Enter,
            KeyCode::Char('x'),
        ] {
            assert!(!is_yes(key(code)), "{code:?}");
        }
    }

    #[test]
    fn the_whole_subject_wraps_when_it_fits() {
        let confirm = question("Configure access to the API of X");
        assert_eq!(
            texts(&confirm.lines(29, 3, Theme::default())),
            [
                " Delete project “Configure",
                " access to the API of X” and",
                " its 1 task (1 open)? y/n",
            ]
        );
    }

    #[test]
    fn the_subject_is_bold_and_the_message_red() {
        let lines = question("nudo").lines(100, 3, Theme::default());
        assert_eq!(lines.len(), 1);
        let (margin, spans) = lines[0].spans.split_first().unwrap();
        assert_eq!(margin.content, " ");
        let style_of = |text: &str| {
            let span = spans.iter().find(|s| s.content.contains(text));
            span.unwrap_or_else(|| panic!("{text} in {spans:?}")).style
        };
        assert_eq!(style_of("“nudo”"), Style::new().bold());
        for word in ["Delete", "project", "and", "task", "y/n"] {
            assert_eq!(
                style_of(word),
                Style::new().fg(Theme::default().danger()),
                "{word}"
            );
        }
    }

    #[test]
    fn a_huge_subject_is_shortened_and_the_answer_stays_in_view() {
        let confirm = question(&"very long title ".repeat(50));
        let lines = texts(&confirm.lines(29, 5, Theme::default()));
        assert_eq!(lines.len(), 5);
        assert!(lines[0].starts_with(" Delete project “very"), "{lines:?}");
        assert!(lines.concat().contains('…'), "{lines:?}");
        assert!(lines[4].ends_with("y/n"), "{lines:?}");
    }

    #[test]
    fn too_narrow_even_without_the_subject_it_keeps_the_last_rows() {
        let confirm = question(&"very long title ".repeat(50));
        assert_eq!(
            texts(&confirm.lines(19, 1, Theme::default())),
            [" open)? y/n"]
        );
    }

    #[test]
    fn the_subject_goes_wherever_the_message_puts_it() {
        let at = |message: fn(&str) -> String| {
            let confirm = Confirm::new("x".to_string(), message, ());
            texts(&confirm.lines(100, 1, Theme::default())).concat()
        };
        assert_eq!(at(|name| format!("{name} goes? y/n")), " “x” goes? y/n");
        assert_eq!(at(|name| format!("Delete {name}? y/n")), " Delete “x”? y/n");
        assert_eq!(at(|name| format!("Delete it: {name}")), " Delete it: “x”");
        // A message without the subject gets it at its end.
        assert_eq!(at(|_| "Delete it? ".to_string()), " Delete it? “x”");
    }
}
