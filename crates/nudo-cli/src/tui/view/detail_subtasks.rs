//! The subtasks of the open task in the detail: under a header that counts the done ones,
//! spaced like the list's tasks in the comfortable density.

use nudo_core::config::Density;
use nudo_core::model::Task;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::add_row::{self, DraftLayout};
use super::detail::{DetailLine, DetailPane, selected_line};
use super::detail_labels::SubtaskPills;
use super::detail_margin::{Edge, tab_edges};
use super::detail_paint;
use super::detail_section::{SECTION_LEAD, section_header};
use super::footer_chips::Look;
use super::panel::{dashed_rule, gap_owner};
use super::pills::stage_in;
use super::row_layout::{ids_width, row_marks};
use super::task_row::{check_and_title, marks_style, title_spans};
use super::{detail_comments, detail_labels};
use crate::tui::app::DetailItem;
use crate::tui::app::frame_map::DraftDrawn;
use crate::tui::shared::markdown_inline;
use crate::tui::shared::text::Join;
use crate::tui::shared::text::wrap_spans_spaced_hanging;
use crate::tui::shared::theme::Theme;

/// A line of the subtasks: what it shows, the subtask it shows if any, and the one a click on
/// it selects. They differ on the gaps, which show none but belong to one.
pub(super) type SubtaskLine = (DetailLine, Option<DetailItem>, Option<DetailItem>);

/// The subtasks section laid out within the detail's lines: its lines with what each shows
/// and what a click on it selects, the edges of its tab, the draft of a new subtask where it
/// will land if one is being typed, and the lines the next section's tab leads with.
pub(super) struct SubtaskSection {
    pub lines: Vec<DetailLine>,
    pub items: Vec<Option<DetailItem>>,
    pub clicks: Vec<Option<DetailItem>>,
    pub edges: Vec<(usize, Edge)>,
    /// The draft's first line (in the detail's lines) and how it was laid out.
    pub draft: Option<(usize, DraftLayout)>,
    pub lead: usize,
}

/// The first row to show, from `scroll`, to keep the whole draft in sight while it is typed
/// (scrolling as little as it takes), and where the draft is once drawn in `inner`, if the
/// `lines` it follows are in step with the screen's rows.
pub(super) fn settle_draft(
    draft: Option<(usize, DraftLayout)>,
    (lines, in_step): (&[DetailLine], bool),
    scroll: usize,
    inner: Rect,
) -> (usize, Option<DraftDrawn>) {
    let Some((at, layout)) = draft else {
        return (scroll, None);
    };
    // A line wrapped by the paragraph pushes the draft down by its extra rows.
    let above = &lines[..at.min(lines.len())];
    let row = detail_paint::rows(
        above,
        detail_paint::all_fit(above, inner.width),
        inner.width,
    );
    let height = usize::from(inner.height);
    let scroll = scroll
        .max((row + layout.height).saturating_sub(height))
        .min(row);
    let offset = i32::try_from(row).unwrap_or(i32::MAX) - i32::try_from(scroll).unwrap_or(0);
    (scroll, in_step.then(|| layout.drawn(inner, offset)))
}

