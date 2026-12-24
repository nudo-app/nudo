//! The header row of a section of the list: its fold arrow, title and count.

use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};

use super::row_layout::ListRows;
use crate::tui::app::SectionKey;
use crate::tui::shared::theme::Theme;
use crate::tui::view::icons;
use crate::tui::view::task_row::{FOLDED, UNFOLDED};

/// The header of section `key` with its `count`, and how many `more` tasks of it are still
/// on the server.
pub(super) fn section_text(
    rows: &ListRows,
    (key, title, count, more, collapsed): (SectionKey, &str, usize, u64, bool),
) -> Text<'static> {
    let icons = rows.context.icons;
    let theme = rows.context.theme;
    let faded = theme.dim_color();
    let dim = theme.dim();
    let arrow = if collapsed { FOLDED } else { UNFOLDED };
    let color = match key {
        SectionKey::Overdue => theme.danger(),
        SectionKey::Today => theme.warning(),
        SectionKey::CompletedToday => theme.success(),
        SectionKey::Stage(..) => theme.soft_text(),
        SectionKey::Completed
        | SectionKey::CompletedResults
        | SectionKey::Yesterday
        | SectionKey::NoDate => faded,
        _ => theme.accent(),
    };
    let icon = match key {
        SectionKey::Overdue if icons => format!("{} ", icons::OVERDUE),
        SectionKey::Today if icons => format!("{} ", icons::TODAY),
        SectionKey::Upcoming if icons => format!("{} ", icons::UPCOMING),
        _ => String::new(),
    };
    let mut spans = vec![Span::styled(
        format!(" {arrow} {icon}{title}"),
        Style::new().bold().fg(color),
    )];
    spans.push(section_count(count, theme));
    if more > 0 {
        spans.push(Span::styled(
            format!(" · {}", fl!("tui-section-more", count = more)),
            dim,
        ));
    }
    Line::from(spans).into()
}

/// The count of a section header, after two spaces, in `dim`.
fn section_count(count: usize, theme: Theme) -> Span<'static> {
    Span::styled(format!("  {count}"), theme.dim())
}
