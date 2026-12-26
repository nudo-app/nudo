//! The half lines the comfortable density gives the coloured tasks of the list: the
//! selection and the highlight of a task that changed elsewhere take half of the line
//! above and below their row, so their background reaches the height the rules run at.

use nudo_core::config::Density;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use super::list::TaskList;
use super::row_layout::ListItem;
use super::task_tree::{Branch, columns, lines_from};
use crate::tui::app::Row;
use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;

/// The background a task has, and whether it is the selection's, which keeps the bar of
/// its row and so draws only a quarter of it in the first column of its half lines.
#[derive(Clone, Copy)]
pub(super) struct Tint {
    pub(super) color: Color,
    pub(super) selected: bool,
    /// Its row has the selection bar: the selected one and the marked ones. Between two of
    /// them the bar runs through the gap.
    pub(super) bar: bool,
}

/// The tint of the task above and of the one below a line, as the halves it takes.
type Halves = (Option<Tint>, Option<Tint>);

impl TaskList<'_> {
    /// What colours row `i`: the selection, which wins, a task marked, or the highlight of a
    /// task.
    pub(super) fn row_background(&self, i: usize) -> Option<Tint> {
        let theme = self.context.theme;
        if self.show_selection && self.selected == i {
            return Some(Tint {
                color: theme.selection_bg(),
                selected: true,
                bar: true,
            });
        }
        if let Some(tint) = self.marked_tint(i) {
            return Some(tint);
        }
        let Some(Row::Task { id, .. }) = self.rows.get(i) else {
            return None;
        };
        if !self.context.source.is_highlighted(*id) {
            return None;
        }
        Some(Tint {
            color: theme.highlight().bg?,
            selected: false,
            bar: false,
        })
    }

    /// The tint of the task of row `i`, if it is one.
    fn tint(&self, i: usize) -> Option<Tint> {
        matches!(self.rows.get(i), Some(Row::Task { .. }))
            .then(|| self.row_background(i))
            .flatten()
    }

    /// The halves of the blank item `k`, in the comfortable density, that its neighbours
    /// take; none if neither is coloured.
    fn halves(&self, items: &[ListItem], k: usize) -> Option<Halves> {
        if self.context.density != Density::Comfortable || items[k].row.is_some() {
            return None;
        }
        let tint_of = |item: Option<&ListItem>| item?.row.and_then(|i| self.tint(i));
        let halves = (
            tint_of(k.checked_sub(1).and_then(|above| items.get(above))),
            tint_of(items.get(k + 1)),
        );
        (halves.0.is_some() || halves.1.is_some()).then_some(halves)
    }

    /// The line of the blank item `k` if it is drawn as half lines.
    pub(super) fn gap_line(
        &self,
        items: &[ListItem],
        k: usize,
        width: usize,
    ) -> Option<Line<'static>> {
        let halves = self.halves(items, k)?;
        let rails = items[k].branch.gap();
        Some(half_line(width, halves, rails, self.context.theme))
    }

    /// The half line the last task takes of the line below it, which no item holds: the
    /// list keeps that line as the room below the last task. `(content_rows, top)` are the
    /// lines the items take and the first line shown. Returns the tint it drew, if any, so
    /// that the caller maps it to the selected task when it is the selection's. Drawn
    /// before the frame pass, which fits it to the frame.
    pub(super) fn half_line_below_last(
        &self,
        items: &[ListItem],
        (content_rows, top): (usize, usize),
        area: Rect,
        buf: &mut Buffer,
    ) -> Option<Tint> {
        let on_screen = content_rows >= top && content_rows < top + area.height as usize;
        if self.context.density != Density::Comfortable || !on_screen {
            return None;
        }
        let tint = self.tint(items.last()?.row?)?;
        // No line of the tree goes on below the last row.
        let line = half_line(
            area.width as usize,
            (Some(tint), None),
            0,
            self.context.theme,
        );
        let rect = Rect {
            y: area.y + to_u16(content_rows - top),
            height: 1,
            ..area
        };
        Paragraph::new(line).render(rect, buf);
        Some(tint)
    }
}