impl DetailPane<'_> {
    /// The subtasks under a header that counts the open ones, the highlighted one marked
    /// like a selected row of the list. Each line comes with the subtask it shows, if any:
    /// every row of a wrapped title and of its labels has it. In the comfortable density
    /// they are spaced like the list's tasks: a blank line under the header and a faint
    /// rule between subtasks, and the highlighted one takes half of the lines around it.
    /// A click on a gap selects what the list's would (`gap_owner`).
    pub(super) fn subtask_lines(
        &self,
        width: usize,
        height: usize,
    ) -> (Vec<SubtaskLine>, Option<(usize, DraftLayout)>) {
        let (open, total) = self.subtask_counts;
        let header = section_header(
            &fl!("tui-subtasks"),
            &format!("{open}/{total}"),
            None,
            width,
            self.theme,
        );
        let mut lines: Vec<SubtaskLine> = (0..SECTION_LEAD)
            .map(|_| ((Line::raw(""), Join::Layout), None, None))
            .chain(header.lines.into_iter().map(|line| (line, None, None)))
            .collect();
        let comfortable = self.density == Density::Comfortable;
        let item = |sub: Option<&&Task>| sub.map(|sub| DetailItem::Subtask(sub.id));
        let tinted = |at: Option<usize>| self.tint_of(at).is_some();
        let owner = |above: Option<&&Task>, below: Option<&&Task>| {
            gap_owner(item(above), item(below), self.highlighted)
        };
        // The new subtask lands after the last open one, before the completed ones, which
        // come last: the draft goes there.
        let split = (self.subtasks.iter())
            .position(|sub| sub.is_completed())
            .unwrap_or(self.subtasks.len());
        let mut draft = None;
        for (i, sub) in self.subtasks.iter().enumerate() {
            let after_draft = i == split && self.draft.is_some();
            if i == split {
                draft = self.draft_here(&mut lines, (width, height), i == 0);
            }
            if comfortable {
                let previous = i.checked_sub(1).and_then(|p| self.subtasks.get(p));
                let gap = self.gap_before(i, after_draft, width);
                lines.push(((gap, Join::Break), None, owner(previous, Some(sub))));
            }
            let own = item(Some(sub));
            lines.extend(
                self.subtask_rows(sub, width)
                    .into_iter()
                    .map(|(line, shown)| (line, shown, own)),
            );
        }
        if split == self.subtasks.len() {
            draft = self.draft_here(&mut lines, (width, height), self.subtasks.is_empty());
        }
        // A line under the last one, always, so that highlighting it moves nothing below.
        if comfortable {
            let last = self.subtasks.last();
            let below = if let Some(cursor) = self.tint_of(self.subtasks.len().checked_sub(1)) {
                edge_line(width, (false, cursor), self.theme)
            } else {
                Line::raw("")
            };
            lines.push(((below, Join::Break), None, owner(last, None)));
        }
        (lines, draft)
    }

    /// How the selection's background covers subtask `i`: `Some(true)` when it is the
    /// highlighted one, `Some(false)` when it is only marked.
    fn tint_of(&self, i: Option<usize>) -> Option<bool> {
        let sub = self.subtasks.get(i?)?;
        if self.highlighted == Some(DetailItem::Subtask(sub.id)) {
            Some(true)
        } else {
            self.marked.contains(&sub.id).then_some(false)
        }
    }

    /// The line above subtask `i`, in the comfortable density: half a line around a
    /// highlighted or marked one, a whole line of the selection's colour between two of
    /// them so that a range is one block, a blank line under the header, else a faint rule.
    /// `after_draft` when the draft is right above it, which then stands for the subtask
    /// above.
    fn gap_before(&self, i: usize, after_draft: bool, width: usize) -> Line<'static> {
        let previous = i.checked_sub(1);
        match (self.tint_of(Some(i)), self.tint_of(previous)) {
            (Some(below), Some(above)) if !after_draft => {
                solid_line(width, (above, below), self.theme)
            }
            (Some(cursor), _) => edge_line(width, (true, cursor), self.theme),
            (_, Some(cursor)) if !after_draft => edge_line(width, (false, cursor), self.theme),
            _ if i == 0 && !after_draft => Line::raw(""),
            _ => dashed_rule(width, self.theme),
        }
    }

    /// The draft of a new subtask, if one is being typed, put at the end of `lines`, spaced
    /// like a sibling: the line it starts at and how it was laid out. `first` is whether no
    /// subtask is above it.
    fn draft_here(
        &self,
        lines: &mut Vec<SubtaskLine>,
        (width, height): (usize, usize),
        first: bool,
    ) -> Option<(usize, DraftLayout)> {
        let input = self.draft?;
        if self.density == Density::Comfortable {
            let gap = if first {
                Line::raw("")
            } else {
                dashed_rule(width, self.theme)
            };
            lines.push(((gap, Join::Break), None, None));
        }
        let layout = add_row::subtask(
            input,
            self.theme,
            Look {
                icons: self.icons,
                blink: self.blink,
            },
            width,
            height,
        );
        let at = lines.len();
        lines.extend((layout.text.lines.iter()).map(|l| ((l.clone(), Join::Break), None, None)));
        Some((at, layout))
    }

    /// Whether the detail shows the subtasks section: when there are subtasks, or a new one
    /// is being typed.
    pub(super) fn shows_subtasks(&self) -> bool {
        self.subtask_counts.1 > 0 || self.draft.is_some()
    }

    /// The subtasks section, if it shows, starting at line `at` of the detail, in a detail
    /// `height` lines tall.
    pub(super) fn subtask_section(&self, at: usize, width: usize, height: usize) -> SubtaskSection {
        let mut section = SubtaskSection {
            lines: Vec::new(),
            items: Vec::new(),
            clicks: Vec::new(),
            edges: Vec::new(),
            draft: None,
            // The comfortable subtasks end on a line of their own, which stands for the
            // notes' blank line above their header.
            lead: if self.shows_subtasks() && self.density == Density::Comfortable {
                SECTION_LEAD - 1
            } else {
                SECTION_LEAD
            },
        };
        if self.shows_subtasks() {
            section.edges.extend(tab_edges(at + SECTION_LEAD, width));
            let (lines, draft) = self.subtask_lines(width, height);
            section.draft = draft.map(|(first, layout)| (at + first, layout));
            for (line, id, click) in lines {
                section.lines.push(line);
                section.items.push(id);
                section.clicks.push(click);
            }
        }
        section
    }

    /// The first line to show to bring `item` (a subtask or a comment) into sight, scrolling
    /// as little as it takes. `ids` are the items the lines show and `clicks` those they
    /// belong to: a comfortable subtask brings its half lines too, when they fit, but is
    /// kept whole first.
    pub(super) fn reveal(
        &self,
        ids: &[Option<DetailItem>],
        clicks: &[Option<DetailItem>],
        item: DetailItem,
        height: usize,
    ) -> usize {
        let scroll = detail_comments::reveal(self.scroll, clicks, item, height);
        let mut lines = ids.iter().enumerate().filter(|(_, id)| **id == Some(item));
        let Some((top, _)) = lines.next() else {
            return scroll;
        };
        let bottom = lines.next_back().map_or(top, |(k, _)| k) + 1;
        scroll.max(bottom.saturating_sub(height)).min(top)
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

    /// The lines of a subtask's labels under its title: none when they `follow` it.
    fn labels_below(&self, sub: &Task, width: usize, follow: bool) -> Vec<DetailLine> {
        if follow {
            return Vec::new();
        }
        detail_labels::subtask_label_lines(sub, &self.subtask_pills(), width)
    }

    /// A subtask's title, wrapped after its check, the lines after the first under its id,
    /// with its notes, comments and remote marks after the last title line, and its
    /// labels' pills under it, every line with the subtask; all marked when it is the
    /// highlighted one.
    fn subtask_rows(&self, sub: &Task, width: usize) -> Vec<(DetailLine, Option<DetailItem>)> {
        let item = Some(DetailItem::Subtask(sub.id));
        let selected = self.highlighted == item;
        let marked = !selected && self.marked.contains(&sub.id);
        let def = stage_in(self.stages, sub.stage);
        let (check, title_style) = check_and_title(sub, def, self.theme, self.blink);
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
            spans.extend(title_spans(row, title_style, sub.is_completed()));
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
                } else if marked {
                    marked_line(line, width, self.theme)
                } else {
                    line
                };
                ((line, join), item)
            })
            .collect()
    }
}

