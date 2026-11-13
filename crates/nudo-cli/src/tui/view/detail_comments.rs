//! The comments of the open task, after its notes: a header that counts them, then each
//! comment's local date and time, with its body rendered from Markdown under it.

use chrono::{Local, NaiveDate};
use nudo_core::model::{Comment, Task};
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::tui::shared::dates;
use crate::tui::shared::text::Join;
use crate::tui::shared::theme::{DIM, Theme};
use crate::tui::view::markdown;

/// Columns before a comment's body, which set it under its date.
const INDENT: usize = 2;

/// The task's comments, oldest first, on lines `width` columns wide, under a header and
/// `rule`, with an empty line between two of them: none when it has no comments.
pub(super) fn comment_lines(
    task: &Task,
    today: NaiveDate,
    theme: Theme,
    width: usize,
    rule: Line<'static>,
) -> Vec<(Line<'static>, Join)> {
    if task.comments.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        (Line::raw(""), Join::Break),
        (
            Line::from(vec![
                Span::styled(fl!("tui-comments"), Style::new().bold()),
                Span::styled(format!("  {}", task.comments.len()), DIM),
            ]),
            Join::Break,
        ),
        (rule, Join::Break),
    ];
    for (i, comment) in task.comments.iter().enumerate() {
        if i > 0 {
            lines.push((Line::raw(""), Join::Break));
        }
        lines.extend(one_comment(comment, today, theme, width));
    }
    lines
}

/// A comment: its date and time, dim, then its body indented under it.
fn one_comment(
    comment: &Comment,
    today: NaiveDate,
    theme: Theme,
    width: usize,
) -> Vec<(Line<'static>, Join)> {
    let at = dates::moment(comment.created_at.with_timezone(&Local), today);
    let mut lines = vec![(Line::styled(at, DIM), Join::Break)];
    let body = markdown::render_rows(&comment.body_md, width.saturating_sub(INDENT), theme);
    lines.extend(body.into_iter().map(|(mut line, join)| {
        line.spans.insert(0, Span::raw(" ".repeat(INDENT)));
        let join = match join {
            Join::Break => Join::Break,
            Join::Wrap { space, indent } => Join::Wrap {
                space,
                indent: indent + INDENT,
            },
        };
        (line, join)
    }));
    lines
}
