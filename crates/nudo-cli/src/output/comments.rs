//! What `nudo comment ls` and the comments block of `nudo show` print (ADR 0030): each
//! comment with its short ID, its author if it has one, when it was written, and its body;
//! a reply names the comment it answers, and a question shows its options and whether it
//! is still open (ADR 0103). User text is escaped field by field, like in
//! [`crate::output`].

use chrono::TimeZone;
use nudo_core::model::{Comment, CommentId, CommentKind, Task, short_id};
use nudo_core::text::{escape_line, escape_notes};

use crate::output::ansi::markdown_block;
use crate::output::{Style, done_label};

/// `nudo comment ls`: each comment as [`comment_block`] shows it, a blank line between
/// them.
pub fn comment_list(comments: &[Comment], style: &Style) -> String {
    if comments.is_empty() {
        return style.dim(&fl!("cli-no-comments"));
    }
    let blocks: Vec<String> = comments
        .iter()
        .map(|c| comment_block(c, comments, &chrono::Local, style))
        .collect();
    blocks.join("\n\n")
}

/// The comments of `nudo show`, as lines: the notice of its open questions if it has any,
/// the heading, and the comments.
pub fn comments_section(task: &Task, style: &Style) -> Vec<String> {
    let mut lines = Vec::new();
    let open = task.open_questions().len();
    if open > 0 {
        lines.push(style.bold(&fl!("cli-open-questions", count = open)));
    }
    lines.push(style.bold(&fl!("cli-comments-heading")));
    lines.push(comment_list(&task.comments, style));
    lines
}

/// `nudo comment withdraw`: the question that no longer waits for an answer.
pub fn comment_withdrawn(comment: &Comment, style: &Style) -> String {
    fl!("cli-comment-withdrawn", id = style.dim(&comment.short_id()))
}

/// `nudo comment edit`: the comment whose text was replaced.
pub fn comment_edited(comment: &Comment, style: &Style) -> String {
    fl!("cli-comment-edited", id = style.dim(&comment.short_id()))
}

/// How much of a comment a reply or an answer quotes, in characters.
const EXCERPT_CHARS: usize = 40;

/// The start of `body`: its first line that has text, escaped and cut with an ellipsis.
fn excerpt(body: &str) -> String {
    let line = body.lines().map(str::trim).find(|l| !l.is_empty());
    let line = escape_line(line.unwrap_or_default());
    match line.char_indices().nth(EXCERPT_CHARS) {
        Some((end, _)) => format!("{}\u{2026}", &line[..end]),
        None => line.into_owned(),
    }
}

/// The line under the header of a reply: the comment it answers (one of `siblings`, the
/// comments of the same task), by its short ID, its author and the start of its body.
pub(crate) fn reply_line(siblings: &[Comment], reply_to: &CommentId) -> String {
    let id = short_id(reply_to);
    match siblings.iter().find(|c| c.id == *reply_to) {
        Some(c) if c.author.is_empty() => {
            fl!("cli-reply-to", id = id, excerpt = excerpt(&c.body_md))
        }
        Some(c) => fl!(
            "cli-reply-to-author",
            id = id,
            author = escape_line(&c.author).into_owned(),
            excerpt = excerpt(&c.body_md)
        ),
        None => fl!("cli-reply-to-missing", id = id),
    }
}

/// The state of a question among `siblings`: answered by the first comment that replies to
/// it, withdrawn, or waiting.
fn question_state(question: &Comment, siblings: &[Comment]) -> String {
    match siblings.iter().find(|c| c.reply_to == Some(question.id)) {
        Some(answer) => fl!("cli-question-answered", answer = excerpt(&answer.body_md)),
        None if question.withdrawn_at.is_some() => fl!("cli-question-withdrawn"),
        None => fl!("cli-question-open"),
    }
}

