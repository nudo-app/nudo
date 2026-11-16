//! Where the links are among the lines of the detail, the ones to other tasks and the web,
//! mail and file links alike, so that the mouse can tell when it is over one and the keys
//! can choose one, which shows reversed.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use unicode_width::UnicodeWidthStr;

use super::hyperlink::Hyperlink;
use crate::tui::app::select::{Link, LinkPiece, LinkTo};
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::text::{Join, to_u16};

/// Whether a span is drawn as a link: underlined in the accent color, as the Markdown
/// renderer draws the short ids it knows and bare URLs. The address beside a Markdown link
/// is underlined too, but dim: a short id there is not a task link.
fn is_task_link(style: Style, task_link: Style) -> bool {
    style.fg == task_link.fg && style.add_modifier.contains(task_link.add_modifier)
}

/// The links in `lines`, laid out as the detail draws them, in reading order: the
/// `hyperlinks`, each with all its pieces, and every span drawn as a link (see
/// [`is_task_link`]) whose text is a short id `refs` knows, unless it is the text of one of
/// the `hyperlinks`, which lead where they were written to. Columns are counted as
/// [`TextRow`] counts them, so a link's columns are the cells the text selection sees. A
/// short id is never cut by wrapping, as words wrap whole.
///
/// [`TextRow`]: crate::tui::app::select::TextRow
pub(super) fn links_in(
    lines: &[(Line<'static>, Join)],
    refs: &TaskRefs,
    hyperlinks: &[Hyperlink],
    task_link: Style,
) -> Vec<Link> {
    let mut links = web_links(hyperlinks);
    if !refs.is_empty() {
        links.extend(task_links(lines, refs, hyperlinks, task_link));
    }
    links.sort_by_key(|link| {
        let first = link.first();
        (first.row, first.from)
    });
    links
}

/// The `hyperlinks`, one link for all the pieces of each.
fn web_links(hyperlinks: &[Hyperlink]) -> Vec<Link> {
    let mut links: Vec<(usize, Link)> = Vec::new();
    for h in hyperlinks {
        let piece = LinkPiece {
            row: h.row,
            from: h.cols.start,
            to: h.cols.end,
        };
        match links.iter_mut().find(|(id, _)| *id == h.id) {
            Some((_, link)) => link.pieces.push(piece),
            None => links.push((
                h.id,
                Link {
                    pieces: vec![piece],
                    to: LinkTo::Url(h.url.clone()),
                },
            )),
        }
    }
    links
        .into_iter()
        .map(|(_, mut link)| {
            link.pieces.sort_by_key(|p| (p.row, p.from));
            link
        })
        .collect()
}

/// The short ids in `lines` drawn as links that `refs` knows and that are not the text of
/// one of the `hyperlinks`; see [`links_in`].
fn task_links(
    lines: &[(Line<'static>, Join)],
    refs: &TaskRefs,
    hyperlinks: &[Hyperlink],
    task_link: Style,
) -> Vec<Link> {
    let mut links = Vec::new();
    for (row, (line, _)) in lines.iter().enumerate() {
        let mut col = 0;
        for span in &line.spans {
            let width: usize = span
                .styled_graphemes(Style::new())
                .map(|g| g.symbol.width())
                .sum();
            let task = refs.get(&span.content);
            let hyper =
                |h: &Hyperlink| h.row == row && h.cols.start < col + width && col < h.cols.end;
            let task = task.filter(|_| !hyperlinks.iter().any(hyper));
            if let Some(task) = task.filter(|_| is_task_link(span.style, task_link)) {
                links.push(Link {
                    pieces: vec![LinkPiece {
                        row,
                        from: col,
                        to: col + width,
                    }],
                    to: LinkTo::Task(task),
                });
            }
            col += width;
        }
    }
    links
}

/// The first visible line that brings the start of `link` into sight from `scroll`, moving
/// as little as it can, in a detail `height` lines high.
pub(super) fn reveal(scroll: usize, link: &Link, height: usize) -> usize {
    let row = link.first().row;
    if row < scroll {
        row
    } else if row >= scroll + height {
        row + 1 - height.max(1)
    } else {
        scroll
    }
}

/// Shows the chosen `link` reversed, every piece of it that is on screen: the detail's
/// text is in `inner`, scrolled to `scroll`.
pub(super) fn reverse(link: &Link, inner: Rect, scroll: usize, buf: &mut Buffer) {
    for piece in &link.pieces {
        let Some(y) = piece.row.checked_sub(scroll) else {
            continue;
        };
        if y >= usize::from(inner.height) {
            continue;
        }
        for col in piece.from..piece.to.min(usize::from(inner.width)) {
            let cell = &mut buf[(inner.x + to_u16(col), inner.y + to_u16(y))];
            cell.set_style(cell.style().add_modifier(Modifier::REVERSED));
        }
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::TaskId;
    use ratatui::text::Span;
    use uuid::Uuid;

    use super::*;
    use crate::tui::shared::theme::Theme;
    use crate::tui::tests::fixture::open_url;

    fn link_style() -> Style {
        Theme::default().markdown().task_link
    }

    fn task_link(row: usize, from: usize, to: usize, task: TaskId) -> Link {
        Link {
            pieces: vec![LinkPiece { row, from, to }],
            to: LinkTo::Task(task),
        }
    }

    fn hyperlink(row: usize, cols: std::ops::Range<usize>, id: usize, url: &str) -> Hyperlink {
        Hyperlink {
            row,
            cols,
            id,
            url: open_url(url),
        }
    }

    #[test]
    fn only_underlined_short_ids_that_name_a_task_are_links() {
        let task = TaskId::from_uuid(Uuid::from_u128(1));
        let mut refs = TaskRefs::default();
        refs.insert("abc123", task);
        let link = Style::new().fg(Theme::default().accent()).underlined();
        let lines = vec![
            (Line::raw("no links here"), Join::Break),
            (
                Line::from(vec![
                    Span::raw("  é see "),
                    Span::styled("abc123", link),
                    Span::raw(" and "),
                    Span::raw("abc123"),
                    Span::styled("def456", link),
                    Span::styled("abc123", Style::new().fg(Theme::default().accent())),
                    Span::styled("abc123", Style::new().dark_gray().underlined()),
                ]),
                Join::Break,
            ),
        ];
        assert_eq!(
            links_in(&lines, &refs, &[], link_style()),
            [task_link(1, 8, 14, task)]
        );
        assert_eq!(
            links_in(&lines, &TaskRefs::default(), &[], link_style()),
            []
        );
    }

    #[test]
    fn a_short_id_that_is_the_text_of_a_hyperlink_is_not_a_task_link() {
        let task = TaskId::from_uuid(Uuid::from_u128(1));
        let mut refs = TaskRefs::default();
        refs.insert("abc123", task);
        let link = Style::new().fg(Theme::default().accent()).underlined();
        let line = Line::from(vec![
            Span::styled("abc123", link),
            Span::raw(" "),
            Span::styled("abc123", link),
        ]);
        let web = hyperlink(0, 0..6, 0, "https://example.com");
        assert_eq!(
            links_in(&[(line, Join::Break)], &refs, &[web], link_style()),
            [
                Link {
                    pieces: vec![LinkPiece {
                        row: 0,
                        from: 0,
                        to: 6
                    }],
                    to: LinkTo::Url(open_url("https://example.com")),
                },
                task_link(0, 7, 13, task),
            ]
        );
    }

    #[test]
    fn web_and_task_links_come_in_reading_order_a_wrapped_one_whole() {
        let task = TaskId::from_uuid(Uuid::from_u128(1));
        let mut refs = TaskRefs::default();
        refs.insert("abc123", task);
        let link = Style::new().fg(Theme::default().accent()).underlined();
        let lines = vec![
            (
                Line::from(vec![Span::raw("see "), Span::styled("abc123", link)]),
                Join::Break,
            ),
            (Line::raw("a long link"), Join::Break),
            (Line::raw("text"), Join::Break),
        ];
        let hyperlinks = [
            hyperlink(2, 0..4, 0, "https://example.com/long"),
            hyperlink(1, 2..11, 0, "https://example.com/long"),
            hyperlink(0, 0..3, 1, "mailto:a@example.com"),
        ];
        let links = links_in(&lines, &refs, &hyperlinks, link_style());
        let to: Vec<&LinkTo> = links.iter().map(|l| &l.to).collect();
        assert_eq!(
            to,
            [
                &LinkTo::Url(open_url("mailto:a@example.com")),
                &LinkTo::Task(task),
                &LinkTo::Url(open_url("https://example.com/long")),
            ]
        );
        let rows: Vec<usize> = links[2].pieces.iter().map(|p| p.row).collect();
        assert_eq!(rows, [1, 2], "top to bottom");
        assert_eq!(
            links_in(&lines, &TaskRefs::default(), &hyperlinks, link_style()).len(),
            2,
            "web links without any task to name"
        );
    }

    #[test]
    fn a_link_out_of_sight_scrolls_in_as_little_as_it_can() {
        let link = |row| task_link(row, 0, 6, TaskId::from_uuid(Uuid::from_u128(1)));
        assert_eq!(reveal(10, &link(4), 5), 4, "above");
        assert_eq!(reveal(10, &link(12), 5), 10, "in sight");
        assert_eq!(reveal(10, &link(20), 5), 16, "below");
    }

    #[test]
    fn only_a_chosen_link_on_screen_shows_reversed() {
        let link = task_link(3, 2, 8, TaskId::from_uuid(Uuid::from_u128(1)));
        let inner = Rect::new(1, 1, 6, 2);
        let mut buf = Buffer::empty(Rect::new(0, 0, 8, 4));
        reverse(&link, inner, 0, &mut buf);
        reverse(&link, inner, 4, &mut buf);
        let reversed = |buf: &Buffer, x, y| buf[(x, y)].modifier.contains(Modifier::REVERSED);
        assert!(
            !(0..8).any(|x| (0..4).any(|y| reversed(&buf, x, y))),
            "off screen"
        );
        reverse(&link, inner, 2, &mut buf);
        let row: Vec<bool> = (0..8).map(|x| reversed(&buf, x, 2)).collect();
        assert_eq!(
            row,
            [false, false, false, true, true, true, true, false],
            "from its column to the panel's edge"
        );
    }

    #[test]
    fn every_piece_of_a_wrapped_link_shows_reversed() {
        let link = Link {
            pieces: vec![
                LinkPiece {
                    row: 0,
                    from: 4,
                    to: 6,
                },
                LinkPiece {
                    row: 1,
                    from: 0,
                    to: 2,
                },
            ],
            to: LinkTo::Url(open_url("https://example.com")),
        };
        let inner = Rect::new(0, 0, 6, 2);
        let mut buf = Buffer::empty(inner);
        reverse(&link, inner, 0, &mut buf);
        let reversed: Vec<(u16, u16)> = (0..2)
            .flat_map(|y| (0..6).map(move |x| (x, y)))
            .filter(|&at| buf[at].modifier.contains(Modifier::REVERSED))
            .collect();
        assert_eq!(reversed, [(4, 0), (5, 0), (0, 1), (1, 1)]);
    }
}
