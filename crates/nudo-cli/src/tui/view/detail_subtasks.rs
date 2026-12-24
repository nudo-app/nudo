//! The tree under the open task in the detail: under a header that counts the open ones,
//! three levels of rows joined as in the list, spaced like its tasks in the comfortable
//! density, and what is deeper counted on the marker of the third.

use nudo_core::config::Density;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::add_row::{self, DraftLayout};
use super::detail::{DetailLine, DetailPane};
use super::detail_comments;
use super::detail_margin::{Edge, tab_edges};
use super::detail_paint;
use super::detail_section::{SECTION_LEAD, section_header};
use super::footer_chips::Look;
use super::list_gaps::blank_line;
use super::panel::{dashed_rule, gap_owner};
use super::row_layout::left_width;
use super::task_tree::{Branch, columns, outdent};
use crate::tui::app::frame_map::DraftDrawn;
use crate::tui::app::{DetailItem, Row, SubRow};
use crate::tui::shared::text::Join;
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
    /// The tree under the task, under a header that counts the open ones, the highlighted one marked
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
        let item = |row: Option<&SubRow>| row.map(|row| DetailItem::Subtask(row.task.id));
        let owner = |above: Option<&SubRow>, below: Option<&SubRow>| {
            gap_owner(item(above), item(below), self.highlighted)
        };
        // The new subtask lands after the last open one and what is under it, before the
        // completed ones, which come last: the draft goes there.
        let split = (self.subtasks.iter())
            .position(|row| row.depth == 0 && row.task.is_completed())
            .unwrap_or(self.subtasks.len());
        let mut draft = None;
        for (i, (row, branch)) in self.subtasks.iter().zip(self.branches()).enumerate() {
            let after_draft = i == split && self.draft.is_some();
            if i == split {
                draft = self.draft_here(&mut lines, (width, height), i == 0);
            }
            if comfortable {
                let previous = i.checked_sub(1).and_then(|p| self.subtasks.get(p));
                let gap = self.gap_before(i, after_draft, branch, width);
                lines.push(((gap, Join::Break), None, owner(previous, Some(row))));
            }
            let own = item(Some(row));
            lines.extend(
                self.subtask_rows(row, branch, width)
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
            let below = if self.covered(self.subtasks.len().checked_sub(1)) {
                edge_line(width, false, 0, self.theme)
            } else {
                Line::raw("")
            };
            lines.push(((below, Join::Break), None, owner(last, None)));
        }
        (lines, draft)
    }

    /// Where each row sits in the tree.
    fn branches(&self) -> Vec<Branch> {
        let rows: Vec<Row> = (self.subtasks.iter())
            .map(|row| Row::Task {
                id: row.task.id,
                depth: row.depth,
                subtasks: row.below,
            })
            .collect();
        Branch::all(&rows, None).0
    }

    /// Whether the selection covers subtask `i`: it is the highlighted one or it is marked.
    fn covered(&self, i: Option<usize>) -> bool {
        let Some(id) = i.and_then(|i| self.subtasks.get(i)).map(|row| row.task.id) else {
            return false;
        };
        self.highlighted == Some(DetailItem::Subtask(id)) || self.marked.contains(&id)
    }

    /// The line above subtask `i`, in the comfortable density: half a line around a
    /// highlighted or marked one, a whole line of the selection's colour with the bar
    /// between two of them so that a range is one block, else what the list has there: a
    /// faint rule between two siblings, and otherwise a blank line. `after_draft` when the
    /// draft is right above it, which then stands for the subtask above. The lines of the
    /// tree go through all of them.
    fn gap_before(
        &self,
        i: usize,
        after_draft: bool,
        branch: Branch,
        width: usize,
    ) -> Line<'static> {
        let previous = i.checked_sub(1);
        let rails = branch.gap();
        match (self.covered(Some(i)), self.covered(previous)) {
            (true, true) if !after_draft => solid_line(width, rails, self.theme),
            (true, _) => edge_line(width, true, rails, self.theme),
            (_, true) if !after_draft => edge_line(width, false, rails, self.theme),
            _ => {
                let depth = self.subtasks[i].depth;
                let sibling = after_draft
                    || previous.is_some_and(|above| self.subtasks[above].depth == depth);
                let rule = sibling.then(|| left_width(depth) - 2);
                // Laid out in the list's columns, which start one further right.
                let mut line = blank_line((branch, rule), width + 1, self.theme);
                outdent(&mut line.spans);
                line
            }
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
}

/// A line of which the selection takes the upper (`above`) or the lower half, at the end of
/// a block of covered subtasks. The first column takes only the quarter next to the bar.
fn edge_line(width: usize, above: bool, rails: u8, theme: Theme) -> Line<'static> {
    let (quarter, half) = if above {
        ("▗", "▄")
    } else {
        ("▝", "▀")
    };
    let style = Style::new().fg(theme.selection_bg());
    let first = Span::styled(quarter, style);
    band((first, half, style), rails, width, theme)
}

/// A whole line between two covered subtasks: the selection's background, and the bar in
/// the first column, so that it runs through the block.
fn solid_line(width: usize, rails: u8, theme: Theme) -> Line<'static> {
    let color = theme.selection_bg();
    let first = Span::styled("▌", Style::new().fg(theme.accent()).bg(color));
    band((first, " ", Style::new().bg(color)), rails, width, theme)
}

/// A line of the selection: its `first` column, then `fill` in `style` up to `width`, with
/// the lines of the tree of `rails` through it.
fn band(
    (first, fill, style): (Span<'static>, &str, Style),
    rails: u8,
    width: usize,
    theme: Theme,
) -> Line<'static> {
    let mut spans = vec![first];
    let mut at = 1;
    // The list's columns, one further right than the detail's.
    for column in columns(rails, width + 1).map(|column| column - 1) {
        spans.push(Span::styled(fill.repeat(column - at), style));
        spans.push(Span::styled("│", theme.dim()));
        at = column + 1;
    }
    spans.push(Span::styled(fill.repeat(width.saturating_sub(at)), style));
    Line::from(spans)
}
