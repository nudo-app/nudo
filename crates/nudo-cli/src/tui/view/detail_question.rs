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
use crate::tui::shared::text::truncate;
use crate::tui::shared::theme::Theme;

/// Columns between two buttons.
const GAP: usize = 1;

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
    let text = crate::output_comments::reply_line(&task.comments, to);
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

/// The lines under the body of `comment`, `width` columns wide: nothing for a note.
pub(super) fn question_rows(
    comment: &Comment,
    task: &Task,
    width: usize,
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
        buttons(comment, task, (open, width, theme), &mut rows);
    }
    rows
}

/// The buttons of the options of `comment`, wrapped onto lines `width` columns wide, added
/// to `rows`; `state` is whether it is open, that width and the theme. Only an open
/// question's buttons can be clicked.
fn buttons(comment: &Comment, task: &Task, state: (bool, usize, Theme), rows: &mut QuestionRows) {
    let (open, width, theme) = state;
    let chosen = chosen_option(comment, task);
    let mut line: Vec<Span<'static>> = Vec::new();
    // The columns used on the current line.
    let mut used = 0;
    // The columns each button of the current line starts at.
    let mut spots: Vec<(usize, usize, usize)> = Vec::new();
    let mut flush = |line: &mut Vec<Span<'static>>, spots: &mut Vec<(usize, usize, usize)>| {
        rows.lines.push(Line::from(std::mem::take(line)));
        for (option, column, w) in spots.drain(..) {
            if open {
                let kind = DetailButton::Answer {
                    question: comment.id,
                    option: u8::try_from(option).unwrap_or(u8::MAX),
                };
                rows.buttons.push((
                    kind,
                    rows.lines.len() - 1,
                    width.saturating_sub(column + w),
                    w,
                ));
            }
        }
    };
    for (i, option) in comment.options.iter().enumerate() {
        let shown: String = option.chars().filter(|c| !c.is_control()).collect();
        let label = truncate(&format!("[{} {}]", i + 1, shown.trim()), width);
        let w = label.width();
        if used > 0 && used + GAP + w > width {
            flush(&mut line, &mut spots);
            used = 0;
        }
        if used > 0 {
            line.push(Span::raw(" ".repeat(GAP)));
            used += GAP;
        }
        let style = match chosen {
            _ if open => Style::new().fg(theme.accent()),
            Some(c) if c == i => theme.selection().fg(theme.accent()),
            _ => theme.dim(),
        };
        line.push(Span::styled(label, style));
        spots.push((i, used, w));
        used += w;
    }
    flush(&mut line, &mut spots);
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

    #[test]
    fn an_open_question_shows_a_button_per_option_that_can_be_clicked() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["Yes", "No"]);
        let rows = question_rows(&t.comments[0], &t, 40, Theme::default());
        assert_eq!(rows.lines.len(), 1);
        assert_eq!(text(&rows.lines[0]), "[1 Yes] [2 No]");
        let kinds: Vec<_> = rows.buttons.iter().map(|b| b.0).collect();
        assert_eq!(
            kinds,
            [
                DetailButton::Answer {
                    question: q,
                    option: 0
                },
                DetailButton::Answer {
                    question: q,
                    option: 1
                }
            ]
        );
        // `[2 No]` ends the line, 40 - 14 columns from the right edge; `[1 Yes]` is 7 + 1 back.
        assert_eq!(rows.buttons[1].1, 0);
        assert_eq!((rows.buttons[1].2, rows.buttons[1].3), (40 - 14, 6));
        assert_eq!((rows.buttons[0].2, rows.buttons[0].3), (40 - 7, 7));
    }

    #[test]
    fn buttons_that_do_not_fit_wrap_onto_the_next_line() {
        let mut t = task(1, "t", None);
        question(&mut t, 1, &["Yes", "No"]);
        let rows = question_rows(&t.comments[0], &t, 10, Theme::default());
        assert_eq!(rows.lines.len(), 2);
        assert_eq!(text(&rows.lines[1]), "[2 No]");
        assert_eq!(rows.buttons[1].1, 1);
    }

    #[test]
    fn an_answered_question_lights_the_chosen_option_and_dims_the_rest() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["Yes", "No"]);
        answer(&mut t, 2, q, " No ");
        answer(&mut t, 3, q, "Yes");
        assert_eq!(chosen_option(&t.comments[0], &t), Some(1));
        let theme = Theme::default();
        let rows = question_rows(&t.comments[0], &t, 40, theme);
        assert!(rows.buttons.is_empty(), "nothing to click once answered");
        let styles: Vec<_> = (rows.lines[0].spans.iter())
            .filter(|s| s.content.starts_with('['))
            .map(|s| s.style)
            .collect();
        assert_eq!(styles[0], theme.dim());
        assert_eq!(styles[1], theme.selection().fg(theme.accent()));
    }

    #[test]
    fn a_free_reply_dims_every_option() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &["Yes", "No"]);
        answer(&mut t, 2, q, "maybe");
        assert_eq!(chosen_option(&t.comments[0], &t), None);
        let rows = question_rows(&t.comments[0], &t, 40, Theme::default());
        assert!(
            rows.lines[0]
                .spans
                .iter()
                .all(|s| s.style == Theme::default().dim() || s.content.trim().is_empty())
        );
    }

    #[test]
    fn a_question_without_options_says_where_it_stands() {
        let mut t = task(1, "t", None);
        let q = question(&mut t, 1, &[]);
        let rows = question_rows(&t.comments[0], &t, 40, Theme::default());
        assert_eq!(text(&rows.lines[0]), fl!("cli-question-open"));
        assert_eq!(rows.buttons.len(), 0);
        answer(&mut t, 2, q, "yes");
        let rows = question_rows(&t.comments[0], &t, 40, Theme::default());
        assert_eq!(text(&rows.lines[0]), "answered");
    }

    #[test]
    fn a_withdrawn_question_says_so_and_has_no_buttons() {
        let mut t = task(1, "t", None);
        question(&mut t, 1, &["Yes"]);
        t.comments[0].withdrawn_at = Some(t.created_at);
        let theme = Theme::default();
        let rows = question_rows(&t.comments[0], &t, 40, theme);
        assert_eq!(rows.lines.len(), 1);
        assert_eq!(text(&rows.lines[0]), "withdrawn");
        assert_eq!(rows.lines[0].style, theme.dim());
        assert_eq!(rows.buttons.len(), 0);
        assert!(!is_open(&t.comments[0], &t));
    }

    #[test]
    fn a_note_adds_nothing() {
        let mut t = task(1, "t", None);
        question(&mut t, 1, &[]);
        t.comments[0].kind = CommentKind::Note;
        let rows = question_rows(&t.comments[0], &t, 40, Theme::default());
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
