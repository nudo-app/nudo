//! Where the links to other tasks are among the lines of the detail, so that the mouse
//! can tell when it is over one.

use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use unicode_width::UnicodeWidthStr;

use crate::tui::app::select::TaskLink;
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::text::Join;
use crate::tui::shared::theme::ACCENT;

/// Whether a span is drawn as a link: underlined in the accent color, as the Markdown
/// renderer draws the short ids it knows and bare URLs. The address beside a Markdown link
/// is underlined too, but dim: a short id there is not a task link.
fn is_task_link(style: Style) -> bool {
    style.fg == Some(ACCENT) && style.add_modifier.contains(Modifier::UNDERLINED)
}

/// The links in `lines`, laid out as the detail draws them: every span drawn as a link
/// (see [`is_task_link`]) whose text is a short id `refs` knows. Columns are counted as [`TextRow`] counts them, so a
/// link's columns are the cells the text selection sees. A short id is never cut by
/// wrapping, as words wrap whole.
///
/// [`TextRow`]: crate::tui::app::select::TextRow
pub(super) fn links_in(lines: &[(Line<'static>, Join)], refs: &TaskRefs) -> Vec<TaskLink> {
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
            links_in(&lines, &refs),
            [TaskLink {
                row: 1,
                from: 8,
                to: 14,
                task
            }]
        );
        assert_eq!(links_in(&lines, &TaskRefs::default()), []);
    }
}
