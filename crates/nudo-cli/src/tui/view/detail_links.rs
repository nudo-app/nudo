//! Where the links to other tasks are among the lines of the detail, so that the mouse
//! can tell when it is over one and the keys can choose one, which shows reversed.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use unicode_width::UnicodeWidthStr;

use super::hyperlink::Hyperlink;
use crate::tui::app::select::TaskLink;
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::text::{Join, to_u16};
use crate::tui::shared::theme::ACCENT;

/// Whether a span is drawn as a link: underlined in the accent color, as the Markdown
/// renderer draws the short ids it knows and bare URLs. The address beside a Markdown link
/// is underlined too, but dim: a short id there is not a task link.
fn is_task_link(style: Style) -> bool {
    style.fg == Some(ACCENT) && style.add_modifier.contains(Modifier::UNDERLINED)
}

/// The links in `lines`, laid out as the detail draws them: every span drawn as a link
/// (see [`is_task_link`]) whose text is a short id `refs` knows, unless it is the text of
/// one of the `hyperlinks`, which lead where they were written to. Columns are counted as
/// [`TextRow`] counts them, so a link's columns are the cells the text selection sees. A
/// short id is never cut by wrapping, as words wrap whole.
///
/// [`TextRow`]: crate::tui::app::select::TextRow
pub(super) fn links_in(
    lines: &[(Line<'static>, Join)],
    refs: &TaskRefs,
    hyperlinks: &[Hyperlink],
) -> Vec<TaskLink> {
    if refs.is_empty() {
        return Vec::new();
    }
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
            if let Some(task) = task.filter(|_| is_task_link(span.style)) {
                links.push(TaskLink {
                    row,
                    from: col,
                    to: col + width,
                    task,
                });
            }
            col += width;
        }
    }
    links
}

/// The first visible line that brings `link` into sight from `scroll`, moving as little as
/// it can, in a detail `height` lines high.
pub(super) fn reveal(scroll: usize, link: &TaskLink, height: usize) -> usize {
    if link.row < scroll {
        link.row
    } else if link.row >= scroll + height {
        link.row + 1 - height.max(1)
    } else {
        scroll
    }
}

/// Shows the chosen `link` reversed, if it is on screen: the detail's text is in `inner`,
/// scrolled to `scroll`.
pub(super) fn reverse(link: &TaskLink, inner: Rect, scroll: usize, buf: &mut Buffer) {
    let Some(y) = link.row.checked_sub(scroll) else {
        return;
    };
    if y >= usize::from(inner.height) {
        return;
    }
    for col in link.from..link.to.min(usize::from(inner.width)) {
        let cell = &mut buf[(inner.x + to_u16(col), inner.y + to_u16(y))];
        cell.set_style(cell.style().add_modifier(Modifier::REVERSED));
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::TaskId;
    use ratatui::text::Span;
    use uuid::Uuid;

    use super::*;

    #[test]
    fn only_underlined_short_ids_that_name_a_task_are_links() {
        let task = TaskId::from_uuid(Uuid::from_u128(1));
        let mut refs = TaskRefs::default();
        refs.insert("abc123", task);
        let link = Style::new().fg(ACCENT).underlined();
        let lines = vec![
            (Line::raw("no links here"), Join::Break),
            (
                Line::from(vec![
                    Span::raw("  é see "),
                    Span::styled("abc123", link),
                    Span::raw(" and "),
                    Span::raw("abc123"),
                    Span::styled("def456", link),
                    Span::styled("abc123", Style::new().fg(ACCENT)),
                    Span::styled("abc123", Style::new().dark_gray().underlined()),
                ]),
                Join::Break,
            ),
        ];
        assert_eq!(
            links_in(&lines, &refs, &[]),
            [TaskLink {
                row: 1,
                from: 8,
                to: 14,
                task
            }]
        );
        assert_eq!(links_in(&lines, &TaskRefs::default(), &[]), []);
    }

    #[test]
    fn a_short_id_that_is_the_text_of_a_hyperlink_is_not_a_task_link() {
        let task = TaskId::from_uuid(Uuid::from_u128(1));
        let mut refs = TaskRefs::default();
        refs.insert("abc123", task);
        let link = Style::new().fg(ACCENT).underlined();
        let line = Line::from(vec![
            Span::styled("abc123", link),
            Span::raw(" "),
            Span::styled("abc123", link),
        ]);
        let hyperlink = Hyperlink {
            row: 0,
            cols: 0..6,
            id: 0,
            url: "https://example.com".into(),
        };
        assert_eq!(
            links_in(&[(line, Join::Break)], &refs, &[hyperlink]),
            [TaskLink {
                row: 0,
                from: 7,
                to: 13,
                task
            }]
        );
    }

    #[test]
    fn a_link_out_of_sight_scrolls_in_as_little_as_it_can() {
        let link = |row| TaskLink {
            row,
            from: 0,
            to: 6,
            task: TaskId::from_uuid(Uuid::from_u128(1)),
        };
        assert_eq!(reveal(10, &link(4), 5), 4, "above");
        assert_eq!(reveal(10, &link(12), 5), 10, "in sight");
        assert_eq!(reveal(10, &link(20), 5), 16, "below");
    }

    #[test]
    fn only_a_chosen_link_on_screen_shows_reversed() {
        let link = TaskLink {
            row: 3,
            from: 2,
            to: 8,
            task: TaskId::from_uuid(Uuid::from_u128(1)),
        };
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
}
