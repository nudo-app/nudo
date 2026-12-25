//! What replies and questions (ADR 0103) add to a comment of the detail: the header line of
//! a reply, which names the comment it answers and is not indented, and, after the body of a
//! question, the buttons of its options (`[1 Yes] [2 No]`) or, when it has none or it is no
//! longer open, what became of it. An open question's buttons answer it when clicked; once
//! answered, the option that was chosen (the first answer whose text is an option) stays
//! lit and the others are dimmed; a withdrawn question says so, in grey.

use nudo_core::model::{Comment, CommentKind, Task};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::frame_map::DetailButton;
use crate::tui::shared::text::{truncate, wrap};
use crate::tui::shared::theme::Theme;

/// A button: what it does, its line among the question's, the columns between its end and
/// the right edge, and the columns it takes.
pub(super) type ButtonAt = (DetailButton, usize, usize, usize);

/// The lines a question adds under its body, and where its buttons are on them.
pub(super) struct QuestionRows {
    pub lines: Vec<Line<'static>>,
    pub buttons: Vec<ButtonAt>,
}

/// The notice under the title of a task with open questions, in the warning colour: how
/// many wait for an answer. `None` when none does.
pub(super) fn notice(task: &Task, theme: Theme) -> Option<Line<'static>> {
    let count = task.open_questions().len();
    (count > 0).then(|| {
        let text = fl!("cli-open-questions", count = count);
        Line::styled(text, Style::new().fg(theme.warning()))
    })
}

/// The line under the byline of a reply: the comment it answers, as `nudo comment ls` names
/// it, dim and cut to `width`. `None` for a comment that replies to nothing.
pub(super) fn reply_header(
    comment: &Comment,
    task: &Task,
    width: usize,
    theme: Theme,
) -> Option<Line<'static>> {
    let to = comment.reply_to.as_ref()?;
    let text = crate::output::comments::reply_line(&task.comments, to);
    Some(Line::styled(truncate(&text, width), theme.dim()))
}

/// The option of the answered question `comment` that was chosen: the first answer, in the
/// order of the task's comments, whose text is one of its options.
pub(super) fn chosen_option(comment: &Comment, task: &Task) -> Option<usize> {
    comment.answers(task).find_map(|answer| {
        let body = answer.body_md.trim();
        comment.options.iter().position(|o| o.trim() == body)
    })
}

/// Whether `comment` is a question that waits for an answer.
pub(super) fn is_open(comment: &Comment, task: &Task) -> bool {
    task.open_questions().iter().any(|c| c.id == comment.id)
}

/// The lines under the body of `comment`, `width` columns wide, with the option `picked`
/// for it, if any: nothing for a note.
pub(super) fn question_rows(
    comment: &Comment,
    task: &Task,
    (width, picked): (usize, Option<usize>),
    theme: Theme,
) -> QuestionRows {
    let mut rows = QuestionRows {
        lines: Vec::new(),
        buttons: Vec::new(),
    };
    if comment.kind != CommentKind::Question {
        return rows;
    }
    let open = is_open(comment, task);
    let answered = comment.answers(task).next().is_some();
    // A blank line sets what the question adds off its text.
    rows.lines.push(Line::default());
    if comment.withdrawn_at.is_some() {
        rows.lines
            .push(Line::styled(fl!("tui-question-withdrawn"), theme.dim()));
    } else if comment.options.is_empty() {
        let (text, style) = if answered {
            (fl!("tui-question-answered"), theme.dim())
        } else {
            (fl!("cli-question-open"), Style::new().fg(theme.warning()))
        };
        rows.lines.push(Line::styled(text, style));
    } else {
        buttons(comment, task, (open, width, theme), picked, &mut rows);
    }
    rows
}

/// The buttons of the options of `comment`, one under another, wrapped onto lines `width`
/// columns wide, added to `rows`; `state` is whether it is open, that width and the theme.
/// Each is a box, its number (the key that answers it) and its text, with no line between them.
/// While the question waits, the box is in the brightest text and the text in the plain one,
/// and the picked option has `[X]` and its text in the brightest text. Once answered, the
/// chosen one stays that way and the others are dim. A text too long for a line goes on over
/// the next ones, under it. Only an open question's buttons can be clicked, on any of their
/// lines.
fn buttons(
    comment: &Comment,
    task: &Task,
    state: (bool, usize, Theme),
    picked: Option<usize>,
    rows: &mut QuestionRows,
) {
    let (open, width, theme) = state;
    let chosen = if open {
        picked
    } else {
        chosen_option(comment, task)
    };
    for (i, option) in comment.options.iter().enumerate() {
        let look = OptionLook::of(chosen == Some(i), open, theme);
        for line in option_lines(i, option, width, look) {
            let w = line.width();
            rows.lines.push(line);
            if open {
                let kind = DetailButton::Answer {
                    question: comment.id,
                    option: u8::try_from(i).unwrap_or(u8::MAX),
                };
                rows.buttons
                    .push((kind, rows.lines.len() - 1, width.saturating_sub(w), w));
            }
        }
    }
    if open && chosen.is_some() {
        send_button(comment, width, theme, rows);
    }
}