/// A comment: its short ID, its author if it has one (ADR 0040) and when it was written,
/// in `tz`, dimmed; the comment it replies to, if it does; then its body, indented two
/// columns, and for a question its numbered options and its state. `siblings` are the
/// comments of the same task, where a reply's parent and a question's answer are found.
pub(crate) fn comment_block<Tz: TimeZone>(
    comment: &Comment,
    siblings: &[Comment],
    tz: &Tz,
    style: &Style,
) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let when = done_label(comment.created_at, tz);
    let id = style.dim(&comment.short_id());
    let mut out = if comment.author.is_empty() {
        format!("{id}  {}", style.dim(&when))
    } else {
        let author = style.accent(&escape_line(&comment.author));
        format!("{id}  {author}{}", style.dim(&format!(" \u{b7} {when}")))
    };
    if let Some(parent) = &comment.reply_to {
        out.push_str("\n  ");
        out.push_str(&style.dim(&reply_line(siblings, parent)));
    }
    // With colour the body is rendered Markdown, as in the TUI; without, the text as written.
    let body = match markdown_block(&comment.body_md, 2, style) {
        Some(lines) => lines,
        None => escape_notes(comment.body_md.trim_end())
            .lines()
            .map(|l| {
                if l.is_empty() {
                    String::new()
                } else {
                    format!("  {l}")
                }
            })
            .collect(),
    };
    for line in body {
        out.push('\n');
        out.push_str(&line);
    }
    if comment.kind == CommentKind::Question {
        for (n, option) in comment.options.iter().enumerate() {
            out.push_str(&format!("\n  {}. {}", n + 1, escape_line(option)));
        }
        out.push_str("\n  ");
        out.push_str(&style.dim(&question_state(comment, siblings)));
    }
    out
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::TaskId;
    use uuid::Uuid;

    use super::*;

    #[test]
    fn an_edited_comment_is_named_by_its_short_id() {
        let style = Style::plain();
        assert_eq!(comment_edited(&by(""), &style), "Edited comment abc123");
    }

    fn by(author: &str) -> Comment {
        Comment {
            id: CommentId::from_uuid(Uuid::from_u128(0x00ab_c123)),
            task_id: TaskId::from_uuid(Uuid::nil()),
            body_md: "hi".into(),
            author: author.into(),
            created_at: Utc.with_ymd_and_hms(2026, 11, 12, 9, 10, 0).unwrap(),
            ..Comment::default()
        }
    }

    fn asked(n: u128, options: &[&str]) -> Comment {
        Comment {
            id: CommentId::from_uuid(Uuid::from_u128(n)),
            kind: CommentKind::Question,
            options: options.iter().map(ToString::to_string).collect(),
            body_md: "which?".into(),
            author: "Agent".into(),
            ..by("Agent")
        }
    }

    #[test]
    fn a_question_shows_its_options_and_state() {
        let style = Style::plain();
        let q = asked(0x00ab_c123, &["a", "b\u{7}"]);
        assert_eq!(
            comment_block(&q, std::slice::from_ref(&q), &Utc, &style),
            "abc123  Agent \u{b7} 2026-11-12 09:10\n  which?\n  1. a\n  2. b\\u{7}\n  question \u{b7} unanswered"
        );
        let gone = Comment {
            withdrawn_at: Some(q.created_at),
            ..q.clone()
        };
        assert!(comment_block(&gone, &[], &Utc, &style).ends_with("question \u{b7} withdrawn"));
        let answer = Comment {
            id: CommentId::from_uuid(Uuid::from_u128(2)),
            reply_to: Some(q.id),
            body_md: "x".repeat(60),
            ..by("")
        };
        let block = comment_block(&q, &[q.clone(), answer.clone()], &Utc, &style);
        let short = "x".repeat(40);
        assert!(
            block.ends_with(&format!(
                "question \u{b7} answered with \u{ab}{short}\u{2026}\u{bb}"
            )),
            "{block}"
        );
    }

    #[test]
    fn a_reply_names_the_comment_it_answers() {
        let style = Style::plain();
        let q = asked(0x00ab_c123, &[]);
        let reply = Comment {
            id: CommentId::from_uuid(Uuid::from_u128(2)),
            reply_to: Some(q.id),
            ..by("")
        };
        let block = comment_block(&reply, std::slice::from_ref(&q), &Utc, &style);
        assert_eq!(
            block,
            "000002  2026-11-12 09:10\n  \u{21b3} to #abc123 \u{b7} Agent: \u{ab}which?\u{bb}\n  hi"
        );
        let orphan = comment_block(&reply, &[], &Utc, &style);
        assert!(orphan.contains("\n  \u{21b3} to #abc123\n"), "{orphan}");
    }

    #[test]
    fn the_author_goes_between_the_id_and_the_time() {
        let style = Style::plain();
        assert_eq!(
            comment_block(&by("Diego"), &[], &Utc, &style),
            "abc123  Diego \u{b7} 2026-11-12 09:10\n  hi"
        );
        assert_eq!(
            comment_block(&by(""), &[], &Utc, &style),
            "abc123  2026-11-12 09:10\n  hi"
        );
        assert_eq!(
            comment_block(&by("a\u{1b}[2Jb"), &[], &Utc, &style),
            "abc123  a\\u{1b}[2Jb \u{b7} 2026-11-12 09:10\n  hi"
        );
    }
}