/// A blank line between rows that no task colours: the lines of the tree that go through
/// it, and the rule between two siblings.
pub(super) fn blank_line(
    (row, rule): (Branch, Option<usize>),
    width: usize,
    theme: Theme,
) -> Line<'static> {
    let rails = row.gap();
    let branch = row.through_gap();
    // Up to the rule, or to the last line of the tree.
    let end = columns(rails, width).last().map_or(0, |column| column + 1);
    let mut spans = lines_from(0, rule.unwrap_or(end), branch, theme.dim());
    // To one column short of the end, like the titles.
    if let Some(start) = rule {
        spans.push(Span::styled(
            "╌".repeat(width.saturating_sub(start + 1)),
            Style::new().fg(theme.separator()),
        ));
    }
    Line::from(spans)
}

/// A line of which the task above takes the upper half and the one below the lower, in
/// their colours and without the bar. In the first column the selection takes only the
/// bar's right half, so the background never reaches past the bar. Where the gap carries
/// lines of a subtask tree (`rails`), they go through their columns in the dim colour over
/// the normal background, so the band has a notch there.
fn half_line(width: usize, halves: Halves, rails: u8, theme: Theme) -> Line<'static> {
    let first = first_cell(halves, theme);
    let (symbol, style) = cell(halves);
    let rest = |n: usize| Span::styled(symbol.repeat(n), style);
    let mut spans = vec![first];
    let mut at = 1;
    for column in columns(rails, width) {
        spans.push(rest(column - at));
        spans.push(Span::styled("│", theme.dim()));
        at = column + 1;
    }
    spans.push(rest(width.saturating_sub(at)));
    Line::from(spans)
}

/// The half block and style of a cell that takes the whole width of its halves.
fn cell((above, below): Halves) -> (&'static str, Style) {
    match (above, below) {
        (Some(a), Some(b)) => ("▀", Style::new().fg(a.color).bg(b.color)),
        (Some(a), None) => ("▀", Style::new().fg(a.color)),
        (None, Some(b)) => ("▄", Style::new().fg(b.color)),
        (None, None) => (" ", Style::new()),
    }
}

