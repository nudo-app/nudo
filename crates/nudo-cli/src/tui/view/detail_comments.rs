//! The comments of the open task, after its notes: a boxed header that counts them, with the
//! button that adds one at its right end, then each comment under a dashed rule: its author
//! and its local date and time on a band, with the buttons that edit and delete it at the
//! band's right end, and its body rendered from Markdown under it, aligned with it after an
//! empty line. A last button that adds a comment closes the section. The highlighted comment
//! is marked by a thin bar on each of its lines, and comes into sight when the highlight has
//! just moved to it.

use chrono::{Local, NaiveDate};
use nudo_core::model::{Comment, Task};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::detail_section::{BUTTON_RIGHT, SECTION_LEAD, section_header};
use super::hyperlink::{self, Hyperlink};
use super::panel::dashed_rule;
use crate::tui::app::DetailItem;
use crate::tui::app::frame_map::DetailButton;
use crate::tui::shared::dates;
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::text::{Join, to_u16, truncate};
use crate::tui::shared::theme::Theme;
use crate::tui::view::markdown;

/// Columns before a comment's byline and body: the first is left for the selection bar.
const MARGIN: usize = 1;

/// Between a comment's author and its date.
const SEPARATOR: &str = " · ";

/// Columns of band before a byline's author and after its last button, and lines of band
/// above and below it.
const PAD: usize = 1;

/// Columns between two buttons on a line, and the least before the first one.
const GAP: usize = 2;

/// Where a button of the comments is among the lines of the detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ButtonSpot {
    /// The line of the detail it is on.
    line: usize,
    /// The columns between its end and the right edge of the line.
    right: usize,
    /// The columns it takes.
    width: usize,
    pub kind: DetailButton,
}