/// How an option is drawn: its box (`[X]` when `picked`) and the styles of the box, the
/// number and the text.
#[derive(Clone, Copy)]
struct OptionLook {
    picked: bool,
    boxed: Style,
    number: Style,
    text: Style,
}

impl OptionLook {
    /// The look of an option `picked` or not, of a question `open` or answered.
    fn of(picked: bool, open: bool, theme: Theme) -> Self {
        let bright = Style::new().fg(theme.bright_text());
        let text = match (picked, open) {
            (true, _) => bright,
            (false, true) => Style::new(),
            (false, false) => theme.dim(),
        };
        Self {
            picked,
            boxed: if open { bright } else { text },
            number: if picked { text } else { theme.dim() },
            text,
        }
    }
}

/// The lines of option `i`, `[ ] n text`, in `width` columns: its text wrapped between
/// words, the lines after the first under it.
fn option_lines(i: usize, option: &str, width: usize, look: OptionLook) -> Vec<Line<'static>> {
    let head = if look.picked { "[X] " } else { "[ ] " };
    let number = format!("{} ", i + 1);
    let indent = head.width() + number.width();
    let shown: String = option.chars().filter(|c| !c.is_control()).collect();
    let text_rows = if width > indent + 1 {
        wrap(shown.trim(), width - indent)
    } else {
        vec![truncate(shown.trim(), width.saturating_sub(indent))]
    };
    let mut lines = Vec::with_capacity(text_rows.len());
    for (n, text) in text_rows.into_iter().enumerate() {
        let lead = if n == 0 {
            vec![
                Span::styled(head, look.boxed),
                Span::styled(number.clone(), look.number),
            ]
        } else {
            vec![Span::raw(" ".repeat(indent))]
        };
        let mut spans = lead;
        spans.push(Span::styled(text, look.text));
        lines.push(Line::from(spans));
    }
    lines
}

/// The button that sends the picked option, under the options after a blank line.
fn send_button(comment: &Comment, width: usize, theme: Theme, rows: &mut QuestionRows) {
    let label = truncate(&format!(" {} ", fl!("tui-question-send")), width);
    let w = label.width();
    rows.lines.push(Line::default());
    rows.lines.push(Line::from(Span::styled(
        label,
        theme.selection().fg(theme.accent()),
    )));
    let line = rows.lines.len() - 1;
    rows.buttons.push((
        DetailButton::SendAnswer(comment.id),
        line,
        width.saturating_sub(w),
        w,
    ));
}

#[cfg(test)]
mod tests {
    use nudo_core::model::{CommentId, TaskId};

    use super::*;
    use crate::tui::view::row_layout::testing::task;