/// The first column: like the others, but a neighbour with the bar takes only its quarter
/// (`solid_bars` empties it on its way to the terminal, so the band starts after the bar),
/// and between two of them the bar itself goes on.
fn first_cell(halves: Halves, theme: Theme) -> Span<'static> {
    match halves {
        (Some(a), Some(b)) if a.bar && b.bar => Span::styled("▌", Style::new().fg(theme.accent())),
        (Some(a), _) if a.bar => Span::styled("▝", Style::new().fg(a.color)),
        (_, Some(b)) if b.bar => Span::styled("▗", Style::new().fg(b.color)),
        _ => {
            let (symbol, style) = cell(halves);
            Span::styled(symbol, style)
        }
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::TaskId;
    use uuid::Uuid;

    use super::super::panel::PanelProps;
    use super::super::row_layout::testing::{Tasks, task};
    use super::*;
    use crate::tui::app::frame_map::ScrollPanel;
    use crate::tui::app::{LoadState, SectionKey, Subtasks};

    fn id(n: u128) -> TaskId {
        TaskId::from_uuid(Uuid::from_u128(n))
    }

    /// A header and three tasks, of which `lit` are highlighted. `selected` is the row of
    /// the selection, shown unless it is `None`. The buffer is 20 by 8.
    fn draw(lit: &[u128], selected: Option<usize>, density: Density) -> Buffer {
        let tasks = Tasks {
            tasks: (1..=3).map(|n| task(n, "milk", None)).collect(),
            highlighted: lit.iter().map(|n| id(*n)).collect(),
        };
        let mut rows = vec![Row::Section {
            key: SectionKey::NoDate,
            title: "No date".into(),
            count: 3,
            more: 0,
            collapsed: false,
        }];
        rows.extend((1..=3).map(|n| Row::Task {
            id: id(n),
            depth: 0,
            subtasks: Subtasks::None,
        }));
        let mut context = tasks.context(false);
        context.density = density;
        let list = TaskList {
            load: &LoadState::Ready,
            rows: &rows,
            context,
            selected: selected.unwrap_or(0),
            show_selection: selected.is_some(),
            narrowed_by: crate::tui::view::list::Narrowed::Nothing,
            welcome: None,
            free: false,
            selection: None,
            draft: None,
            scroll_panel: ScrollPanel::List,
            panel: PanelProps {
                focused: true,
                framed: false,
                nav: None,
            },
        };
        let area = Rect::new(0, 0, 20, 8);
        let mut buf = Buffer::empty(area);
        list.render(area, &mut buf, &mut 0);
        buf
    }

    fn highlight() -> Color {
        Theme::default().highlight().bg.unwrap()
    }

    fn selection() -> Color {
        Theme::default().selection_bg()
    }

    /// The symbols of line `y`, the margin the bar takes without a frame first.
    fn symbols(buf: &Buffer, y: u16) -> String {
        (0..20).map(|x| buf[(x, y)].symbol()).collect()
    }

    #[test]
    fn a_highlighted_comfortable_task_takes_half_the_lines_around_it() {
        // Task 2 is on line 4; the gaps are lines 3 and 5.
        let buf = draw(&[2], None, Density::Comfortable);
        assert_eq!(symbols(&buf, 3), format!(" {}", "▄".repeat(19)), "above");
        assert_eq!(buf[(1, 3)].fg, highlight());
        assert_eq!(buf[(10, 3)].fg, highlight());
        assert_eq!(symbols(&buf, 5), format!(" {}", "▀".repeat(19)), "below");
        assert_eq!(buf[(1, 5)].fg, highlight());
        assert_eq!(buf[(10, 4)].bg, highlight());
        assert_eq!(buf[(10, 1)].symbol(), " ", "not under the header");
        assert_eq!(buf[(10, 1)].fg, Color::Reset);
    }

    #[test]
    fn a_highlighted_last_task_takes_half_the_line_below_it() {
        for shown in [None, Some(0)] {
            let buf = draw(&[3], shown, Density::Comfortable);
            assert_eq!(
                symbols(&buf, 7),
                format!(" {}", "▀".repeat(19)),
                "{shown:?}"
            );
            assert_eq!(buf[(5, 7)].fg, highlight());
        }
    }

    #[test]
    fn a_selected_and_highlighted_task_shows_the_selection_halves() {
        let buf = draw(&[2], Some(2), Density::Comfortable);
        assert_eq!(symbols(&buf, 3), format!(" {}", "▄".repeat(19)));
        assert_eq!(symbols(&buf, 5), format!(" {}", "▀".repeat(19)));
        assert_eq!(buf[(5, 3)].fg, selection());
        assert_eq!(buf[(5, 4)].bg, selection());
    }

    #[test]
    fn two_adjacent_highlighted_tasks_fill_the_line_between() {
        let buf = draw(&[1, 2], None, Density::Comfortable);
        // Lines 2 and 4 are the tasks; 3 is the gap between them.
        assert_eq!(symbols(&buf, 3), format!(" {}", "▀".repeat(19)));
        assert_eq!(buf[(5, 3)].fg, highlight());
        assert_eq!(buf[(5, 3)].bg, highlight());
        assert_eq!(buf[(1, 3)].bg, highlight());
    }

    #[test]
    fn the_line_between_the_selection_and_a_highlighted_task_splits_in_two() {
        // The selected task 1 is above the highlighted 2.
        let buf = draw(&[2], Some(1), Density::Comfortable);
        assert_eq!(symbols(&buf, 3), format!(" {}", "▀".repeat(19)));
        assert_eq!(buf[(1, 3)].fg, selection());
        assert_eq!(buf[(5, 3)].fg, selection());
        assert_eq!(buf[(5, 3)].bg, highlight());
        // The highlighted task 2 is above the selected 3.
        let buf = draw(&[2], Some(3), Density::Comfortable);
        assert_eq!(symbols(&buf, 5), format!(" ▄{}", "▀".repeat(18)));
        assert_eq!(buf[(1, 5)].fg, selection());
        assert_eq!(buf[(5, 5)].fg, highlight());
        assert_eq!(buf[(5, 5)].bg, selection());
    }

    #[test]
    fn the_trunk_keeps_its_notch_under_a_highlight() {
        let lit = Tint {
            color: highlight(),
            selected: false,
            bar: false,
        };
        let theme = Theme::default();
        let line = half_line(20, (None, Some(lit)), 1, theme);
        let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
        assert_eq!(text, format!("{}│{}", "▄".repeat(2), "▄".repeat(17)));
        assert_eq!(line.spans[2].style.fg, Some(theme.dim_color()));
        assert_eq!(line.spans[2].style.bg, None);
    }

    #[test]
    fn a_highlighted_compact_task_takes_no_half_lines() {
        let buf = draw(&[2], None, Density::Compact);
        // The header and three tasks, one line each.
        for y in [0, 1, 3, 4] {
            assert_eq!(buf[(10, y)].bg, Color::Reset, "line {y}");
        }
        assert_eq!(
            buf[(10, 2)].bg,
            highlight(),
            "its own row is still coloured"
        );
    }
}
