//! The labels of the open task and of its subtasks: one or more lines of pills under each
//! title, and where each of the open task's pills is on screen, so that a click on one
//! takes its label off the task.

use nudo_core::model::Task;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use super::pills::{Pill, label_pills, stage_pill_of, stage_to_show};
use super::row_layout::{PillLine, wrapped_pills};
use crate::tui::shared::text::{Join, to_u16};
use crate::tui::shared::theme::Theme;

/// Columns before the pills, which line them up with the title after its check.
const INDENT: usize = 2;

/// Columns before a subtask's pills: the selection bar's column and its check.
const SUBTASK_INDENT: usize = 3;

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
    let mut spots = Vec::new();
    let lines = pill_lines_at(
        &label_pills(task, theme).collect::<Vec<_>>(),
        icons,
        width,
        INDENT,
    )
    .into_iter()
    .enumerate()
    .map(|(n, (line, placed))| {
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

/// A subtask's pills: its stage first when `stage` says to show it, then its labels.
fn subtask_pills(task: &Task, icons: bool, theme: Theme, stage: bool) -> Vec<Pill> {
    let stage = stage_to_show(task).filter(|_| stage);
    stage
        .map(|stage| stage_pill_of(stage, icons, theme))
        .into_iter()
        .chain(label_pills(task, theme))
        .collect()
}

/// A subtask's pills (its stage when `stage` is set, and its labels), wrapped on lines
/// `width` columns wide and lined up with its title: none when it has none. They cannot be
/// clicked off.
pub(super) fn subtask_label_lines(
    task: &Task,
    theme: Theme,
    icons: bool,
    stage: bool,
    width: usize,
) -> Vec<(Line<'static>, Join)> {
    pill_lines_at(
        &subtask_pills(task, icons, theme, stage),
        icons,
        width,
        SUBTASK_INDENT,
    )
    .into_iter()
    .map(|(line, _)| (line, Join::Break))
    .collect()
}

/// A subtask's pills (its stage when `stage` is set, and its labels) to follow its title on
/// its last line, a space before each, when all of them fit in `room` columns; `None` when
/// it has none or one does not fit, so that they all go below the title.
pub(super) fn subtask_inline_pills(
    task: &Task,
    theme: Theme,
    icons: bool,
    stage: bool,
    room: usize,
) -> Option<Vec<Span<'static>>> {
    let pills: Vec<Vec<Span<'static>>> = subtask_pills(task, icons, theme, stage)
        .iter()
        .map(|pill| pill.spans(icons))
        .collect();
    let used: usize = pills.len() + pills.iter().flatten().map(Span::width).sum::<usize>();
    if pills.is_empty() || used > room {
        return None;
    }
    let mut spans = Vec::new();
    for pill in pills {
        spans.push(Span::raw(" "));
        spans.extend(pill);
    }
    Some(spans)
}

/// The `pills` on lines `width` columns wide, each line starting with `indent` blank
/// columns, with where each pill sits on its line after them.
fn pill_lines_at(pills: &[Pill], icons: bool, width: usize, indent: usize) -> Vec<PillLine> {
    wrapped_pills(pills, width.saturating_sub(indent), icons)
        .into_iter()
        .map(|(mut line, placed)| {
            line.spans.insert(0, Span::raw(" ".repeat(indent)));
            (line, placed)
        })
        .collect()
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
