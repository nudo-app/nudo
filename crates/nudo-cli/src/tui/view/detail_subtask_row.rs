//! One row of the tree under the open task, as `detail_subtasks` draws it: the title with its
//! place in the tree, its marks, the count of what is too deep to show and its labels.

use nudo_core::config::Density;
use nudo_core::model::Task;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::detail::{DetailLine, DetailPane, opened_line, selected_line};
use super::detail_labels::{self, SubtaskPills};
use super::pills::stage_in;
use super::row_layout::{ids_width, left_width, row_marks};
use super::row_pills::{clip_lines, marker_room, marker_text, push_marker};
use super::task_row::{check_and_title, marker_style, marks_style, title_spans};
use super::task_tree::{Branch, gutter, outdent};
use crate::tui::app::{DetailItem, SubRow};
use crate::tui::components::with_selection_bar;
use crate::tui::shared::markdown_inline;
use crate::tui::shared::text::{Join, wrap_spans_spaced_hanging};
use crate::tui::shared::theme::Theme;

/// What the lines of a row are built with, besides its task.
struct RowShape {
    branch: Branch,
    /// The columns of the whole row.
    width: usize,
    /// The columns of its indent in the tree.
    indent: usize,
    /// The count of what is under it and too deep to show, empty without one.
    marker: String,
}

impl RowShape {
    /// What the title and the pills have: all but the columns of the marker.
    fn room(&self) -> usize {
        if self.marker.is_empty() {
            self.width
        } else {
            self.width.saturating_sub(marker_room(&self.marker))
        }
    }

    /// The start of the lines under the first: the selection bar's column, the indent and
    /// two more, where the id starts, with the lines of the tree.
    fn lead(&self, theme: Theme) -> Vec<Span<'static>> {
        let depth = u8::try_from(self.indent / 3).unwrap_or(u8::MAX);
        let mut spans = gutter(left_width(depth), self.branch, theme.dim());
        outdent(&mut spans);
        spans
    }
}