    fn text(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    fn question(t: &mut Task, n: u128, options: &[&str]) -> CommentId {
        let id = CommentId::from_uuid(uuid::Uuid::from_u128(n));
        t.comments.push(Comment {
            id,
            task_id: t.id,
            body_md: "ship it?".into(),
            kind: CommentKind::Question,
            options: options.iter().map(|o| (*o).to_string()).collect(),
            created_at: t.created_at,
            ..Comment::default()
        });
        id
    }

    fn answer(t: &mut Task, n: u128, to: CommentId, body: &str) {
        t.comments.push(Comment {
            id: CommentId::from_uuid(uuid::Uuid::from_u128(n)),
            task_id: TaskId::default(),
            body_md: body.into(),
            reply_to: Some(to),
            created_at: t.created_at,
            ..Comment::default()
        });
    }

    fn answer_button(question: CommentId, option: u8) -> DetailButton {
        DetailButton::Answer { question, option }
    }

    #[test]
    fn an_open_question_shows_a_box_per_option_one_under_another() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["Yes", "No"]);
        let rows = question_rows(&t.comments[0], &t, (40, None), Theme::default());
        let lines: Vec<_> = rows.lines.iter().map(text).collect();
        assert_eq!(lines, ["", "[ ] 1 Yes", "[ ] 2 No"]);
        assert_eq!(
            rows.buttons,
            [
                (answer_button(q, 0), 1, 40 - 9, 9),
                (answer_button(q, 1), 2, 40 - 8, 8)
            ]
        );
    }

    #[test]
    fn the_box_is_bright_and_the_text_plain_until_one_is_picked() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["Yes", "No"]);
        let theme = Theme::default();
        let bright = Style::new().fg(theme.bright_text());
        let rows = question_rows(&t.comments[0], &t, (40, None), theme);
        let spans = &rows.lines[1].spans;
        assert_eq!((spans[0].style, spans[2].style), (bright, Style::new()));
        let rows = question_rows(&t.comments[0], &t, (40, Some(1)), theme);
        let lines: Vec<_> = rows.lines.iter().map(text).collect();
        assert_eq!(lines[1..3], ["[ ] 1 Yes", "[X] 2 No"]);
        assert!(rows.lines[2].spans.iter().all(|s| s.style == bright));
        assert_eq!(lines[4].trim(), "Send");
        let send = rows.buttons.last().unwrap();
        assert_eq!((send.0, send.1), (DetailButton::SendAnswer(q), 4));
    }

    #[test]
    fn a_long_option_goes_on_under_its_text_and_every_line_is_its_button() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["one two three four"]);
        let rows = question_rows(&t.comments[0], &t, (14, None), Theme::default());
        let lines: Vec<_> = rows.lines.iter().map(text).collect();
        assert_eq!(lines, ["", "[ ] 1 one two", "      three", "      four"]);
        let on: Vec<_> = rows.buttons.iter().map(|b| (b.0, b.1)).collect();
        assert_eq!(
            on,
            [
                (answer_button(q, 0), 1),
                (answer_button(q, 0), 2),
                (answer_button(q, 0), 3)
            ]
        );
    }

    #[test]
    fn the_option_after_a_long_one_starts_on_the_next_line() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["one two three", "No"]);
        let rows = question_rows(&t.comments[0], &t, (14, None), Theme::default());
        let lines: Vec<_> = rows.lines.iter().map(text).collect();
        assert_eq!(lines, ["", "[ ] 1 one two", "      three", "[ ] 2 No"]);
        let on: Vec<_> = rows.buttons.iter().map(|b| (b.0, b.1)).collect();
        assert_eq!(
            on,
            [
                (answer_button(q, 0), 1),
                (answer_button(q, 0), 2),
                (answer_button(q, 1), 3)
            ]
        );
    }

    #[test]
    fn an_answered_question_keeps_the_chosen_option_bright_and_dims_the_rest() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["Yes", "No"]);
        answer(&mut t, 2, q, " No ");
        answer(&mut t, 3, q, "Yes");
        assert_eq!(chosen_option(&t.comments[0], &t), Some(1));
        let theme = Theme::default();
        let rows = question_rows(&t.comments[0], &t, (40, Some(0)), theme);
        assert!(rows.buttons.is_empty(), "nothing to click once answered");
        let lines: Vec<_> = rows.lines.iter().map(text).collect();
        assert_eq!(lines, ["", "[ ] 1 Yes", "[X] 2 No"], "no send button");
        assert!(rows.lines[1].spans.iter().all(|s| s.style == theme.dim()));
        let bright = Style::new().fg(theme.bright_text());
        assert!(rows.lines[2].spans.iter().all(|s| s.style == bright));
    }

    #[test]
    fn a_free_reply_dims_every_option() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["Yes", "No"]);
        answer(&mut t, 2, q, "maybe");
        assert_eq!(chosen_option(&t.comments[0], &t), None);
        let rows = question_rows(&t.comments[0], &t, (40, None), Theme::default());
        assert!(
            (rows.lines.iter().flat_map(|l| l.spans.iter()))
                .all(|s| s.style == Theme::default().dim() || s.content.trim().is_empty())
        );
    }

    #[test]
    fn a_question_without_options_says_where_it_stands() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &[]);
        let rows = question_rows(&t.comments[0], &t, (40, None), Theme::default());
        assert_eq!(text(&rows.lines[0]), "", "a blank line after the text");
        assert_eq!(text(&rows.lines[1]), fl!("cli-question-open"));
        assert_eq!(rows.buttons.len(), 0);
        answer(&mut t, 2, q, "yes");
        let rows = question_rows(&t.comments[0], &t, (40, None), Theme::default());
        assert_eq!(text(&rows.lines[1]), "answered");
    }

    #[test]
    fn a_withdrawn_question_says_so_and_has_no_buttons() {
        let mut t = task(1, "t", None);
        question(&mut t, 1, &["Yes"]);
        t.comments[0].withdrawn_at = Some(t.created_at);
        let theme = Theme::default();
        let rows = question_rows(&t.comments[0], &t, (40, None), theme);
        assert_eq!(rows.lines.len(), 2);
        assert_eq!(text(&rows.lines[1]), "withdrawn");
        assert_eq!(rows.lines[1].style, theme.dim());
        assert_eq!(rows.buttons.len(), 0);
        assert!(!is_open(&t.comments[0], &t));
    }

    #[test]
    fn a_note_adds_nothing() {
        let mut t = task(1, "t", None);
        question(&mut t, 1, &[]);
        t.comments[0].kind = CommentKind::Note;
        let rows = question_rows(&t.comments[0], &t, (40, None), Theme::default());
        assert_eq!(rows.lines.len() + rows.buttons.len(), 0);
    }

    #[test]
    fn a_reply_names_the_comment_it_answers_and_is_cut_to_the_width() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["Yes"]);
        answer(&mut t, 2, q, "Yes");
        let line = reply_header(&t.comments[1], &t, 80, Theme::default()).unwrap();
        assert!(text(&line).starts_with("↳ to #"), "{}", text(&line));
        assert!(text(&line).contains("«ship it?»"));
        let narrow = reply_header(&t.comments[1], &t, 12, Theme::default()).unwrap();
        assert!(narrow.width() <= 12);
        assert!(reply_header(&t.comments[0], &t, 80, Theme::default()).is_none());
    }
}
