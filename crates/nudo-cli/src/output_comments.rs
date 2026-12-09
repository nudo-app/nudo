//! What `nudo comment ls` and the comments block of `nudo show` print (ADR 0030): each
//! comment with its short ID, its author if it has one, when it was written, and its body.
//! User text is escaped field by field, like in [`crate::output`].

use chrono::TimeZone;
use nudo_core::model::Comment;
use nudo_core::text::{escape_line, escape_notes};

use crate::output::{Style, done_label};

/// `nudo comment ls`: each comment as [`comment_block`] shows it, a blank line between
/// them.
pub fn comment_list(comments: &[Comment], style: &Style) -> String {
    if comments.is_empty() {
        return style.dim(&fl!("cli-no-comments"));
    }
    let blocks: Vec<String> = comments
        .iter()
        .map(|c| comment_block(c, &chrono::Local, style))
        .collect();
    blocks.join("\n\n")
}

/// `nudo comment edit`: the comment whose text was replaced.
pub fn comment_edited(comment: &Comment, style: &Style) -> String {
    fl!("cli-comment-edited", id = style.dim(&comment.short_id()))
}

/// A comment: its short ID, its author if it has one (ADR 0040) and when it was written,
/// in `tz`, dimmed; then its body, indented two columns.
pub(crate) fn comment_block<Tz: TimeZone>(comment: &Comment, tz: &Tz, style: &Style) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let when = done_label(comment.created_at, tz);
    let header = if comment.author.is_empty() {
        format!("{}  {when}", comment.short_id())
    } else {
        let author = escape_line(&comment.author);
        format!("{}  {author} \u{b7} {when}", comment.short_id())
    };
    let mut out = style.dim(&header);
    for line in escape_notes(comment.body_md.trim_end()).lines() {
        out.push('\n');
        if !line.is_empty() {
            out.push_str("  ");
            out.push_str(line);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::{CommentId, TaskId};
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

    #[test]
    fn the_author_goes_between_the_id_and_the_time() {
        let style = Style::plain();
        assert_eq!(
            comment_block(&by("Diego"), &Utc, &style),
            "abc123  Diego \u{b7} 2026-11-12 09:10\n  hi"
        );
        assert_eq!(
            comment_block(&by(""), &Utc, &style),
            "abc123  2026-11-12 09:10\n  hi"
        );
        assert_eq!(
            comment_block(&by("a\u{1b}[2Jb"), &Utc, &style),
            "abc123  a\\u{1b}[2Jb \u{b7} 2026-11-12 09:10\n  hi"
        );
    }
}
