//! The comments of the open task, after its notes: a header that counts them, with the
//! button that adds one at its right end, then each comment's local date and time, with
//! its body rendered from Markdown under it, aligned with it after an empty line. The highlighted comment is marked like a
//! highlighted subtask, and comes into sight when the highlight has just moved to it.

use chrono::{Local, NaiveDate};
use nudo_core::model::{Comment, Task};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::detail::selected_line;
use super::hyperlink::{self, Hyperlink};
use crate::tui::app::DetailItem;
use crate::tui::shared::dates;
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::text::{Join, to_u16, truncate};
use crate::tui::shared::theme::Theme;
use crate::tui::view::markdown;

/// Columns before a comment's byline and body: the first is left for the selection bar.
const MARGIN: usize = 1;

/// Between a comment's author and its date.
const SEPARATOR: &str = " · ";

/// Lines of the section before its header.
const HEADER: usize = 1;

/// Where the button that adds a comment is among the lines of the detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ButtonSpot {
    /// The line of the header it is on.
    line: usize,
    /// The columns it takes, at the right end of the line.
    width: usize,
}

/// A line of the comments, with how it follows the one above and the comment it shows.
type CommentLine = ((Line<'static>, Join), Option<DetailItem>);

/// The comments laid out: their lines, where the button that adds one is, and the links
/// in them the terminal can open, numbered from 0.
pub(super) struct LaidComments {
    pub lines: Vec<CommentLine>,
    pub button: Option<ButtonSpot>,
    pub links: Vec<Hyperlink>,
}

/// The comments of the open task, as [`comment_lines`] lays them out.
pub(super) struct CommentsProps<'a> {
    pub task: &'a Task,
    pub today: NaiveDate,
    pub theme: Theme,
    /// The subtask or comment the keys act on.
    pub highlighted: Option<DetailItem>,
    /// The short ids that name another task, drawn as links.
    pub refs: &'a TaskRefs,
}

/// The task's comments, oldest first, on lines `width` columns wide, under a header and
/// `rule`, with an empty line between two of them, to go from the detail's line `first`
/// on. Each line comes with the comment it shows, if any. The header always shows, with
/// the button that adds a comment when it fits; where it is comes back with them.
pub(super) fn comment_lines(
    props: &CommentsProps,
    width: usize,
    rule: Line<'static>,
    first: usize,
) -> LaidComments {
    let comments = &props.task.comments;
    let (header, button) = header_line(comments.len(), width, props.theme);
    let mut lines = vec![
        ((Line::raw(""), Join::Break), None),
        ((header, Join::Break), None),
        ((rule, Join::Break), None),
    ];
    let mut links = Vec::new();
    for (i, comment) in comments.iter().enumerate() {
        if i > 0 {
            lines.push(((Line::raw(""), Join::Break), None));
        }
        let item = Some(DetailItem::Comment(comment.id));
        let selected = props.highlighted == item;
        let (rows, comment_links) = one_comment(props, comment, width);
        let ids = hyperlink::count(&links);
        let row = first + lines.len();
        links.extend(comment_links.into_iter().map(|l| l.shifted(row, 0, ids)));
        lines.extend(rows.into_iter().map(|(line, join)| {
            let line = if selected {
                selected_line(line, width, props.theme)
            } else {
                line
            };
            ((line, join), item)
        }));
    }
    let button = button.map(|width| ButtonSpot {
        line: first + HEADER,
        width,
    });
    LaidComments {
        lines,
        button,
        links,
    }
}

/// The header: the count of comments, then the button that adds one at the right end, if
/// both fit; and the columns the button takes.
fn header_line(count: usize, width: usize, theme: Theme) -> (Line<'static>, Option<usize>) {
    let mut spans = vec![
        Span::styled(fl!("tui-comments"), Style::new().bold()),
        Span::styled(format!("  {count}"), theme.dim()),
    ];
    let used: usize = spans.iter().map(|s| s.content.width()).sum();
    let button = fl!("tui-comment-button");
    let room = width.saturating_sub(used);
    let fits = room > button.width();
    if fits {
        spans.push(Span::raw(" ".repeat(room - button.width())));
        spans.push(Span::styled(
            button.clone(),
            Style::new().fg(theme.accent()),
        ));
    }
    (Line::from(spans), fits.then(|| button.width()))
}

/// What heads a comment: `author · date`, or just the date when it has no author or there
/// is no room for a column of it. The author is cut with an ellipsis to fit `width`, and
/// leaves out any control character (ADR 0040).
fn byline(author: &str, date: &str, width: usize) -> String {
    let author: String = author.chars().filter(|c| !c.is_control()).collect();
    let author = author.trim();
    let room = width.saturating_sub(MARGIN + date.width() + SEPARATOR.width());
    if author.is_empty() || room == 0 {
        return date.to_string();
    }
    format!("{}{SEPARATOR}{date}", truncate(author, room))
}

/// A comment: its author if it has one and its date and time, dim, then an empty line and
/// its body, aligned with it; and the links in it the terminal can open.
fn one_comment(
    props: &CommentsProps,
    comment: &Comment,
    width: usize,
) -> (Vec<(Line<'static>, Join)>, Vec<Hyperlink>) {
    let at = dates::moment(comment.created_at.with_timezone(&Local), props.today);
    let margin = Span::raw(" ".repeat(MARGIN));
    let date = Line::from(vec![
        margin,
        Span::styled(byline(&comment.author, &at, width), props.theme.dim()),
    ]);
    let mut lines = vec![
        (date, Join::Indented { indent: MARGIN }),
        // The margin gives the selection bar a cell to go on.
        (Line::raw(" ".repeat(MARGIN)), Join::Break),
    ];
    let body = markdown::render_rows(
        &comment.body_md,
        width.saturating_sub(MARGIN),
        props.theme,
        props.refs,
    );
    let links = (body.links.into_iter())
        .map(|link| link.shifted(lines.len(), MARGIN, 0))
        .collect();
    lines.extend(body.rows.into_iter().map(|(mut line, join)| {
        line.spans.insert(0, Span::raw(" ".repeat(MARGIN)));
        // The indent is layout: copying several paragraphs leaves it out.
        let join = match join {
            Join::Break => Join::Indented { indent: MARGIN },
            Join::Indented { indent } => Join::Indented {
                indent: indent + MARGIN,
            },
            Join::Wrap { space, indent } => Join::Wrap {
                space,
                indent: indent + MARGIN,
            },
        };
        (line, join)
    }));
    (lines, links)
}

impl ButtonSpot {
    /// Where it is on screen, with the detail's lines in `inner` from `scroll` on; `None`
    /// when it is scrolled out of it.
    pub(super) fn on_screen(self, inner: Rect, scroll: usize) -> Option<Rect> {
        let width = to_u16(self.width);
        let row = (self.line)
            .checked_sub(scroll)
            .filter(|row| *row < usize::from(inner.height))?;
        let x = inner.right().checked_sub(width)?;
        Some(Rect::new(x, inner.y + to_u16(row), width, 1))
    }
}

/// The first visible line once `item` (a subtask or a comment), whose lines `items` marks,
/// is in sight: all of it when it fits in `height` lines, or else from its first line.
/// From `scroll`, as little as that takes.
pub(super) fn reveal(
    scroll: usize,
    items: &[Option<DetailItem>],
    item: DetailItem,
    height: usize,
) -> usize {
    let mine = |line: &Option<DetailItem>| *line == Some(item);
    let (Some(top), Some(last)) = (items.iter().position(mine), items.iter().rposition(mine))
    else {
        return scroll;
    };
    let bottom = last + 1;
    if bottom - top >= height {
        top
    } else {
        scroll.clamp(bottom.saturating_sub(height), top)
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::{CommentId, TaskId};

    use super::super::row_layout::testing::task;
    use super::*;

    fn text(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    #[test]
    fn a_comment_body_is_aligned_with_its_byline_after_an_empty_line() {
        let mut t = task(1, "task", None);
        let id = CommentId::now_v7();
        t.comments = vec![Comment {
            id,
            task_id: t.id,
            body_md: "see [site](https://example.com)".into(),
            author: "ana".into(),
            created_at: t.created_at,
        }];
        let props = CommentsProps {
            task: &t,
            today: "2026-10-19".parse().unwrap(),
            theme: Theme::default(),
            highlighted: None,
            refs: &TaskRefs::default(),
        };
        let laid = comment_lines(&props, 40, Line::raw("-"), 10);
        // Blank line, header and rule come first.
        let rows = &laid.lines[3..];
        assert_eq!(rows.len(), 3, "byline, empty line and body");
        let [byline, gap, body] = [0, 1, 2].map(|i| &rows[i]);
        assert!(text(&byline.0.0).starts_with(" ana"));
        assert_eq!(text(&gap.0.0).trim(), "");
        assert!(text(&body.0.0).starts_with(" see"), "{:?}", text(&body.0.0));
        let item = Some(DetailItem::Comment(id));
        assert!(
            rows.iter().all(|r| r.1 == item),
            "all tagged with the comment"
        );
        let link = &laid.links[0];
        assert_eq!(link.row, 10 + 3 + 2);
        assert_eq!(link.cols.start, MARGIN + "see ".len());
    }

    #[test]
    fn revealing_a_comment_scrolls_as_little_as_it_takes() {
        let c = DetailItem::Comment(CommentId::now_v7());
        let other = Some(DetailItem::Comment(CommentId::now_v7()));
        let mut items = vec![None; 20];
        items[10..14].fill(Some(c));
        items[15] = other;
        // Below the screen: its last line comes to the bottom.
        assert_eq!(reveal(0, &items, c, 6), 8);
        // Above it: its first line comes to the top.
        assert_eq!(reveal(12, &items, c, 6), 10);
        // In sight already: nothing moves.
        assert_eq!(reveal(9, &items, c, 6), 9);
        // Taller than the screen: from its first line.
        assert_eq!(reveal(0, &items, c, 3), 10);
        // Gone: nothing moves.
        let gone = DetailItem::Comment(CommentId::now_v7());
        assert_eq!(reveal(5, &items, gone, 6), 5);
    }

    #[test]
    fn revealing_a_subtask_scrolls_as_little_as_it_takes() {
        let s = DetailItem::Subtask(TaskId::now_v7());
        let mut items = vec![None; 20];
        items[12..14].fill(Some(s));
        assert_eq!(reveal(0, &items, s, 6), 8);
        assert_eq!(reveal(13, &items, s, 6), 12);
    }

    #[test]
    fn the_button_is_where_the_header_is_on_screen() {
        let inner = Rect::new(2, 1, 30, 10);
        let button = ButtonSpot { line: 21, width: 9 };
        let at = button.on_screen(inner, 15);
        assert_eq!(at, Some(Rect::new(23, 7, 9, 1)));
        assert_eq!(button.on_screen(inner, 22), None, "scrolled past");
        assert_eq!(button.on_screen(inner, 5), None, "below");
    }
}