/// A line of a marked subtask that has no bar: the selection's background only, padded to
/// the full width, as the list colours its marked rows.
fn marked_line(line: Line<'static>, width: usize, theme: Theme) -> Line<'static> {
    let pad = width.saturating_sub(line.width());
    let mut line = line.style(Style::new().bg(theme.selection_bg()));
    line.push_span(Span::raw(" ".repeat(pad)));
    line
}

/// A line of which the selection takes the upper (`above`) or the lower half, at the end of
/// a block of covered subtasks. The first column takes only the quarter next to the bar when
/// the neighbour is the highlighted one (`cursor`), and the whole half otherwise, as the
/// list's `first_cell` does.
fn edge_line(width: usize, (above, cursor): (bool, bool), theme: Theme) -> Line<'static> {
    let (quarter, half) = if above {
        ("▗", "▄")
    } else {
        ("▝", "▀")
    };
    let style = Style::new().fg(theme.selection_bg());
    let first = if cursor { quarter } else { half };
    Line::from(vec![
        Span::styled(first, style),
        Span::styled(half.repeat(width.saturating_sub(1)), style),
    ])
}

/// A whole line between two subtasks that the selection covers, `(above, below)` saying
/// whether each is the highlighted one: the selection's background, and in the first column
/// only the quarter of the highlighted neighbour, so the bar's column stays the bar's.
fn solid_line(width: usize, (above, below): (bool, bool), theme: Theme) -> Line<'static> {
    let color = theme.selection_bg();
    let first = match (above, below) {
        (true, _) => Span::styled("▝", Style::new().fg(color)),
        (_, true) => Span::styled("▗", Style::new().fg(color)),
        _ => Span::styled(" ", Style::new().bg(color)),
    };
    let rest = Span::styled(" ".repeat(width.saturating_sub(1)), Style::new().bg(color));
    Line::from(vec![first, rest])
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
