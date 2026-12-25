//! The comments of the open task, after its notes: a boxed header that counts them, with the
//! button that adds one at its right end, then each comment with a line of padding above and
//! below. A comment's byline is one plain line: its author in bold in a color of its own, its
//! local date and time dim, and the buttons that edit and delete it at the right end; a
//! dashed rule under it, then its body rendered from Markdown, all at the notes' column. A
//! last button that adds a comment closes the section. The highlighted comment is marked by
//! a faint background over its lines, padding included, which the detail paints (it knows
//! which lines are the comment's), and it comes into sight when the highlight has just
//! moved to it.

use chrono::{Local, NaiveDate};
use nudo_core::model::{Comment, CommentId, Rgb, Task};
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::detail_question::{self, ButtonAt};
use super::detail_section::{BUTTON_RIGHT, SECTION_LEAD, section_header};
use super::hyperlink::{self, Hyperlink};
use crate::tui::app::frame_map::DetailButton;
use crate::tui::app::{CommentAnchor, DetailItem};
use crate::tui::shared::comment_rights::CommentRights;
use crate::tui::shared::dates;
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::text::{Join, to_u16, truncate};
use crate::tui::shared::theme::Theme;
use crate::tui::view::markdown_cache;

/// Between a comment's author and its date.
const SEPARATOR: &str = " · ";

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
    /// The detail line of the rule that closes the section, when it has one.
    pub closing: Option<usize>,
}

/// The comments of the open task, as [`comment_lines`] lays them out.
pub(super) struct CommentsProps<'a> {
    pub task: &'a Task,
    pub today: NaiveDate,
    pub theme: Theme,
    /// The subtask or comment the keys act on.
    pub highlighted: Option<DetailItem>,
    /// The option picked for an open question, not sent yet.
    pub picked: Option<(CommentId, usize)>,
    /// What the user may do with the comments.
    pub rights: CommentRights,
    /// The short ids that name another task, drawn as links.
    pub refs: &'a TaskRefs,
    /// Whether Nerd Font icons are shown.
    pub icons: bool,
}

/// The task's comments, oldest first, the newest at the end, on lines `width` columns wide, under a tab, each one
/// between two lines of padding, then a rule with a button that adds a comment, to go from
/// the detail's line `first` on. Each line comes with the comment it shows, if any; the
/// tab's lines show the button that adds a comment when it fits. Where the buttons are, and
/// the line of the closing rule, come back with them.
pub(super) fn comment_lines(props: &CommentsProps, width: usize, first: usize) -> LaidComments {
    let comments = props.task.threaded_comments();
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
    // The padding above the first comment is the gap under the tab.
    let gap = usize::from(!comments.is_empty());
    let kept = header.lines.len().saturating_sub(gap);
    lines.extend(header.lines.into_iter().take(kept).map(|line| (line, item)));
    let mut buttons: Vec<ButtonSpot> = (header.button.into_iter())
        .map(|(line, width)| ButtonSpot {
            line: first + at + line,
            right: BUTTON_RIGHT,
            width,
            kind: DetailButton::Add,
        })
        .collect();
    let mut links = Vec::new();
    for &comment in &comments {
        let item = Some(DetailItem::Comment(comment.id));
        let (rows, comment_links, spots) = one_comment(props, comment, width);
        let ids = hyperlink::count(&links);
        let row = first + lines.len();
        links.extend(comment_links.into_iter().map(|l| l.shifted(row, 0, ids)));
        buttons.extend(
            spots
                .into_iter()
                .map(|(kind, at, right, width)| ButtonSpot {
                    line: row + at,
                    right,
                    width,
                    kind,
                }),
        );
        lines.extend(rows.into_iter().map(|(line, join)| ((line, join), item)));
    }
    let mut closing = None;
    if !comments.is_empty()
        && let Some((blank, line, width)) = closing_button(width, props.theme)
    {
        lines.push(((blank, Join::Break), None));
        buttons.push(ButtonSpot {
            line: first + lines.len(),
            right: BUTTON_RIGHT,
            width,
            kind: DetailButton::Add,
        });
        closing = Some(first + lines.len());
        // The rule is layout: copying leaves the line out.
        lines.push(((line, Join::Layout), None));
    }
    LaidComments {
        lines,
        buttons,
        links,
        closing,
    }
}

