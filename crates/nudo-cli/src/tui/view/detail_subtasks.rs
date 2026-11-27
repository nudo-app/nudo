//! The subtasks of the open task in the detail: under a header that counts the done ones,
//! spaced like the list's tasks in the comfortable density.

use nudo_core::config::Density;
use nudo_core::model::Task;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::detail::{DetailLine, DetailPane, rule, selected_line};
use super::panel::half_line;
use super::row_layout::{ids_width, row_marks};
use super::task_row::{check_and_title, marks_style, title_spans};
use super::{detail_comments, detail_labels};
use crate::tui::app::DetailItem;
use crate::tui::shared::text::Join;
use crate::tui::shared::text::wrap_spans_spaced_hanging;
use crate::tui::shared::theme::Theme;
use crate::tui::view::markdown_inline;

impl DetailPane<'_> {
    /// The subtasks under a header that counts the done ones, the highlighted one marked
    /// like a selected row of the list. Each line comes with the subtask it shows, if any:
    /// every row of a wrapped title and of its labels has it. In the comfortable density
    /// they are spaced like the list's tasks: a blank line under the header and a faint
    /// rule between subtasks, and the highlighted one takes half of the lines around it.
    pub(super) fn subtask_lines(&self, width: usize) -> Vec<(DetailLine, Option<DetailItem>)> {
        let (done, total) = self.subtask_counts;
        let mut lines = vec![
            ((Line::raw(""), Join::Break), None),
            (
                (
                    Line::from(vec![
                        Span::styled(fl!("tui-subtasks"), Style::new().bold()),
                        Span::styled(format!("  {done}/{total}"), self.theme.dim()),
                    ]),
                    Join::Break,
                ),
                None,
            ),
            ((rule(width, self.theme), Join::Break), None),
        ];
        let comfortable = self.density == Density::Comfortable;
        let highlighted = |sub: Option<&&Task>| {
            sub.is_some_and(|sub| self.highlighted == Some(DetailItem::Subtask(sub.id)))
        };
        for (i, sub) in self.subtasks.iter().enumerate() {
            if comfortable {
                let previous = i.checked_sub(1).and_then(|p| self.subtasks.get(p));
                let gap = match (highlighted(Some(sub)), highlighted(previous)) {
                    (true, _) => half_line(width, true, self.theme),
                    (_, true) => half_line(width, false, self.theme),
                    _ if i == 0 => Line::raw(""),
                    _ => dashed_rule(width, self.theme),
                };
                lines.push(((gap, Join::Break), None));
            }
            lines.extend(self.subtask_rows(sub, width));
        }
        // A line under the last one, always, so that highlighting it moves nothing below.
        if comfortable {
            let below = if highlighted(self.subtasks.last()) {
                half_line(width, false, self.theme)
            } else {
                Line::raw("")
            };
            lines.push(((below, Join::Break), None));
        }
        lines
    }

    /// The first line to show to bring `item` (a subtask or a comment, by the lines in
    /// `ids`) into sight, scrolling as little as it takes. A comfortable subtask brings its
    /// half lines too, when they fit; the subtask itself is kept whole first.
    pub(super) fn reveal(
        &self,
        ids: &[Option<DetailItem>],
        item: DetailItem,
        height: usize,
    ) -> usize {
        let wide = self.with_half_lines(ids, item);
        let scroll = detail_comments::reveal(self.scroll, &wide, item, height);
        let mut lines = ids.iter().enumerate().filter(|(_, id)| **id == Some(item));
        let Some((top, _)) = lines.next() else {
            return scroll;
        };
        let bottom = lines.next_back().map_or(top, |(k, _)| k) + 1;
        scroll.max(bottom.saturating_sub(height)).min(top)
    }

    /// `ids` with the half lines around `item` marked as it, for scrolling it into sight
    /// with them; only for a subtask in the comfortable density. The mouse's map keeps them
    /// unmarked.
    fn with_half_lines(
        &self,
        ids: &[Option<DetailItem>],
        item: DetailItem,
    ) -> Vec<Option<DetailItem>> {
        let mut wide = ids.to_vec();
        if self.density == Density::Compact || !matches!(item, DetailItem::Subtask(_)) {
            return wide;
        }
        let is_item = |k: Option<usize>| k.and_then(|k| ids.get(k)) == Some(&Some(item));
        for (k, id) in wide.iter_mut().enumerate() {
            if id.is_none() && (is_item(k.checked_sub(1)) || is_item(Some(k + 1))) {
                *id = Some(item);
            }
        }
        wide
    }

    /// The labels of a subtask as pills after its title, in `room` columns: only in the
    /// comfortable density, and only when they all fit.
    fn inline_labels(&self, sub: &Task, room: usize) -> Option<Vec<Span<'static>>> {
        if self.density != Density::Comfortable {
            return None;
        }
        detail_labels::subtask_inline_pills(sub, self.theme, self.icons, room)
    }

    /// The lines of a subtask's labels under its title: none when they `follow` it.
    fn labels_below(&self, sub: &Task, width: usize, follow: bool) -> Vec<DetailLine> {
        if follow {
            return Vec::new();
        }
        detail_labels::subtask_label_lines(sub, self.theme, self.icons, width)
    }

    /// A subtask's title, wrapped after its check, the lines after the first under its id,
    /// with its notes, comments and remote marks after the last title line, and its
    /// labels' pills under it, every line with the subtask; all marked when it is the
    /// highlighted one.
    fn subtask_rows(&self, sub: &Task, width: usize) -> Vec<(DetailLine, Option<DetailItem>)> {
        let item = Some(DetailItem::Subtask(sub.id));
        let selected = self.highlighted == item;
        let (check, title_style) = check_and_title(sub, self.theme);
        let title = markdown_inline::inline(&sub.title, self.theme);
        // The marks follow the title as in the list: on its first line if it fits in one,
        // else on its last.
        let marks = row_marks(sub, self.icons);
        let ids = ids_width(self.ids);
        // The first line of the title has the room the id leaves it; the lines after it
        // start under the id, so they are wider.
        let first = width.saturating_sub(3 + ids + marks.width()).max(1);
        let rest = width.saturating_sub(3 + marks.width()).max(1);
        let rows = wrap_spans_spaced_hanging(title, first, rest);
        // The first word of the title may not fit after the id: then the first row holds
        // only the check and the id, and the title starts whole on the second row.
        let skipped = rows.first().is_some_and(|(row, _)| row.is_empty());
        let last = rows.len().saturating_sub(1);
        // In the comfortable density the labels follow the title when they all fit after
        // its last line and the marks; else they go below it, under the id.
        let used = last_row_end(&rows, ids, skipped) + marks.width();
        let inline = self.inline_labels(sub, width.saturating_sub(used));
        let title_rows = rows.into_iter().enumerate().map(|(i, (row, space))| {
            let (lead, join) = if i == 0 {
                (check.clone(), Join::Break)
            } else {
                // Two columns after the one the selection bar takes: where the id starts.
                // A title that starts on the second row begins with a whole word, so a
                // space belongs between the id and it.
                (
                    Span::raw("  "),
                    Join::Wrap {
                        space: space || (skipped && i == 1),
                        indent: 3,
                    },
                )
            };
            // The first column is left for the selection bar.
            let mut spans = vec![Span::raw(" "), lead];
            if i == 0 && self.ids {
                spans.push(Span::styled(
                    format!("[{}] ", sub.short_id()),
                    self.theme.dim(),
                ));
            }
            let faded = selected || sub.is_completed();
            spans.extend(title_spans(row, title_style, faded));
            if i == last {
                spans.push(Span::styled(marks.clone(), marks_style(sub, self.theme)));
                spans.extend(inline.iter().flatten().cloned());
            }
            (Line::from(spans), join)
        });
        let labels = self.labels_below(sub, width, inline.is_some());
        title_rows
            .chain(labels)
            .map(|(line, join)| {
                let line = if selected {
                    selected_line(line, width, self.theme)
                } else {
                    line
                };
                ((line, join), item)
            })
            .collect()
    }
}

/// The faint dashed rule between two subtasks in the comfortable density, from the column
/// of their checks to one short of the end, like the list's.
fn dashed_rule(width: usize, theme: Theme) -> Line<'static> {
    let rule = format!(" {}", "╌".repeat(width.saturating_sub(2)));
    Line::styled(rule, Style::new().fg(theme.separator()))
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
