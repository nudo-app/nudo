//! The labels of the open task and of its subtasks: one or more lines of pills under each
//! title, and where each of the open task's pills is on screen, so that a click on one
//! takes its label off the task.

use chrono::NaiveDate;
use nudo_core::config::Density;
use nudo_core::model::{StageDef, Task};
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use super::pills::{
    Pill, due_label, label_pills, stage_in, stage_pill_of, stage_to_show, waiting_pill,
};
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

/// The title's lines, where each label's pill sits, and the title's last line as it was
/// before the labels went beside it, with its index, when they did.
pub(super) type TitleWithLabels = (
    Vec<(Line<'static>, Join)>,
    Vec<LabelSpot>,
    Option<(usize, Line<'static>)>,
);

/// The title's lines with the task's labels after the last one when `density` is
/// comfortable and they all fit on it, a space before each, with the free column at the end
/// (all or nothing, as in the list); otherwise the labels go on lines of their own below it,
/// as [`label_lines`] lays them out. With where each pill sits, and, when they went on the
/// title's line, that line as it was before them with its index, so that copying the title
/// leaves them out.
pub(super) fn title_with_labels(
    mut title: Vec<(Line<'static>, Join)>,
    task: &Task,
    theme: Theme,
    icons: bool,
    density: Density,
    width: usize,
) -> TitleWithLabels {
    let pills: Vec<Vec<Span<'static>>> = label_pills(task, theme)
        .map(|pill| pill.spans(icons))
        .collect();
    let widths: Vec<usize> = pills
        .iter()
        .map(|spans| spans.iter().map(Span::width).sum())
        .collect();
    let at = title.len().saturating_sub(1);
    let last = title.get(at).map_or(0, |(line, _)| line.width());
    let used = last + widths.iter().map(|w| 1 + w).sum::<usize>();
    if density != Density::Comfortable || pills.is_empty() || used >= width {
        let (lines, spots) = label_lines(task, theme, icons, width, title.len());
        title.extend(lines);
        return (title, spots, None);
    }
    let plain = title[at].0.clone();
    let mut spots = Vec::new();
    let mut column = last;
    for (i, spans) in pills.into_iter().enumerate() {
        column += 1;
        spots.push(LabelSpot {
            line: at,
            column,
            width: widths[i],
            name: task.labels[i].name.clone(),
        });
        title[at].0.spans.push(Span::raw(" "));
        title[at].0.spans.extend(spans);
        column += widths[i];
    }
    (title, spots, Some((at, plain)))
}

/// What a subtask's pills depend on besides the subtask itself.
#[derive(Clone, Copy)]
pub(super) struct SubtaskPills<'a> {
    /// The stages of the subtasks' project.
    pub(super) stages: &'a [StageDef],
    pub(super) theme: Theme,
    pub(super) icons: bool,
    /// The client's today, for the due date.
    pub(super) today: NaiveDate,
}

impl SubtaskPills<'_> {
    /// A subtask's pills, in the list's order: its stage, its due date in full (none on a completed one), "waiting" when an open dependency blocks
    /// it, then its labels.
    fn of(&self, task: &Task) -> Vec<Pill> {
        let Self {
            stages,
            theme,
            icons,
            today,
        } = *self;
        let stage = stage_to_show(task);
        let due = task
            .due_date
            .filter(|_| !task.is_completed())
            .map(|due| due_label(due, task.due_time, today, icons, theme));
        stage
            .map(|stage| stage_pill_of(stage, stage_in(stages, Some(stage)), icons, theme))
            .into_iter()
            .chain(due)
            .chain(task.is_blocked().then(|| waiting_pill(theme)))
            .chain(label_pills(task, theme))
            .collect()
    }
}

/// A subtask's pills (see [`SubtaskPills`]), wrapped on lines `width` columns wide and
/// lined up with its title: none when it has none. They cannot be clicked off.
pub(super) fn subtask_label_lines(
    task: &Task,
    pills: &SubtaskPills,
    width: usize,
) -> Vec<(Line<'static>, Join)> {
    pill_lines_at(&pills.of(task), pills.icons, width, SUBTASK_INDENT)
        .into_iter()
        .map(|(line, _)| (line, Join::Break))
        .collect()
}

/// A subtask's pills (see [`SubtaskPills`]) to follow its title on its last line, a space
/// before each, when all of them fit in `room` columns; `None` when it has none or one does
/// not fit, so that they all go below the title.
pub(super) fn subtask_inline_pills(
    task: &Task,
    pills: &SubtaskPills,
    room: usize,
) -> Option<Vec<Span<'static>>> {
    let icons = pills.icons;
    let pills: Vec<Vec<Span<'static>>> = pills
        .of(task)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::tests::fixture::label;
    use crate::tui::view::row_layout::testing::task;

    const TITLE: &str = "  a title";

    fn labelled() -> Task {
        let mut t = task(1, "a title", None);
        t.labels = vec![
            label("bug", "d93f0b", t.project_id),
            label("ui", "c5def5", t.project_id),
        ];
        t
    }

    fn laid(density: Density, width: usize) -> TitleWithLabels {
        let title = vec![(Line::from(TITLE), Join::Break)];
        title_with_labels(title, &labelled(), Theme::default(), false, density, width)
    }

    #[test]
    fn labels_that_fit_follow_the_title_on_its_line() {
        let (lines, spots, plain) = laid(Density::Comfortable, 40);
        assert_eq!(lines.len(), 1);
        assert_eq!(spots.len(), 2);
        assert!(spots.iter().all(|s| s.line == 0));
        assert_eq!(spots[0].column, TITLE.len() + 1);
        assert_eq!(spots[1].column, spots[0].column + spots[0].width + 1);
        assert_eq!(spots[0].name, "bug");
        let (at, plain) = plain.expect("the title's own line");
        assert_eq!((at, plain.width()), (0, TITLE.len()));
        assert!(lines[0].0.width() < 40);
    }

    #[test]
    fn labels_that_do_not_fit_go_below_the_title() {
        let (lines, spots, plain) = laid(Density::Comfortable, 14);
        assert!(plain.is_none());
        assert_eq!(lines[0].0.width(), TITLE.len());
        assert!(lines.len() > 1);
        assert!(spots.iter().all(|s| s.line >= 1));
    }

    #[test]
    fn compact_puts_the_labels_below_the_title() {
        let (lines, spots, plain) = laid(Density::Compact, 40);
        assert!(plain.is_none());
        assert_eq!(lines.len(), 2);
        assert_eq!(spots.len(), 2);
        assert!(spots.iter().all(|s| s.line == 1));
    }
}