/// Leaves one button that adds a comment in sight: when the tab's and the one that closes
/// the section both show in `inner`, scrolled from line `scroll`, the closing one goes, its
/// line blanked (it keeps its row, so nothing moves) and its spot dropped from `buttons`. It
/// shows once the tab has scrolled away.
pub(super) fn one_add_button(
    mut buttons: Vec<ButtonSpot>,
    inner: Rect,
    scroll: usize,
    buf: &mut Buffer,
) -> Vec<ButtonSpot> {
    let shown = |b: &ButtonSpot| (scroll..scroll + usize::from(inner.height)).contains(&b.line);
    let adds: Vec<usize> = (0..buttons.len())
        .filter(|&i| buttons[i].kind == DetailButton::Add)
        .collect();
    if let [tab, closing] = adds[..]
        && shown(&buttons[tab])
        && shown(&buttons[closing])
    {
        let y = inner.y + to_u16(buttons[closing].line - scroll);
        for x in inner.left()..inner.right() {
            buf[(x, y)].reset();
        }
        buttons.remove(closing);
    }
    buttons
}

/// The comment at the top of the screen that shows from line `scroll` of a detail whose
/// lines show `ids`, with the line it starts at: `None` while the first comment is not at or
/// above the top (the tab, or the text above it, is what the reader has in sight). With the
/// screen under the last comment, the last one.
pub(super) fn anchor_at(ids: &[Option<DetailItem>], scroll: usize) -> Option<CommentAnchor> {
    let comment = |item: &Option<DetailItem>| match item {
        Some(DetailItem::Comment(id)) => Some(*id),
        _ => None,
    };
    let first = ids.iter().position(|item| comment(item).is_some())?;
    if scroll < first {
        return None;
    }
    let below = ids.iter().skip(scroll).find_map(comment);
    let id = below.or_else(|| ids.iter().rev().find_map(comment))?;
    let line = ids.iter().position(|item| comment(item) == Some(id))?;
    Some(CommentAnchor {
        comment: id,
        line,
        scroll,
    })
}

/// `scroll` moved as far as its `anchor` comment has since moved in `ids`, so that what the
/// reader sees stays on the same rows when comments come in above it. Nothing moves when the
/// scroll is not the one the anchor was taken at (the reader scrolled), when the highlight is
/// being brought into sight (`reveal`: a comment added here is shown at the top), or when
/// the comment is gone.
pub(super) fn keep_anchor(
    scroll: usize,
    anchor: Option<CommentAnchor>,
    reveal: bool,
    ids: &[Option<DetailItem>],
) -> usize {
    let Some(anchor) = anchor.filter(|a| a.scroll == scroll && !reveal) else {
        return scroll;
    };
    let item = Some(DetailItem::Comment(anchor.comment));
    let Some(line) = ids.iter().position(|id| *id == item) else {
        return scroll;
    };
    (scroll + line).saturating_sub(anchor.line)
}

/// An empty line and a rule across the next one, like the tab's without the tab, with the
/// button that adds a comment on it near its right end, closing the section; and the columns
/// the button takes. `None` when it does not fit.
fn closing_button(width: usize, theme: Theme) -> Option<(Line<'static>, Line<'static>, usize)> {
    let button = fl!("tui-comment-button");
    // A space on each side of the button, and the rule's end after it.
    let room = width
        .checked_sub(button.width() + 2 + BUTTON_RIGHT - 1)
        .filter(|room| *room > 0)?;
    let rule = theme.dim();
    let line = Line::from(vec![
        Span::styled(format!("{} ", "─".repeat(room)), rule),
        Span::styled(button.clone(), Style::new().fg(theme.accent())),
        Span::styled(" ─", rule),
    ]);
    Some((Line::raw(""), line, button.width()))
}

/// Soft colors an author's name is drawn in on a dark terminal, each author always the same
/// one.
const AUTHOR_COLORS: [Rgb; 6] = [
    Rgb::new(229, 140, 120),
    Rgb::new(130, 190, 120),
    Rgb::new(220, 180, 90),
    Rgb::new(120, 170, 230),
    Rgb::new(190, 140, 220),
    Rgb::new(100, 200, 200),
];