/// A line of the comments, with how it follows the one above and the comment it shows.
type CommentLine = ((Line<'static>, Join), Option<DetailItem>);

/// The comments laid out: their lines, where their buttons are, and the links in them the
/// terminal can open, numbered from 0.
pub(super) struct LaidComments {
    pub lines: Vec<CommentLine>,
    pub buttons: Vec<ButtonSpot>,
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

/// The task's comments, oldest first, on lines `width` columns wide, under a boxed
/// header, each one under a dashed rule, then a button that adds a comment, to go from the
/// detail's line `first` on. Each line comes with the comment it shows, if any; the header's
/// lines show the button that adds a comment when it fits. Where the buttons are comes back
/// with them.
pub(super) fn comment_lines(props: &CommentsProps, width: usize, first: usize) -> LaidComments {
    let comments = &props.task.comments;
    let on_button = props.highlighted == Some(DetailItem::CommentButton);
    let style = if on_button {
        props.theme.selection().fg(props.theme.accent())
    } else {
        Style::new().fg(props.theme.accent())
    };
    let header = section_header(
        &fl!("tui-comments"),
        &comments.len().to_string(),
        Some((fl!("tui-comment-button"), style)),
        width,
        props.theme,
    );
    let item = header.button.map(|_| DetailItem::CommentButton);
    let mut lines: Vec<CommentLine> = (0..SECTION_LEAD)
        .map(|_| ((Line::raw(""), Join::Layout), None))
        .collect();
    let at = lines.len();
    lines.extend(header.lines.into_iter().map(|line| (line, item)));
    let mut buttons: Vec<ButtonSpot> = (header.button.into_iter())
        .map(|(line, width)| ButtonSpot {
            line: first + at + line,
            right: BUTTON_RIGHT,
            width,
            kind: DetailButton::Add,
        })
        .collect();
    let mut links = Vec::new();
    for (i, comment) in comments.iter().enumerate() {
        if i > 0 {
            lines.push(((dashed_rule(width, props.theme), Join::Break), None));
        }
        let item = Some(DetailItem::Comment(comment.id));
        let selected = props.highlighted == item;
        let (rows, comment_links, spots) = one_comment(props, comment, width);
        let ids = hyperlink::count(&links);
        let row = first + lines.len();
        links.extend(comment_links.into_iter().map(|l| l.shifted(row, 0, ids)));
        buttons.extend(spots.into_iter().map(|(kind, right, width)| ButtonSpot {
            line: row + 1,
            right,
            width,
            kind,
        }));
        lines.extend(rows.into_iter().map(|(line, join)| {
            let line = if selected {
                with_thin_bar(line, props.theme)
            } else {
                line
            };
            ((line, join), item)
        }));
    }
    if !comments.is_empty()
        && let Some((blank, line, width)) = closing_button(width, props.theme)
    {
        lines.push(((blank, Join::Break), None));
        buttons.push(ButtonSpot {
            line: first + lines.len(),
            right: 0,
            width,
            kind: DetailButton::Add,
        });
        lines.push(((line, Join::Break), None));
    }
    LaidComments {
        lines,
        buttons,
        links,
    }
}

/// An empty line and the button that adds a comment at the right end of the next one,
/// closing the section; and the columns the button takes. `None` when it does not fit.
fn closing_button(width: usize, theme: Theme) -> Option<(Line<'static>, Line<'static>, usize)> {
    let button = fl!("tui-comment-button");
    let room = width.checked_sub(button.width()).filter(|room| *room > 0)?;
    let line = Line::from(vec![
        Span::raw(" ".repeat(room)),
        Span::styled(button.clone(), Style::new().fg(theme.accent())),
    ]);
    Some((Line::raw(""), line, button.width()))
}

/// The thin bar that marks the highlighted comment: it takes the margin's cell on a line of
/// it, with no background and no other change.
fn with_thin_bar(mut line: Line<'static>, theme: Theme) -> Line<'static> {
    if let Some(first) = line.spans.first_mut() {
        *first = Span::styled("▏", Style::new().fg(theme.accent()));
    }
    line
}

/// What heads a comment: its author, cut with an ellipsis to fit `width` and without any
/// control character (ADR 0040), and its date. The author is left out when it is empty or
/// there is no room for a column of it.
fn byline(author: &str, date: &str, width: usize) -> (String, String) {
    let author: String = author.chars().filter(|c| !c.is_control()).collect();
    let author = author.trim();
    let room = width.saturating_sub(MARGIN + date.width() + SEPARATOR.width());
    if author.is_empty() || room == 0 {
        return (String::new(), date.to_string());
    }
    (truncate(author, room), format!("{SEPARATOR}{date}"))
}

/// The line that heads a comment, `width` columns wide: the margin, then a band with the
/// author in bold and the date, and the buttons that edit and delete it at its right end
/// when they fit with the whole date. The band's colours come from the theme. The columns
/// of the buttons come back as `(button, columns to the right edge, width)`.
fn byline_line(
    comment: &Comment,
    at: &str,
    width: usize,
    theme: Theme,
) -> (Line<'static>, Vec<(DetailButton, usize, usize)>) {
    let (bg, fg) = theme.comment_header();
    let band = Style::new().fg(fg).bg(bg);
    let edit = fl!("tui-comment-edit");
    let delete = fl!("tui-comment-delete");
    let buttons = edit.width() + GAP + delete.width();
    let fits = width.saturating_sub(MARGIN + 2 * PAD) >= at.width() + GAP + buttons;
    let inside = width.saturating_sub(2 * PAD);
    let (author, date) = byline(
        &comment.author,
        at,
        if fits { inside - buttons - GAP } else { inside },
    );
    let mut spans = vec![
        Span::raw(" ".repeat(MARGIN)),
        Span::styled(" ".repeat(PAD), band),
        Span::styled(author, band.bold()),
        Span::styled(date, band),
    ];
    let used: usize = spans.iter().map(|s| s.content.width()).sum();
    let mut spots = Vec::new();
    if fits {
        spans.push(Span::styled(" ".repeat(width - used - buttons - PAD), band));
        spans.push(Span::styled(edit.clone(), band.fg(theme.accent())));
        spans.push(Span::styled(" ".repeat(GAP), band));
        spans.push(Span::styled(delete.clone(), band.fg(theme.accent())));
        spans.push(Span::styled(" ".repeat(PAD), band));
        spots.push((
            DetailButton::Edit(comment.id),
            PAD + delete.width() + GAP,
            edit.width(),
        ));
        spots.push((DetailButton::Delete(comment.id), PAD, delete.width()));
    } else {
        spans.push(Span::styled(" ".repeat(width.saturating_sub(used)), band));
    }
    (Line::from(spans), spots)
}

/// What one comment is made of: its lines, the links in them the terminal can open and
/// where its buttons are.
type OneComment = (
    Vec<(Line<'static>, Join)>,
    Vec<Hyperlink>,
    Vec<(DetailButton, usize, usize)>,
);

/// A comment: its author if it has one and its date and time on a band with a line of band
/// above and below, then an empty line and its body, aligned with the author.
fn one_comment(props: &CommentsProps, comment: &Comment, width: usize) -> OneComment {
    let at = dates::moment(comment.created_at.with_timezone(&Local), props.today);
    let (date, spots) = byline_line(comment, &at, width, props.theme);
    let (bg, fg) = props.theme.comment_header();
    let pad_row = || {
        Line::from(vec![
            Span::raw(" ".repeat(MARGIN)),
            Span::styled(
                " ".repeat(width.saturating_sub(MARGIN)),
                Style::new().fg(fg).bg(bg),
            ),
        ])
    };
    let mut lines = vec![
        // The padding is layout, not text.
        (pad_row(), Join::Layout),
        (
            date,
            Join::Indented {
                indent: MARGIN + PAD,
            },
        ),
        (pad_row(), Join::Layout),
        // The margin gives the thin bar a cell to go on. It is layout, not text.
        (
            Line::raw(" ".repeat(MARGIN)),
            Join::Indented { indent: MARGIN },
        ),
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
            Join::Layout | Join::Table { .. } => join,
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
    (lines, links, spots)
}

impl ButtonSpot {
    /// Where it is on screen, with the detail's lines in `inner` from `scroll` on; `None`
    /// when it is scrolled out of it.
    pub(super) fn on_screen(self, inner: Rect, scroll: usize) -> Option<(Rect, DetailButton)> {
        let width = to_u16(self.width);
        let row = (self.line)
            .checked_sub(scroll)
            .filter(|row| *row < usize::from(inner.height))?;
        let x = inner.right().checked_sub(to_u16(self.right) + width)?;
        Some((Rect::new(x, inner.y + to_u16(row), width, 1), self.kind))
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
        let laid = comment_lines(&props, 40, 10);
        // Two blank lines and the box of the header come first.
        let rows = &laid.lines[5..10];
        assert_eq!(
            rows.len(),
            5,
            "padding, byline, padding, empty line and body"
        );
        let [above, byline, below, gap, body] = [0, 1, 2, 3, 4].map(|i| &rows[i]);
        assert_eq!(above.0.1, Join::Layout);
        assert_eq!(below.0.1, Join::Layout);
        assert_eq!(text(&above.0.0).trim(), "");
        assert!(text(&byline.0.0).starts_with(&format!(" {}ana", " ".repeat(PAD))));
        assert_eq!(
            byline.0.1,
            Join::Indented {
                indent: MARGIN + PAD
            }
        );
        assert_eq!(text(&gap.0.0).trim(), "");
        assert!(text(&body.0.0).starts_with(" see"), "{:?}", text(&body.0.0));
        let item = Some(DetailItem::Comment(id));
        assert!(
            rows.iter().all(|r| r.1 == item),
            "all tagged with the comment"
        );
        let link = &laid.links[0];
        assert_eq!(link.row, 10 + 5 + 4);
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
        let button = ButtonSpot {
            line: 21,
            right: 3,
            width: 9,
            kind: DetailButton::Add,
        };
        let at = button.on_screen(inner, 15);
        assert_eq!(at, Some((Rect::new(20, 7, 9, 1), DetailButton::Add)));
        assert_eq!(button.on_screen(inner, 22), None, "scrolled past");
        assert_eq!(button.on_screen(inner, 5), None, "below");
    }

    fn commented(authors: &[&str], bodies: &[&str]) -> Task {
        let mut t = task(1, "task", None);
        t.comments = authors
            .iter()
            .zip(bodies)
            .map(|(author, body)| Comment {
                id: CommentId::now_v7(),
                task_id: t.id,
                body_md: (*body).into(),
                author: (*author).into(),
                created_at: t.created_at,
            })
            .collect();
        t
    }

    fn laid(t: &Task, width: usize, highlighted: Option<DetailItem>) -> LaidComments {
        let props = CommentsProps {
            task: t,
            today: "2026-10-19".parse().unwrap(),
            theme: Theme::default(),
            highlighted,
            refs: &TaskRefs::default(),
        };
        comment_lines(&props, width, 0)
    }

    fn moment_of(t: &Task) -> String {
        let at = t.comments[0].created_at.with_timezone(&Local);
        dates::moment(at, "2026-10-19".parse().unwrap())
    }

    #[test]
    fn a_highlighted_comment_has_only_a_thin_bar() {
        let t = commented(&["ana", "bo"], &["one", "two"]);
        let id = DetailItem::Comment(t.comments[0].id);
        let plain = laid(&t, 40, None);
        let marked = laid(&t, 40, Some(id));
        assert_eq!(plain.lines.len(), marked.lines.len());
        let mut bars = 0;
        for (((a, _), _), ((b, _), item)) in plain.lines.iter().zip(&marked.lines) {
            if *item != Some(id) {
                assert_eq!(a, b, "other lines do not change");
                continue;
            }
            bars += 1;
            let mut expected = a.clone();
            expected.spans[0] = Span::styled("▏", Style::new().fg(Theme::default().accent()));
            assert_eq!(b, &expected, "only the margin changes");
            assert_eq!(b.spans[0].content, "▏", "in column 0");
        }
        assert_eq!(bars, 5, "padding, byline, padding, empty line and body");
    }

    #[test]
    fn the_byline_sits_on_the_header_band_after_the_margin() {
        let t = commented(&["ana"], &["one"]);
        let laid = laid(&t, 40, None);
        let byline = &laid.lines[6].0.0;
        let (bg, fg) = Theme::default().comment_header();
        assert_eq!(byline.spans[0].content, " ");
        assert_eq!(byline.spans[0].style.bg, None, "the margin has no band");
        assert_eq!(byline.width(), 40, "the band reaches the right edge");
        assert!(byline.spans[1..].iter().all(|s| s.style.bg == Some(bg)));
        assert_eq!(
            byline.spans[1].content, " ",
            "a column of band before the author"
        );
        assert_eq!(byline.spans[2].style.fg, Some(fg));
        assert_eq!(byline.spans[2].content, "ana");
        let last = byline.spans.last().unwrap();
        assert_eq!(last.content, " ", "and one after the last button");
        // A line of band above and one below, as wide as the byline.
        for row in [5, 7] {
            let pad = &laid.lines[row].0.0;
            assert_eq!(pad.spans[0].style.bg, None, "the margin has no band");
            assert!(pad.spans[1..].iter().all(|s| s.style.bg == Some(bg)));
            assert_eq!(pad.width(), 40);
        }
        let body = &laid.lines[9].0.0;
        assert!(body.spans.iter().all(|s| s.style.bg.is_none()), "no band");
    }

    #[test]
    fn buttons_cut_the_author_first_and_go_when_the_date_does_not_fit() {
        let author = "a very long author name that cannot fit";
        let t = commented(&[author], &["one"]);
        let date = moment_of(&t);
        let wide = laid(&t, 40, None);
        let byline = text(&wide.lines[6].0.0);
        assert!(byline.contains('…'), "{byline:?}");
        assert!(byline.contains(&date), "the whole date stays: {byline:?}");
        assert!(byline.ends_with("edit  delete "), "{byline:?}");
        assert_eq!(byline.width(), 40);
        let kinds: Vec<_> = wide.buttons.iter().map(|b| b.kind).collect();
        let id = t.comments[0].id;
        assert!(kinds.contains(&DetailButton::Edit(id)));
        assert!(kinds.contains(&DetailButton::Delete(id)));
        // Too narrow for the buttons beside the date: the byline is as it was.
        let narrow = laid(&t, date.width() + MARGIN + 3, None);
        let byline = text(&narrow.lines[6].0.0);
        assert!(!byline.contains("edit"), "{byline:?}");
        let buttons: Vec<_> = wide
            .buttons
            .iter()
            .filter(|b| b.kind != DetailButton::Add)
            .collect();
        // The buttons are on the byline's row, the delete one a column from the edge.
        assert!(buttons.iter().all(|b| b.line == 6));
        assert_eq!(buttons[1].right, PAD);
        assert_eq!(buttons[0].right, PAD + "delete".width() + GAP);
        assert!(narrow.buttons.iter().all(|b| b.kind == DetailButton::Add));
    }

    #[test]
    fn comments_are_split_by_a_dashed_rule_in_both_densities() {
        let t = commented(&["ana", "bo"], &["one", "two"]);
        let laid = laid(&t, 20, None);
        let rules: Vec<_> = laid
            .lines
            .iter()
            .filter(|((line, _), _)| text(line).starts_with(" ╌"))
            .collect();
        assert_eq!(rules.len(), 1, "between the two, not before the first");
        assert_eq!(rules[0].1, None);
        assert_eq!(text(&rules[0].0.0), format!(" {}", "╌".repeat(18)));
    }

    #[test]
    fn the_add_button_closes_the_comments_only_when_there_are_some() {
        let t = commented(&["ana"], &["one"]);
        let with = laid(&t, 30, None);
        let (last, item) = with.lines.last().unwrap();
        assert!(text(&last.0).ends_with("+ comment"));
        assert_eq!(*item, None);
        assert_eq!(text(&with.lines[with.lines.len() - 2].0.0).trim(), "");
        let closing = with.buttons.last().unwrap();
        assert_eq!(closing.line, with.lines.len() - 1);
        assert_eq!(closing.kind, DetailButton::Add);
        let none = laid(&commented(&[], &[]), 30, None);
        assert_eq!(none.lines.len(), 5, "two blank lines and the box");
        assert_eq!(none.buttons.len(), 1, "the header's");
    }
}
