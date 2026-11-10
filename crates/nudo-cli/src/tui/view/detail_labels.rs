//! The labels of the open task: one or more lines of pills under its title, and where each
//! pill is on screen, so that a click on one takes its label off the task.

use nudo_core::model::Task;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use super::row_layout::{label_pills, wrapped_pills};
use crate::tui::shared::text::{Join, to_u16};
use crate::tui::shared::theme::Theme;

/// Columns before the pills, which line them up with the title after its check.
const INDENT: usize = 2;

/// A label's pill among the lines of the detail.
pub(super) struct LabelSpot {
    /// The detail's line it is on.
    line: usize,
    /// Its first column, and the columns it takes.
    column: usize,
    width: usize,
    /// The name of its label.
    name: String,
}

/// The task's labels as pills, wrapped like the list's on lines `width` columns wide, and
/// where each pill sits, counting the detail's lines from `first`, where they go: none
/// when it has no labels. A label wider than the line is cut to fit it.
pub(super) fn label_lines(
    task: &Task,
    theme: Theme,
    icons: bool,
    width: usize,
    first: usize,
) -> (Vec<(Line<'static>, Join)>, Vec<LabelSpot>) {
    let pills: Vec<_> = label_pills(task, theme).collect();
    let mut spots = Vec::new();
    let lines = wrapped_pills(&pills, width.saturating_sub(INDENT), icons)
        .into_iter()
        .enumerate()
        .map(|(n, (mut line, placed))| {
            line.spans.insert(0, Span::raw(" ".repeat(INDENT)));
            spots.extend(placed.into_iter().map(|(column, width, i)| LabelSpot {
                line: first + n,
                column: INDENT + column,
                width,
                name: task.labels[i].name.clone(),
            }));
            (line, Join::Break)
        })
        .collect();
    (lines, spots)
}

/// Where the pills of `spots` are on screen, with the names of their labels, for the
/// detail's lines drawn in `inner` from line `scroll` on: only those in sight.
pub(super) fn on_screen(spots: Vec<LabelSpot>, inner: Rect, scroll: usize) -> Vec<(Rect, String)> {
    spots
        .into_iter()
        .filter_map(|spot| {
            let row = spot
                .line
                .checked_sub(scroll)
                .filter(|row| *row < usize::from(inner.height))?;
            let x = inner.x.saturating_add(to_u16(spot.column));
            let width = to_u16(spot.width).min(inner.right().saturating_sub(x));
            (width > 0).then(|| (Rect::new(x, inner.y + to_u16(row), width, 1), spot.name))
        })
        .collect()
}