impl DetailPane<'_> {
    /// The row of a subtask: its title, its labels' pills under it, every line with the
    /// subtask; all marked when it is the highlighted one. Each level is indented as in the
    /// list, with the lines of its `branch`.
    pub(super) fn subtask_rows(
        &self,
        row: &SubRow,
        branch: Branch,
        width: usize,
    ) -> Vec<(DetailLine, Option<DetailItem>)> {
        let item = Some(DetailItem::Subtask(row.task.id));
        let selected = self.highlighted == item;
        let marked = !selected && self.marked.contains(&row.task.id);
        let opened = self.opened == Some(row.task.id);
        let shape = RowShape {
            branch,
            width,
            indent: 3 * usize::from(row.depth),
            marker: marker_text(row.below, self.icons).into_owned(),
        };
        let (mut lines, inline) = self.subtask_title(row, &shape, selected);
        if !inline {
            let room = shape.room().saturating_sub(shape.indent);
            let labels = detail_labels::subtask_label_lines(row.task, &self.subtask_pills(), room);
            lines.extend(labels.into_iter().map(|(mut line, join)| {
                // In place of the blank start the pills were laid out after.
                line.spans.splice(..1, shape.lead(self.theme));
                (line, join)
            }));
        }
        lines
            .into_iter()
            .map(|(mut line, join)| {
                clip_lines(std::slice::from_mut(&mut line), width);
                let line = if selected {
                    selected_line(line, width, self.theme)
                } else if marked {
                    marked_line(line, width, self.theme)
                } else if opened {
                    opened_line(line, width, self.theme)
                } else {
                    line
                };
                ((line, join), item)
            })
            .collect()
    }

    /// The title of a row, wrapped after its check, the lines after the first under its id,
    /// with its notes, comments and remote marks after the last of them and the count at
    /// the end of the first. Whether its labels went after it too.
    fn subtask_title(
        &self,
        row: &SubRow,
        shape: &RowShape,
        selected: bool,
    ) -> (Vec<DetailLine>, bool) {
        let sub = row.task;
        let def = stage_in(self.stages, sub.stage);
        let (check, title_style) = check_and_title(sub, def, self.theme, self.blink);
        let title = markdown_inline::inline(&sub.title, self.theme);
        // The marks follow the title as in the list: on its first line if it fits in one,
        // else on its last.
        let marks = row_marks(sub, self.icons);
        let ids = ids_width(self.ids);
        let under = 3 + shape.indent;
        let room = shape.room();
        // The first line of the title has the room the id leaves it; the lines after it
        // start under the id, so they are wider.
        let first = room.saturating_sub(under + ids + marks.width()).max(1);
        let rest = room.saturating_sub(under + marks.width()).max(1);
        let rows = wrap_spans_spaced_hanging(title, first, rest);
        // The first word of the title may not fit after the id: then the first row holds
        // only the check and the id, and the title starts whole on the second row.
        let skipped = rows.first().is_some_and(|(row, _)| row.is_empty());
        let last = rows.len().saturating_sub(1);
        // In the comfortable density the labels follow the title when they all fit after
        // its last line and the marks; else they go below it, under the id.
        let used = shape.indent + last_row_end(&rows, ids, skipped) + marks.width();
        let inline = self.inline_labels(sub, room.saturating_sub(used));
        let lines = rows.into_iter().enumerate().map(|(i, (title, space))| {
            let (mut spans, join) = if i == 0 {
                (self.first_line_start(shape.branch, &check), Join::Break)
            } else {
                // A title that starts on the second row begins with a whole word, so a
                // space belongs between the id and it.
                let join = Join::Wrap {
                    space: space || (skipped && i == 1),
                    indent: under,
                };
                (shape.lead(self.theme), join)
            };
            if i == 0 && self.ids {
                spans.push(Span::styled(
                    format!("[{}] ", sub.short_id()),
                    self.theme.dim(),
                ));
            }
            spans.extend(title_spans(title, title_style, sub.is_completed()));
            if i == last {
                spans.push(Span::styled(marks.clone(), marks_style(sub, self.theme)));
                spans.extend(inline.iter().flatten().cloned());
            }
            if i == 0 {
                let style = marker_style(row.below, selected, self.theme);
                let marker = Span::styled(shape.marker.clone(), style);
                push_marker(&mut spans, marker, shape.width);
            }
            (Line::from(spans), join)
        });
        (lines.collect(), inline.is_some())
    }

    /// What goes before the id on the first line of a row: the column left for the
    /// selection bar, the elbow of its `branch` and the check.
    fn first_line_start(&self, branch: Branch, check: &Span<'static>) -> Vec<Span<'static>> {
        let mut spans = vec![Span::raw(" ")];
        if let Some(mut elbow) = branch.lead(self.theme.dim()) {
            outdent(&mut elbow);
            spans.extend(elbow);
        }
        spans.push(check.clone());
        spans
    }

    /// What the pills of this detail's subtasks depend on.
    fn subtask_pills(&self) -> SubtaskPills<'_> {
        SubtaskPills {
            stages: self.stages,
            theme: self.theme,
            icons: self.icons,
            today: self.today,
        }
    }

    /// The pills of a subtask after its title, in `room` columns: only in the
    /// comfortable density, and only when they all fit.
    fn inline_labels(&self, sub: &Task, room: usize) -> Option<Vec<Span<'static>>> {
        if self.density != Density::Comfortable {
            return None;
        }
        detail_labels::subtask_inline_pills(sub, &self.subtask_pills(), room)
    }
}

/// A line of a marked subtask: the selection's bar and background only, padded to the full
/// width, as the list colours its marked rows; the highlighted one is bold besides.
fn marked_line(line: Line<'static>, width: usize, theme: Theme) -> Line<'static> {
    let mut text = with_selection_bar(line.into(), theme);
    let line = text.lines.remove(0);
    let pad = width.saturating_sub(line.width());
    let mut line = line.style(Style::new().bg(theme.selection_bg()));
    line.push_span(Span::raw(" ".repeat(pad)));
    line
}

/// The columns a row of a subtask's title takes.
fn row_width(row: &[Span<'_>]) -> usize {
    row.iter().map(Span::width).sum()
}

/// The column where the last of a subtask's title `rows` ends, before its marks: after the
/// selection bar's column, the check and, when it is also the first row and holds the
/// title, the `ids` columns.
fn last_row_end(rows: &[(Vec<Span<'_>>, bool)], ids: usize, skipped: bool) -> usize {
    let start = if rows.len() == 1 && !skipped {
        3 + ids
    } else {
        3
    };
    start + rows.last().map_or(0, |(row, _)| row_width(row))
}