/// The same hues, deeper, for a light terminal: each is at least 4.5:1 against white, where
/// the soft ones are barely 2:1.
const AUTHOR_COLORS_LIGHT: [Rgb; 6] = [
    Rgb::new(203, 69, 39),
    Rgb::new(71, 128, 62),
    Rgb::new(144, 109, 31),
    Rgb::new(38, 115, 207),
    Rgb::new(157, 81, 202),
    Rgb::new(45, 127, 127),
];

/// The color of `author`'s name: one of [`AUTHOR_COLORS`], or of [`AUTHOR_COLORS_LIGHT`] on a
/// light terminal, picked by an FNV-1a hash of the trimmed name.
fn author_color(author: &str, light: bool) -> Rgb {
    let hash = author.trim().bytes().fold(0x811c_9dc5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    let palette = if light {
        &AUTHOR_COLORS_LIGHT
    } else {
        &AUTHOR_COLORS
    };
    palette[hash as usize % palette.len()]
}

/// The lines that head a comment, `width` columns wide: the author in bold in its own color
/// and the date dim, and the buttons that edit and delete it at the right end when they fit
/// with the whole date, in the accent color. All on one line when it fits; else the author
/// has a line of its own, cut with an ellipsis if need be, and the date and the buttons go on
/// the next. The author is cleaned of control characters (ADR 0040), and left out when empty.
fn byline_lines(
    props: &CommentsProps,
    comment: &Comment,
    at: &str,
    width: usize,
) -> (Vec<Line<'static>>, Vec<ButtonAt>) {
    let theme = props.theme;
    // An icon takes a column and is followed by a space, which the font may need. Reply
    // is the last, at the right edge.
    let glyphs = if props.icons {
        [
            super::icons::EDIT,
            super::icons::DELETE,
            super::icons::REPLY,
        ]
        .map(|icon| format!("{icon} "))
    } else {
        ["✎", "✕", "↩"].map(str::to_string)
    };
    let kinds = [
        (DetailButton::Edit(comment.id), props.rights.edits(comment)),
        (
            DetailButton::Delete(comment.id),
            props.rights.deletes(comment),
        ),
        (DetailButton::Reply(comment.id), true),
    ];
    let offered: Vec<_> = (glyphs.into_iter().zip(kinds))
        .filter_map(|(glyph, (kind, may))| may.then_some((glyph, kind)))
        .collect();
    let buttons = offered.iter().map(|(g, _)| g.width() + GAP).sum::<usize>() - GAP;
    let author: String = comment.author.chars().filter(|c| !c.is_control()).collect();
    let author = author.trim();
    let author_style = Style::new()
        .bold()
        .fg(theme.rgb_color(author_color(&comment.author, theme.is_light())));
    let whole = author.width() + SEPARATOR.width() + at.width() + GAP + buttons;
    let (mut lines, mut spans) = if author.is_empty() {
        (Vec::new(), vec![Span::styled(at.to_string(), theme.dim())])
    } else if whole <= width {
        let spans = vec![
            Span::styled(author.to_string(), author_style),
            Span::styled(format!("{SEPARATOR}{at}"), theme.dim()),
        ];
        (Vec::new(), spans)
    } else {
        // Too narrow for it all: the author has a line of its own, the date and the buttons
        // the next one.
        let name = Line::from(Span::styled(truncate(author, width), author_style));
        (vec![name], vec![Span::styled(at.to_string(), theme.dim())])
    };
    let line = lines.len();
    let used: usize = spans.iter().map(|s| s.content.width()).sum();
    let mut spots = Vec::new();
    if used + GAP + buttons <= width {
        let button = Style::new().fg(theme.accent());
        spans.push(Span::raw(" ".repeat(width - used - buttons)));
        // Columns from the right edge to the end of the button being placed.
        let mut right = buttons;
        for (n, (glyph, kind)) in offered.into_iter().enumerate() {
            if n > 0 {
                spans.push(Span::raw(" ".repeat(GAP)));
                right -= GAP;
            }
            let w = glyph.width();
            right -= w;
            spots.push((kind, line, right, w));
            spans.push(Span::styled(glyph, button));
        }
    }
    lines.push(Line::from(spans));
    (lines, spots)
}

/// What one comment is made of: its lines, the links in them the terminal can open and
/// where its buttons are, by the line of the comment they are on.
type OneComment = (Vec<(Line<'static>, Join)>, Vec<Hyperlink>, Vec<ButtonAt>);

/// A comment: a line of padding, its byline, a dashed rule, its body and a line of
/// padding. The padding is layout, and the rule too, so that copying leaves them out.
fn one_comment(props: &CommentsProps, comment: &Comment, width: usize) -> OneComment {
    let moment = dates::moment(comment.created_at.with_timezone(&Local), props.today);
    let at = format!("{moment}{SEPARATOR}{}", comment.short_id());
    let (byline, spots) = byline_lines(props, comment, &at, width);
    // The byline starts after the line of padding.
    let mut spots: Vec<ButtonAt> = (spots.into_iter())
        .map(|(kind, line, right, w)| (kind, line + 1, right, w))
        .collect();
    let rule = Line::styled("╌".repeat(width), Style::new().fg(props.theme.separator()));
    let mut lines = vec![(Line::raw(""), Join::Layout)];
    lines.extend(byline.into_iter().map(|line| (line, Join::Break)));
    let header = detail_question::reply_header(comment, props.task, width, props.theme);
    lines.extend(header.map(|line| (line, Join::Break)));
    lines.push((rule, Join::Layout));
    let body = markdown_cache::render_rows(&comment.body_md, width, props.theme, props.refs);
    let links = (body.links.iter())
        .map(|link| link.clone().shifted(lines.len(), 0, 0))
        .collect();
    lines.extend(body.rows.iter().cloned());
    let picked = (props.picked)
        .filter(|(question, _)| *question == comment.id)
        .map(|(_, option)| option);
    let question =
        detail_question::question_rows(comment, props.task, (width, picked), props.theme);
    spots.extend(
        (question.buttons.into_iter())
            .map(|(kind, line, right, w)| (kind, lines.len() + line, right, w)),
    );
    lines.extend(question.lines.into_iter().map(|line| (line, Join::Break)));
    lines.push((Line::raw(""), Join::Layout));
    (lines, links, spots)
}

/// Gives the highlighted comment, if it is one, a background over its lines, a cell of the
/// detail's margin on each side included (the right one only when it is blank). `items` says
/// which comment each line of `inner` shows, from the top. A cell that has a background of
/// its own keeps it. The background is the theme's `comment_selected`.
pub(super) fn paint_highlight<'a>(
    inner: Rect,
    highlighted: Option<DetailItem>,
    items: impl Iterator<Item = &'a Option<DetailItem>>,
    theme: Theme,
    buf: &mut Buffer,
) {
    let Some(item @ DetailItem::Comment(_)) = highlighted else {
        return;
    };
    let (left, bg) = (inner.x.saturating_sub(1), theme.comment_selected());
    let right = inner.right().min(buf.area.right().saturating_sub(1));
    for (y, _) in (inner.top()..inner.bottom())
        .zip(items)
        .filter(|(_, shown)| **shown == Some(item))
    {
        for x in left..=right {
            let cell = &mut buf[(x, y)];
            let margin = x < inner.x || x >= inner.right();
            if cell.bg == Cell::EMPTY.bg && (!margin || cell.symbol() == " ") {
                cell.set_bg(bg);
            }
        }
    }
}

impl ButtonSpot {
    pub(super) fn new(line: usize, right: usize, width: usize, kind: DetailButton) -> Self {
        Self {
            line,
            right,
            width,
            kind,
        }
    }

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

    use super::super::icons;
    use super::super::row_layout::testing::task;
    use super::*;

    fn text(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    fn props(t: &Task, icons: bool, highlighted: Option<DetailItem>) -> CommentsProps<'_> {
        CommentsProps {
            task: t,
            today: "2026-10-19".parse().unwrap(),
            theme: Theme::default(),
            highlighted,
            picked: None,
            rights: CommentRights::default(),
            refs: Box::leak(Box::default()),
            icons,
        }
    }

    #[test]
    fn a_comment_is_padding_a_byline_a_rule_and_its_body_with_no_margin() {
        let mut t = task(1, "task", None);
        let id = CommentId::now_v7();
        t.comments = vec![Comment {
            id,
            task_id: t.id,
            body_md: "see [site](https://example.com)".into(),
            author: "ana".into(),
            created_at: t.created_at,
            ..Comment::default()
        }];
        let laid = comment_lines(&props(&t, false, None), 40, 10);
        // A blank line and the tab of the header (two lines) come first: the padding of the
        // comment is the gap under the tab.
        let rows = &laid.lines[3..8];
        assert_eq!(rows.len(), 5, "padding, byline, rule, body and padding");
        let [above, byline, rule, body, below] = [0, 1, 2, 3, 4].map(|i| &rows[i]);
        assert_eq!((above.0.1, below.0.1), (Join::Layout, Join::Layout));
        assert_eq!(text(&above.0.0), "");
        assert_eq!(text(&below.0.0), "");
        assert!(
            text(&byline.0.0).starts_with("ana · "),
            "{:?}",
            text(&byline.0.0)
        );
        assert_eq!(byline.0.1, Join::Break);
        assert_eq!(rule.0.1, Join::Layout);
        assert_eq!(text(&rule.0.0), "╌".repeat(40));
        assert_eq!(rule.0.0.style.fg, Some(Theme::default().separator()));
        assert!(text(&body.0.0).starts_with("see "), "{:?}", text(&body.0.0));
        let item = Some(DetailItem::Comment(id));
        assert!(
            rows.iter().all(|r| r.1 == item),
            "all tagged with the comment"
        );
        let link = &laid.links[0];
        assert_eq!(link.row, 10 + 3 + 3);
        assert_eq!(link.cols.start, "see ".len());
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
                ..Comment::default()
            })
            .collect();
        t
    }

    fn laid(t: &Task, width: usize, highlighted: Option<DetailItem>) -> LaidComments {
        comment_lines(&props(t, false, highlighted), width, 0)
    }

    fn moment_of(t: &Task) -> String {
        let at = t.comments[0].created_at.with_timezone(&Local);
        dates::moment(at, "2026-10-19".parse().unwrap())
    }

    #[test]
    fn two_comments_are_split_by_their_padding_alone() {
        let t = commented(&["ana", "bo"], &["one", "two"]);
        let laid = laid(&t, 40, None);
        let texts: Vec<_> = laid.lines.iter().map(|((l, _), _)| text(l)).collect();
        // Blank, tab (2), then each comment: padding, byline, rule, body, padding.
        assert_eq!(
            texts.len(),
            3 + 5 + 5 + 2,
            "and the closing button's two lines"
        );
        assert_eq!(texts[7], "");
        assert_eq!(texts[8], "");
        let rules = texts.iter().filter(|t| t.starts_with('╌')).count();
        assert_eq!(rules, 2, "one under each byline, none between comments");
        // Oldest first: the first comment comes before the second.
        assert_eq!(laid.lines[3].1, Some(DetailItem::Comment(t.comments[0].id)));
        assert_eq!(laid.lines[8].1, Some(DetailItem::Comment(t.comments[1].id)));
    }

    #[test]
    fn the_byline_has_the_author_in_color_bold_and_the_date_dim() {
        let t = commented(&["ana"], &["one"]);
        let laid = laid(&t, 40, None);
        let byline = &laid.lines[4].0.0;
        let theme = Theme::default();
        let author = &byline.spans[0];
        assert_eq!(author.content, "ana");
        assert_eq!(
            author.style.fg,
            Some(theme.rgb_color(author_color("ana", false)))
        );
        assert!(
            author
                .style
                .add_modifier
                .contains(ratatui::style::Modifier::BOLD)
        );
        assert_eq!(byline.spans[1].style, theme.dim());
        assert!(byline.spans[1].content.starts_with(" · "));
        assert!(byline.spans.iter().all(|s| s.style.bg.is_none()), "no band");
        assert_eq!(byline.width(), 40);
        let buttons: Vec<_> = byline
            .spans
            .iter()
            .filter(|s| s.style.fg == Some(theme.accent()))
            .collect();
        assert_eq!(buttons.len(), 3);
    }

    #[test]
    fn an_author_always_has_the_same_color_and_some_differ() {
        for light in [false, true] {
            assert_eq!(author_color("ana", light), author_color("ana", light));
            assert_eq!(author_color("ana", light), author_color("  ana ", light));
        }
        assert!(AUTHOR_COLORS.contains(&author_color("ana", false)));
        assert!(AUTHOR_COLORS_LIGHT.contains(&author_color("ana", true)));
        let names = ["ana", "bo", "carlos", "diana", "eva", "fran", "gus", "hugo"];
        let colors: std::collections::HashSet<_> =
            names.iter().map(|n| author_color(n, false)).collect();
        assert!(colors.len() > 1, "{colors:?}");
        // The same author is the same hue, the same index of both palettes.
        for name in names {
            let at = |palette: &[Rgb; 6], light| {
                palette.iter().position(|c| *c == author_color(name, light))
            };
            assert_eq!(at(&AUTHOR_COLORS, false), at(&AUTHOR_COLORS_LIGHT, true));
        }
    }

    /// WCAG contrast ratio between two colors.
    fn contrast(a: Rgb, b: Rgb) -> f64 {
        let luminance = |c: Rgb| {
            let [r, g, b] = c.channels().map(|v| {
                let v = f64::from(v) / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_author_color_reads_on_its_terminal() {
        for color in AUTHOR_COLORS_LIGHT {
            assert!(contrast(color, Rgb::WHITE) >= 4.5, "{color:?} on white");
        }
        let dark = Rgb::new(0x1e, 0x1e, 0x1e);
        for color in AUTHOR_COLORS {
            assert!(contrast(color, dark) >= 4.5, "{color:?} on #1e1e1e");
        }
    }

    #[test]
    fn a_light_terminal_gets_the_deeper_colors() {
        let t = commented(&["ana"], &["one"]);
        let mut p = props(&t, false, None);
        p.theme = Theme::new(true, true);
        let laid = comment_lines(&p, 40, 0);
        let fg = laid.lines[4].0.0.spans[0].style.fg;
        assert_eq!(fg, Some(p.theme.rgb_color(author_color("ana", true))));
        assert_ne!(fg, Some(p.theme.rgb_color(author_color("ana", false))));
    }

    #[test]
    fn without_truecolor_the_author_color_is_one_of_the_256() {
        let t = commented(&["ana"], &["one"]);
        let mut p = props(&t, false, None);
        p.theme = Theme::new(false, false);
        let laid = comment_lines(&p, 40, 0);
        assert!(matches!(
            laid.lines[4].0.0.spans[0].style.fg,
            Some(ratatui::style::Color::Indexed(_))
        ));
    }

    #[test]
    fn fallback_buttons_are_a_pencil_a_cross_and_a_reply_arrow_on_the_byline() {
        let t = commented(&["ana"], &["one"]);
        let date = moment_of(&t);
        let wide = laid(&t, 40, None);
        let byline = text(&wide.lines[4].0.0);
        assert!(
            byline.starts_with(&format!("ana{SEPARATOR}{date}")),
            "{byline:?}"
        );
        let gap = " ".repeat(GAP);
        assert!(byline.ends_with(&format!("✎{gap}✕{gap}↩")), "{byline:?}");
        assert_eq!(byline.width(), 40);
        let id = t.comments[0].id;
        let buttons: Vec<_> = wide
            .buttons
            .iter()
            .filter(|b| b.kind != DetailButton::Add)
            .collect();
        // The buttons are on the byline's row, the reply one at the edge.
        assert!(buttons.iter().all(|b| b.line == 4));
        let spots: Vec<_> = buttons.iter().map(|b| (b.kind, b.right, b.width)).collect();
        assert_eq!(
            spots,
            [
                (DetailButton::Edit(id), 2 + 2 * GAP, 1),
                (DetailButton::Delete(id), 1 + GAP, 1),
                (DetailButton::Reply(id), 0, 1)
            ]
        );
    }

    #[test]
    fn an_author_that_does_not_fit_beside_the_date_has_a_line_of_its_own() {
        let author = "a very long author name";
        let t = commented(&[author], &["one"]);
        let date = moment_of(&t);
        let two = laid(&t, 30, None);
        let texts: Vec<_> = two.lines.iter().map(|((l, _), _)| text(l)).collect();
        // Blank, tab (2), padding, then the author alone and the date with the buttons.
        assert_eq!(texts[4], author);
        assert!(texts[5].starts_with(&date), "{texts:?}");
        // The date and the short id are all that is left beside the separator.
        assert_eq!(texts[5].matches(SEPARATOR).count(), 1, "{texts:?}");
        assert!(texts[5].contains(&t.comments[0].short_id()), "{texts:?}");
        let gap = " ".repeat(GAP);
        assert!(texts[5].ends_with(&format!("✎{gap}✕{gap}↩")), "{texts:?}");
        assert!(texts[6].starts_with('╌'), "the rule under both: {texts:?}");
        assert!(
            two.buttons
                .iter()
                .filter(|b| b.kind != DetailButton::Add)
                .all(|b| b.line == 5)
        );
        // Both lines are the comment's, so a click on either highlights it.
        assert_eq!(two.lines[4].1, Some(DetailItem::Comment(t.comments[0].id)));
        assert_eq!(two.lines[5].1, two.lines[4].1);

        // Longer than the line itself: the author is cut, the date stays whole.
        let cut = laid(&t, 12, None);
        let name = text(&cut.lines[4].0.0);
        assert!(name.ends_with('…') && name.width() == 12, "{name:?}");
        assert!(text(&cut.lines[5].0.0).starts_with(&date));
    }

    #[test]
    fn too_narrow_for_the_buttons_beside_the_date_the_byline_has_none() {
        let t = commented(&["ana"], &["one"]);
        let date = moment_of(&t);
        let narrow = laid(&t, date.width() + 3, None);
        let byline = text(&narrow.lines[5].0.0);
        assert!(byline.starts_with(&date), "{byline:?}");
        assert!(!byline.contains('✎') && !byline.contains('✕'), "{byline:?}");
        assert!(narrow.buttons.iter().all(|b| b.kind == DetailButton::Add));
    }

    #[test]
    fn with_icons_the_buttons_are_a_pencil_a_trash_can_and_a_reply_each_before_a_space() {
        let t = commented(&["ana"], &["one"]);
        let laid = comment_lines(&props(&t, true, None), 40, 0);
        let byline = text(&laid.lines[4].0.0);
        let gap = " ".repeat(GAP);
        let tail = format!(
            "{} {gap}{} {gap}{} ",
            icons::EDIT,
            icons::DELETE,
            icons::REPLY
        );
        assert!(byline.ends_with(&tail), "{byline:?}");
        assert_eq!(byline.width(), 40);
        let buttons: Vec<_> = laid
            .buttons
            .iter()
            .filter(|b| b.kind != DetailButton::Add)
            .collect();
        assert_eq!((buttons[2].right, buttons[2].width), (0, 2));
        assert_eq!((buttons[1].right, buttons[1].width), (2 + GAP, 2));
        assert_eq!((buttons[0].right, buttons[0].width), (4 + 2 * GAP, 2));
    }

    #[test]
    fn the_add_button_closes_the_comments_only_when_there_are_some() {
        let t = commented(&["ana"], &["one"]);
        let with = laid(&t, 30, None);
        let (last, item) = with.lines.last().unwrap();
        // A rule like the tab's, without the tab, with the button near its right end.
        let closing_line = text(&last.0);
        assert!(closing_line.starts_with('─'), "{closing_line:?}");
        assert!(closing_line.ends_with("─ + comment ─"), "{closing_line:?}");
        assert_eq!(closing_line.width(), 30);
        assert_eq!(last.1, Join::Layout, "the rule is not copied");
        assert_eq!(*item, None);
        assert_eq!(text(&with.lines[with.lines.len() - 2].0.0).trim(), "");
        let closing = with.buttons.last().unwrap();
        assert_eq!(closing.line, with.lines.len() - 1);
        assert_eq!(closing.kind, DetailButton::Add);
        assert_eq!(
            (closing.right, closing.width),
            (BUTTON_RIGHT, "+ comment".len())
        );
        let none = laid(&commented(&[], &[]), 30, None);
        assert_eq!(none.lines.len(), 4, "a blank line and the tab");
        assert_eq!(none.buttons.len(), 1, "the header's");
    }

    #[test]
    fn the_highlight_paints_the_lines_of_the_comment_and_its_margin_cells() {
        use ratatui::buffer::Buffer;
        let inner = Rect::new(1, 0, 6, 4);
        let area = Rect::new(0, 0, 9, 4);
        let mut buf = Buffer::empty(area);
        buf[(3, 1)].set_bg(ratatui::style::Color::Indexed(9));
        buf[(7, 2)].set_symbol("x");
        let bg = Theme::default().comment_selected();
        let (a, b) = (
            DetailItem::Comment(CommentId::now_v7()),
            DetailItem::CommentButton,
        );
        let items = [None, Some(a), Some(a), Some(b)];
        paint_highlight(inner, Some(a), items.iter(), Theme::default(), &mut buf);
        for x in 0..9 {
            assert_eq!(buf[(x, 0)].bg, ratatui::style::Color::Reset, "other line");
            assert_eq!(buf[(x, 3)].bg, ratatui::style::Color::Reset, "other line");
        }
        assert_eq!(buf[(0, 1)].bg, bg, "left margin");
        assert_eq!(buf[(7, 1)].bg, bg, "right margin");
        assert_eq!(
            buf[(3, 1)].bg,
            ratatui::style::Color::Indexed(9),
            "own background kept"
        );
        assert_eq!(
            buf[(7, 2)].bg,
            ratatui::style::Color::Reset,
            "text in the margin kept off"
        );
        assert_eq!(
            buf[(8, 1)].bg,
            ratatui::style::Color::Reset,
            "only one cell"
        );
    }

    fn comment_at(n: u128) -> DetailItem {
        DetailItem::Comment(CommentId::from_uuid(uuid::Uuid::from_u128(n)))
    }

    #[test]
    fn the_anchor_is_the_first_comment_at_or_below_the_top_of_the_screen() {
        let (a, b) = (Some(comment_at(1)), Some(comment_at(2)));
        let ids = [None, None, a, a, None, b, b];
        // The text above the first comment is what the reader has in sight.
        assert_eq!(anchor_at(&ids, 1), None);
        assert_eq!(anchor_at(&[None, None], 0), None, "no comments at all");
        let at = |scroll: usize| anchor_at(&ids, scroll).map(|a| (a.comment, a.line, a.scroll));
        let id = |n| CommentId::from_uuid(uuid::Uuid::from_u128(n));
        assert_eq!(at(2), Some((id(1), 2, 2)));
        // In the gap between two comments, the next one is.
        assert_eq!(at(4), Some((id(2), 5, 4)));
        // Under the last one, the last one.
        assert_eq!(at(7), Some((id(2), 5, 7)));
    }

    fn anchor(n: u128, line: usize, scroll: usize) -> CommentAnchor {
        CommentAnchor {
            comment: CommentId::from_uuid(uuid::Uuid::from_u128(n)),
            line,
            scroll,
        }
    }

    #[test]
    fn the_scroll_follows_its_comment_when_it_moves() {
        let a = Some(comment_at(1));
        // New lines came in above it: it was at line 4, it is at line 7.
        let ids = [None, None, None, None, None, None, None, a];
        assert_eq!(keep_anchor(4, Some(anchor(1, 4, 4)), false, &ids), 7);
        // Lines went away above it (a comment deleted, the notes shrunk): it moves up.
        let ids = [None, None, a];
        assert_eq!(keep_anchor(4, Some(anchor(1, 4, 4)), false, &ids), 2);
        // The scroll cannot go below the top.
        assert_eq!(keep_anchor(1, Some(anchor(1, 4, 1)), false, &ids), 0);
    }

    #[test]
    fn the_scroll_stays_when_it_is_not_the_anchors_or_a_reveal_or_the_comment_is_gone() {
        let a = Some(comment_at(1));
        let ids = [None, None, None, None, None, None, None, a];
        // The reader scrolled since the anchor was taken.
        assert_eq!(keep_anchor(5, Some(anchor(1, 4, 4)), false, &ids), 5);
        // A comment brought into sight is shown where the reveal puts it.
        assert_eq!(keep_anchor(4, Some(anchor(1, 4, 4)), true, &ids), 4);
        // The comment is not in the detail any more.
        assert_eq!(keep_anchor(4, Some(anchor(2, 4, 4)), false, &ids), 4);
        assert_eq!(keep_anchor(4, None, false, &ids), 4);
    }
}
