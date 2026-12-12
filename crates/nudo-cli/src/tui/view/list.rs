//! The list: its rows, scrolled by lines to keep the selection in sight, or why there are
//! none. Every row is measured, to scroll; only the ones on screen are built.

use nudo_core::config::Density;
use ratatui::buffer::Buffer;
use ratatui::layout::{Margin, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Paragraph, Widget, Wrap};

use super::add_row::{self, DraftLayout};
use super::panel::{
    PanelProps, PanelScrollbar, bar_against_frame, button_on_frame, centered_text, gap_owner, panel,
};
use super::row_layout::{ListItem, ListRows, RowContext};
use super::task_row::row_text_and_title;
use super::task_tree::Branch;
use super::text_selection;
use crate::tui::app::frame_map::{DraftDrawn, Nav, PanelMap, PanelScroll, ScrollPanel};
use crate::tui::app::select::{DetailText, ListText, Selection, TextRow};
use crate::tui::app::{DraftRow, LoadState, Row};
use crate::tui::shared::text::to_u16;

/// The rows of the view and how the list sits on screen.
pub(in crate::tui) struct TaskList<'a> {
    /// Of the first load: until it is ready, the list says why it is empty.
    pub load: &'a LoadState,
    pub rows: &'a [Row],
    pub context: RowContext<'a>,
    /// The index of the selected row.
    pub selected: usize,
    /// The selection shows. Without it, the list still scrolls as if it were there.
    pub show_selection: bool,
    /// A search narrows the list, for what an empty one says.
    pub searching: bool,
    /// The mouse scrolled the list: it stays where it is, only kept from passing the end,
    /// instead of scrolling to the selection.
    pub free: bool,
    /// The text dragged over in the title of a task of the list, shown reversed.
    pub selection: Option<&'a Selection>,
    /// The draft of a new task, typed among the rows (ADR 0138). While it is open the
    /// selection is not shown and the list follows the draft.
    pub draft: Option<DraftRow<'a>>,
    pub panel: PanelProps,
}

/// Where the list drew its rows, and its button.
pub(in crate::tui) struct ListMap {
    /// The row each line shows.
    pub rows: PanelMap<usize>,
    pub nav: Option<(Rect, Nav)>,
    /// Its scrollbar, when the rows do not fit.
    pub scrollbar: Option<PanelScroll>,
    /// The id and the title of each task on screen, to select them.
    pub texts: Vec<ListText>,
    /// Where it drew the draft of a new task, if there was one.
    pub draft: Option<DraftDrawn>,
}

/// What drawing the rows gave.
#[derive(Default)]
struct Rendered {
    /// The row each line shows.
    lines: Vec<Option<usize>>,
    scrollbar: Option<PanelScroll>,
    texts: Vec<ListText>,
    draft: Option<DraftDrawn>,
}

/// The rows laid out for an area.
struct Laid<'a> {
    area: Rect,
    rows: ListRows<'a>,
    items: Vec<ListItem>,
    /// The item the list keeps in sight: the selected row's, or the draft's.
    selected: usize,
    draft: Option<DraftLayout>,
}

impl<'a> TaskList<'a> {
    /// Draws the list in `outer`, scrolled from `top`, which it settles for this frame, and
    /// returns where it drew each row. With a button, it crosses the frame's top edge.
    pub(in crate::tui) fn render(self, outer: Rect, buf: &mut Buffer, top: &mut usize) -> ListMap {
        let area = if self.panel.framed {
            panel(outer, buf, self.panel.focused, self.context.theme)
        } else {
            // Without a frame, a column of margin on the left takes the selection bar, as
            // the frame's line does, so that it never touches the check.
            Rect {
                x: outer.x.saturating_add(1),
                width: outer.width.saturating_sub(1),
                ..outer
            }
        };
        let nav = button_on_frame(
            outer,
            self.panel.nav,
            self.context.icons,
            buf,
            self.context.theme,
        );
        let rendered = if let Some((message, at)) = self.message(area) {
            message.render(at, buf);
            Rendered::default()
        } else if let Some(text) = self.empty_text() {
            centered_text(area, text, self.context.theme.dim(), buf);
            Rendered::default()
        } else {
            self.render_rows(outer, area, buf, top)
        };
        ListMap {
            rows: PanelMap {
                area: outer,
                inner: area,
                lines: rendered.lines,
            },
            nav,
            scrollbar: rendered.scrollbar,
            texts: rendered.texts,
            draft: rendered.draft,
        }
    }

    /// Why the first load failed, with where to draw it.
    fn message(&self, area: Rect) -> Option<(Paragraph<'a>, Rect)> {
        let theme = self.context.theme;
        let (LoadState::Failed(why) | LoadState::Stopped(why)) = self.load else {
            return None;
        };
        let mut lines: Vec<Line> = why
            .lines()
            .map(|line| Line::styled(line, Style::new().fg(theme.danger())))
            .collect();
        let hint = if matches!(self.load, LoadState::Stopped(_)) {
            fl!("tui-start-quit")
        } else {
            fl!("tui-start-retry")
        };
        lines.push(Line::styled(hint, theme.dim()));
        // The margin of the empty list, on every wrapped line too.
        let inner = area.inner(Margin::new(1, 0));
        Some((Paragraph::new(lines).wrap(Wrap { trim: false }), inner))
    }

    /// Whether the list stays where the mouse scrolled it: not while it follows the draft.
    fn is_free(&self) -> bool {
        self.free && self.draft.is_none()
    }

    /// The short text the list centers instead of rows: it is loading, or there is nothing
    /// to show.
    fn empty_text(&self) -> Option<String> {
        let loading = *self.load == LoadState::Loading;
        // The factory view has its headers before the first load brings any task.
        if (!self.rows.is_empty() || self.draft.is_some()) && !loading {
            return None;
        }
        Some(if loading {
            fl!("tui-loading")
        } else if !self.searching {
            fl!("tui-empty-list")
        } else {
            fl!("tui-empty-search")
        })
    }

    /// The rows laid out to fit `area`, and where the selected one is among them, or the
    /// draft of a new task, which the list then keeps in sight. Alone, the list has its
    /// scrollbar in its last column: when it scrolls, its rows leave a blank column before
    /// it, so they are laid out a column narrower, in the area that comes back.
    fn laid_out(&self, area: Rect) -> Laid<'a> {
        let lay = |area: Rect| {
            let mut rows = ListRows::new(self.context, area.width as usize);
            let (mut items, mut selected) = rows.items(self.rows, self.selected);
            let draft = self.draft.as_ref().map(|draft| {
                let (layout, at) =
                    add_row::insert(draft, (&rows, self.rows), &mut items, area.height as usize);
                selected = at;
                layout
            });
            Laid {
                area,
                rows,
                items,
                selected,
                draft,
            }
        };
        let laid = lay(area);
        let total: usize = laid.items.iter().map(|item| item.height).sum();
        if self.panel.framed || total <= area.height as usize {
            return laid;
        }
        lay(Rect {
            width: area.width.saturating_sub(1),
            ..area
        })
    }

    /// Draws the rows on screen in `area`, inside `outer`, and returns the row of each
    /// line and the scrollbar, if the rows do not fit. Scrolled by lines, not by items, so a task that doesn't fit is cut at the
    /// bottom instead of leaving the rows below the last whole one blank.
    fn render_rows(&self, outer: Rect, area: Rect, buf: &mut Buffer, top: &mut usize) -> Rendered {
        let height = area.height as usize;
        let Laid {
            area,
            mut rows,
            items,
            selected,
            draft,
        } = self.laid_out(area);
        let heights: Vec<usize> = items.iter().map(|item| item.height).collect();
        let content_rows: usize = heights.iter().sum();
        *top = if self.is_free() {
            // Where `list_scroll` stops too, so that going back to the selection is no jump.
            (*top).min((content_rows + 1).saturating_sub(height))
        } else {
            let (blocks, at) = self.blocks(&items, selected);
            let top = list_scroll(*top, &blocks, at, height);
            // The task itself whole above all, even when the line joined above it doesn't fit.
            let start: usize = heights[..selected.min(heights.len())].iter().sum();
            let end = start + heights.get(selected).copied().unwrap_or(0);
            top.max(end.saturating_sub(height)).min(start)
        };
        let top = *top;
        let mut lines = Vec::with_capacity(height);
        let mut texts = Vec::new();
        let mut y = 0;
        for (k, item) in items.iter().enumerate() {
            let (start, end) = (y, y + item.height);
            y = end;
            if end <= top {
                continue;
            }
            if start >= top + height {
                break;
            }
            let padded = self.padded(&items, k, selected);
            let (text, style, title) = self.item_or_draft(&mut rows, &items, k, draft.as_ref());
            let skip = top.saturating_sub(start);
            let shown_rows = to_u16(end.min(top + height) - start - skip);
            let rect = Rect {
                y: area.y + to_u16(start + skip - top),
                height: shown_rows,
                ..area
            };
            Paragraph::new(text)
                .style(style)
                .scroll((to_u16(skip), 0))
                .render(rect, buf);
            let owner = self.owner(&items, k, selected, padded);
            lines.extend(std::iter::repeat_n(owner, shown_rows as usize));
            let visible = (skip, usize::from(shown_rows));
            if let Some(text) = self.title_text(item, title, rect, visible) {
                if let Some(selection) = self.selection.filter(|s| s.task == text.text.task) {
                    let (inner, rows) = (text.text.inner, &text.text.rows);
                    text_selection::reverse(selection, rows, text.top, inner, buf);
                }
                texts.push(text);
            }
        }
        let half = self.half_line_below_last(&items, (content_rows, top), area, buf);
        let owned = half.is_some_and(|tint| tint.selected);
        lines.extend(owned.then(|| items.get(selected).and_then(|item| item.row)));
        let PanelProps {
            focused, framed, ..
        } = self.panel;
        if focused || !framed {
            bar_against_frame(area, buf, self.context.theme);
        }
        let scrollbar = (content_rows > height).then(|| {
            // One more row: the room below the last task.
            let total = content_rows + 1;
            let thick = focused || !framed;
            let panel = ScrollPanel::List;
            PanelScrollbar {
                panel,
                total,
                top,
                thick,
            }
            .render(outer, area, buf, self.context.theme)
        });
        // The draft is the item the list kept in sight.
        let first: usize = heights[..selected.min(heights.len())].iter().sum();
        let at = i32::try_from(first).unwrap_or(0) - i32::try_from(top).unwrap_or(0);
        Rendered {
            lines,
            scrollbar: scrollbar.flatten(),
            texts,
            draft: draft.map(|draft| draft.drawn(area, at)),
        }
    }

    /// Where the id and the title of the task of `item` are on screen: its first `title`
    /// rows, of which the first `skip` are hidden above and `shown` lines of the item are
    /// drawn from `rect`.
    fn title_text(
        &self,
        item: &ListItem,
        title: Option<Vec<TextRow>>,
        rect: Rect,
        (skip, shown): (usize, usize),
    ) -> Option<ListText> {
        let Some(Row::Task { id, .. }) = item.row.map(|i| &self.rows[i]) else {
            return None;
        };
        let rows = title?;
        let visible = rows.len().min(skip + shown).saturating_sub(skip);
        if visible == 0 {
            return None;
        }
        Some(ListText {
            text: DetailText {
                task: *id,
                inner: Rect {
                    height: to_u16(visible),
                    ..rect
                },
                rows,
                ..DetailText::default()
            },
            top: skip,
        })
    }

    /// The heights `list_scroll` keeps in sight whole, and the one of item `selected`: the
    /// items, each line the comfortable density puts above a task joined to it, so that
    /// scrolling shows the next or previous task (or header) and not just the line between.
    fn blocks(&self, items: &[ListItem], selected: usize) -> (Vec<usize>, usize) {
        let mut blocks = Vec::with_capacity(items.len());
        let (mut pending, mut at) = (0, 0);
        for (k, item) in items.iter().enumerate() {
            let next_is_task = items
                .get(k + 1)
                .and_then(|next| next.row)
                .is_some_and(|i| matches!(self.rows[i], Row::Task { .. }));
            let next_is_draft = items.get(k + 1).is_some_and(|next| next.draft);
            if item.row.is_none() && (next_is_task || next_is_draft) {
                pending += item.height;
                continue;
            }
            if k == selected {
                at = blocks.len();
            }
            blocks.push(pending + item.height);
            pending = 0;
        }
        (blocks, at)
    }

    /// Whether item `k` is a line the selection takes half of: in the comfortable density,
    /// those around the selected task (item `selected`), so its background reaches the
    /// height the rules run at.
    /// `Some(true)` for the one above it. The line below the last task is no item: it is
    /// drawn by `half_line_below_last`.
    fn padded(&self, items: &[ListItem], k: usize, selected: usize) -> Option<bool> {
        let comfortable = self.context.density == Density::Comfortable;
        let task = matches!(self.rows.get(self.selected), Some(Row::Task { .. }));
        if !(comfortable && task && self.show_selection && items[k].row.is_none()) {
            return None;
        }
        match () {
            () if k + 1 == selected => Some(true),
            () if k == selected + 1 => Some(false),
            () => None,
        }
    }

    /// The row a click on item `k` selects: its own; for a gap, the selected task if it is
    /// the half line below it (`padded` is `Some(false)`), else the task below, as `blocks`
    /// joins them; none before a section header.
    fn owner(
        &self,
        items: &[ListItem],
        k: usize,
        selected: usize,
        padded: Option<bool>,
    ) -> Option<usize> {
        if items[k].row.is_some() || items[k].draft {
            return items[k].row;
        }
        let selected = items.get(selected).and_then(|item| item.row);
        let above = (padded == Some(false)).then_some(selected).flatten();
        let below = items.get(k + 1).and_then(|item| item.row);
        let below = below.filter(|&row| matches!(self.rows[row], Row::Task { .. }));
        gap_owner(above, below, selected)
    }

    /// [`Self::item_text`], or the draft's, which takes the selection's background, if
    /// item `k` is the draft.
    fn item_or_draft(
        &self,
        rows: &mut ListRows,
        items: &[ListItem],
        k: usize,
        draft: Option<&DraftLayout>,
    ) -> (Text<'static>, Style, Option<Vec<TextRow>>) {
        match draft.filter(|_| items[k].draft) {
            Some(draft) => (draft.text.clone(), self.context.theme.selection(), None),
            None => self.item_text(rows, items, k),
        }
    }

    /// The text of an item on screen and its style.
    /// A blank item between rows next to a coloured task takes half of it (`list_gaps`).
    fn item_text(
        &self,
        rows: &mut ListRows,
        items: &[ListItem],
        k: usize,
    ) -> (Text<'static>, Style, Option<Vec<TextRow>>) {
        let (item, theme) = (&items[k], self.context.theme);
        if let Some(line) = self.gap_line(items, k, rows.width) {
            return (Text::from(line), Style::new(), None);
        }
        let Some(i) = item.row else {
            // The line of the tree in the third column, when it goes through the gap.
            let mut spans = Vec::new();
            if item.trunk {
                spans.push(Span::raw("  "));
                spans.push(Span::styled("│", theme.dim()));
            }
            // To one column short of the end, like the titles.
            if let Some(start) = item.rule {
                let width = rows.width.saturating_sub(start + 1);
                let drawn = if item.trunk { 3 } else { 0 };
                spans.push(Span::styled(
                    format!(
                        "{}{}",
                        " ".repeat(start.saturating_sub(drawn)),
                        "╌".repeat(width)
                    ),
                    Style::new().fg(theme.separator()),
                ));
            }
            let line = Line::from(spans);
            return (Text::from(line), Style::new(), None);
        };
        let row = &self.rows[i];
        let selected = self.show_selection && self.selected == i;
        let (text, title) = row_text_and_title(
            rows,
            row,
            item.section,
            (selected, Branch::of(self.rows, i)),
        );
        debug_assert_eq!(text.height(), item.height, "row {i} was measured wrong");
        // The selection has its own background, which wins. Both are the item's style,
        // under the spans, so a pill keeps its own.
        let style = match self.row_background(i) {
            Some(tint) if tint.selected => self.context.theme.selection(),
            Some(tint) => Style::new().bg(tint.color),
            None => Style::new(),
        };
        (text, style, title)
    }
}

/// First line of the list to show: the previous one, moved only as far as it takes to
/// show the selected item whole, and the items around it when they fit, without
/// scrolling past one blank row below the last item.
fn list_scroll(previous: usize, heights: &[usize], selected: usize, height: usize) -> usize {
    let start_of = |i: usize| heights[..i.min(heights.len())].iter().sum::<usize>();
    let total = start_of(heights.len()) + 1;
    let mut top = previous;
    if selected < heights.len() {
        let (start, end) = (start_of(selected), start_of(selected + 1));
        let after = (start, start_of(selected + 2).max(end + 1));
        let before = (start_of(selected.saturating_sub(1)), end);
        // Each one wins over the ones before it when they don't all fit: the item
        // itself, and the neighbour on the side it is moving to. With no room for a
        // row on each side of it, only the item.
        let neighbours = match () {
            () if end - start + 2 > height => vec![],
            () if start < previous => vec![after, before],
            () => vec![before, after],
        };
        for (from, to) in neighbours.into_iter().chain([(start, end)]) {
            if to > top + height {
                top = to.saturating_sub(height);
            }
            if from < top {
                top = from;
            }
        }
    }
    top.min(total.saturating_sub(height))
}

#[cfg(test)]
mod tests {
    use nudo_core::model::TaskId;
    use ratatui::style::Color;
    use uuid::Uuid;

    use super::super::row_layout::testing::{Tasks, task};
    use super::*;
    use crate::tui::app::SectionKey;
    use crate::tui::shared::theme::Theme;

    fn section(key: SectionKey, title: &str) -> Row {
        Row::Section {
            key,
            title: title.into(),
            count: 1,
            more: 0,
            collapsed: false,
        }
    }

    fn task_row(n: u128) -> Row {
        Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(n)),
            depth: 0,
            subtasks: crate::tui::app::Subtasks::None,
        }
    }

    fn list<'a>(tasks: &'a Tasks, rows: &'a [Row], load: &'a LoadState) -> TaskList<'a> {
        TaskList {
            load,
            rows,
            context: tasks.context(false),
            selected: 3,
            show_selection: true,
            searching: false,
            free: false,
            selection: None,
            draft: None,
            panel: PanelProps {
                focused: true,
                framed: false,
                nav: None,
            },
        }
    }

    fn screen(buf: &Buffer) -> Vec<String> {
        let Rect { width, height, .. } = buf.area;
        (0..height)
            .map(|y| {
                let row: String = (0..width).map(|x| buf[(x, y)].symbol()).collect();
                row.trim_end().to_string()
            })
            .collect()
    }

    #[test]
    fn sections_are_a_blank_line_apart_and_the_map_gives_each_line_its_row() {
        let tasks = Tasks {
            tasks: vec![task(1, "milk", Some("2026-10-19")), task(2, "bread", None)],
            highlighted: vec![TaskId::from_uuid(Uuid::from_u128(1))],
        };
        let rows = [
            section(SectionKey::Today, "Today"),
            task_row(1),
            section(SectionKey::NoDate, "No date"),
            task_row(2),
        ];
        let area = Rect::new(0, 0, 20, 6);
        let mut buf = Buffer::empty(area);
        let mut top = 0;
        let map = list(&tasks, &rows, &LoadState::Ready).render(area, &mut buf, &mut top);
        assert_eq!(
            screen(&buf),
            [
                "  ⏷ Today  1",
                "   ○ milk",
                "",
                "  ⏷ No date  1",
                "▐  ○ bread",
                ""
            ]
        );
        assert_eq!(
            map.rows.lines,
            [Some(0), Some(1), None, Some(2), Some(3)],
            "nothing below the last row"
        );
        // Its first column is the margin that takes the selection bar.
        assert_eq!(map.rows.inner, Rect::new(1, 0, 19, 6));
        assert!(map.nav.is_none());
        let theme = Theme::default();
        assert_eq!(buf[(5, 1)].bg, theme.highlight().bg.unwrap());
        assert_eq!(buf[(5, 4)].bg, theme.selection().bg.unwrap());
    }

    /// A task with a parent of two subtasks between two plain tasks.
    fn subtask_tree() -> (Tasks, [Row; 6]) {
        let tasks = Tasks {
            tasks: vec![
                task(1, "milk", None),
                task(2, "bread", None),
                task(3, "rye", None),
                task(4, "oat", None),
                task(5, "eggs", None),
            ],
            highlighted: vec![],
        };
        let subtask = |n: u128| Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(n)),
            depth: 1,
            subtasks: crate::tui::app::Subtasks::None,
        };
        let rows = [
            section(SectionKey::NoDate, "No date"),
            task_row(1),
            Row::Task {
                id: TaskId::from_uuid(Uuid::from_u128(2)),
                depth: 0,
                subtasks: crate::tui::app::Subtasks::Shown,
            },
            subtask(3),
            subtask(4),
            task_row(5),
        ];
        (tasks, rows)
    }

    #[test]
    fn the_comfortable_density_leaves_a_line_under_headers_and_a_rule_between_siblings() {
        let (tasks, rows) = subtask_tree();
        let area = Rect::new(0, 0, 20, 12);
        let draw = |show_selection: bool| {
            let mut buf = Buffer::empty(area);
            let mut comfortable = list(&tasks, &rows, &LoadState::Ready);
            comfortable.context.density = Density::Comfortable;
            comfortable.show_selection = show_selection;
            let map = comfortable.render(area, &mut buf, &mut 0);
            (buf, map)
        };
        let (buf, map) = draw(false);
        assert_eq!(
            screen(&buf),
            [
                "  ⏷ No date  1",
                "",
                "   ○ milk",
                "   ╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌",
                "   ○ bread        ⏶",
                "   │",
                "   ├──○ rye",
                "   │  ╌╌╌╌╌╌╌╌╌╌╌╌╌",
                "   ╰──○ oat",
                "",
                "   ○ eggs",
                ""
            ],
            "a rule only between siblings, indented like them; blank under a parent and \
             under its last subtask"
        );
        assert_eq!(
            map.rows.lines,
            [
                Some(0),
                Some(1),
                Some(1),
                Some(2),
                Some(2),
                Some(3),
                Some(3),
                Some(4),
                Some(4),
                Some(5),
                Some(5)
            ]
        );
        let theme = Theme::default();
        assert_eq!(buf[(3, 3)].fg, theme.separator());
        // The selection takes the half of each line around it next to it, rules and all,
        // up to where the rules run, and the bar only its own row.
        let (buf, _) = draw(true);
        let lines = screen(&buf);
        // Without a frame, the margin before the list's first column takes the bar.
        let band = |half: &str| format!(" {}│{}", half.repeat(2), half.repeat(16));
        assert_eq!(lines[5], band("▄"), "the trunk goes through the selection");
        assert_eq!(lines[6], "▐  ├──○ rye");
        assert_eq!(lines[7], band("▀"));
        assert_eq!(lines[3], "   ╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌", "only the selected task's");
        assert_eq!(buf[(4, 5)].fg, theme.selection_bg());
        assert_eq!(buf[(4, 5)].bg, Color::Reset);
        assert_eq!(buf[(3, 5)].fg, theme.dim_color());
        assert_eq!(buf[(3, 5)].bg, Color::Reset);
    }

    #[test]
    fn a_first_task_with_no_header_keeps_the_line_the_selection_takes_half_of() {
        let (tasks, rows) = subtask_tree();
        // A lone section has no header: the list starts with a task.
        let rows = &rows[1..];
        let area = Rect::new(0, 0, 20, 12);
        let mut buf = Buffer::empty(area);
        let mut view = list(&tasks, rows, &LoadState::Ready);
        view.context.density = Density::Comfortable;
        view.selected = 0;
        let map = view.render(area, &mut buf, &mut 0);
        let lines = screen(&buf);
        assert_eq!(lines[0], format!(" {}", "▄".repeat(19)), "{lines:?}");
        assert_eq!(lines[1], "▐  ○ milk");
        assert_eq!(map.rows.lines[..2], [Some(0), Some(0)]);
    }

    #[test]
    fn the_trunk_goes_through_the_selection_only_where_the_gap_has_it() {
        let (tasks, rows) = subtask_tree();
        let area = Rect::new(0, 0, 20, 12);
        // Without a frame, the margin before the list's first column takes the bar.
        let band = |half: &str| format!(" {}│{}", half.repeat(2), half.repeat(16));
        // The parent has the trunk only below; the last subtask only above.
        let select = |selected: usize| {
            let mut buf = Buffer::empty(area);
            let mut view = list(&tasks, &rows, &LoadState::Ready);
            view.context.density = Density::Comfortable;
            view.selected = selected;
            view.render(area, &mut buf, &mut 0);
            screen(&buf)
        };
        let lines = select(2);
        assert_eq!(lines[3], format!(" {}", "▄".repeat(19)));
        assert_eq!(lines[5], band("▀"));
        let lines = select(4);
        assert_eq!(lines[7], band("▄"));
        assert_eq!(
            lines[9],
            format!(" {}", "▀".repeat(19)),
            "no trunk after the last"
        );
    }

    #[test]
    fn the_trunk_goes_through_the_selection_inside_a_frame() {
        let (tasks, rows) = subtask_tree();
        let area = Rect::new(0, 0, 22, 14);
        let mut buf = Buffer::empty(area);
        let mut view = list(&tasks, &rows, &LoadState::Ready);
        view.context.density = Density::Comfortable;
        view.panel.framed = true;
        view.render(area, &mut buf, &mut 0);
        let lines = screen(&buf);
        let at = lines.iter().position(|l| l.contains("rye")).unwrap();
        assert!(lines[at - 1].contains("▄│▄"), "{lines:?}");
        assert!(lines[at + 1].contains("▀│▀"), "{lines:?}");
    }

    fn last_task_rows() -> [Row; 4] {
        [
            section(SectionKey::Overdue, "Overdue"),
            task_row(1),
            section(SectionKey::NoDate, "No date"),
            task_row(2),
        ]
    }

    fn two_tasks() -> Tasks {
        Tasks {
            tasks: vec![task(1, "one", None), task(2, "two", None)],
            highlighted: vec![],
        }
    }

    #[test]
    fn the_last_comfortable_task_takes_half_the_line_below_it() {
        let (tasks, rows) = (two_tasks(), last_task_rows());
        let theme = Theme::default();
        let area = Rect::new(0, 0, 20, 8);
        let mut buf = Buffer::empty(area);
        let mut view = list(&tasks, &rows, &LoadState::Ready);
        view.context.density = Density::Comfortable;
        let map = view.render(area, &mut buf, &mut 0);
        let lines = screen(&buf);
        assert_eq!(lines[5], format!(" {}", "▄".repeat(19)));
        assert_eq!(lines[6], "▐  ○ two");
        assert_eq!(lines[7], format!(" {}", "▀".repeat(19)));
        assert_eq!(buf[(5, 7)].fg, theme.selection_bg());
        assert_eq!(buf[(5, 7)].bg, Color::Reset);
        assert_eq!(
            map.rows.lines,
            [
                Some(0),
                Some(1),
                Some(1),
                None,
                Some(2),
                Some(3),
                Some(3),
                Some(3)
            ],
            "a gap belongs to the task below, but the one before a header to none; the half \
             lines around the selected task are its own"
        );
    }

    #[test]
    fn the_last_comfortable_task_framed_keeps_its_bar_on_the_title_row() {
        let (tasks, rows) = (two_tasks(), last_task_rows());
        let area = Rect::new(0, 0, 20, 9);
        let mut buf = Buffer::empty(area);
        let mut view = list(&tasks, &rows, &LoadState::Ready);
        view.context.density = Density::Comfortable;
        view.panel.framed = true;
        view.render(area, &mut buf, &mut 0);
        let lines = screen(&buf);
        let at = lines.iter().position(|l| l.contains("two")).unwrap();
        assert!(lines[at].starts_with('▐'), "{lines:?}");
        assert!(lines[at + 1].starts_with("│▀"), "{lines:?}");
        assert!(!lines[at - 1].starts_with('▐'));
        assert!(lines[at + 2].starts_with('└') || lines[at + 2].starts_with('╰'));
    }

    #[test]
    fn no_half_line_below_the_last_task_when_it_does_not_apply() {
        let (tasks, rows) = (two_tasks(), last_task_rows());
        let tail = |height: u16, setup: &dyn Fn(&mut TaskList)| {
            let area = Rect::new(0, 0, 20, height);
            let mut buf = Buffer::empty(area);
            let mut view = list(&tasks, &rows, &LoadState::Ready);
            view.context.density = Density::Comfortable;
            setup(&mut view);
            view.render(area, &mut buf, &mut 0);
            screen(&buf)
        };
        let has_lower = |lines: &[String]| lines.iter().any(|l| l.starts_with(" ▀"));
        assert!(has_lower(&tail(8, &|_| {})));
        assert!(!has_lower(&tail(8, &|v| v.show_selection = false)));
        assert!(!has_lower(
            &tail(8, &|v| v.context.density = Density::Compact)
        ));
        assert!(!has_lower(&tail(8, &|v| v.selected = 2)));
        // One line short, the list scrolls to keep the line below the last task in sight.
        assert!(has_lower(&tail(7, &|_| {})));
        assert!(!has_lower(&tail(7, &|v| v.show_selection = false)));
        // Scrolled freely by hand so that line is below the area: nothing is drawn.
        let area = Rect::new(0, 1, 20, 6);
        let outer = Rect::new(0, 0, 20, 9);
        let mut buf = Buffer::empty(outer);
        let mut view = list(&tasks, &rows, &LoadState::Ready);
        view.context.density = Density::Comfortable;
        view.free = true;
        view.render(area, &mut buf, &mut 0);
        let lines = screen(&buf);
        assert!(!has_lower(&lines), "{lines:?}");
        assert_eq!(lines[0], "", "nothing above the area");
        assert_eq!(lines[7], "", "nothing below the area");
        assert_eq!(lines[8], "", "nothing below the area");
    }

    #[test]
    fn the_comfortable_list_scrolls_to_show_the_next_task_and_the_header() {
        let tasks = Tasks {
            tasks: (1..=8).map(|n| task(n, &format!("t{n}"), None)).collect(),
            highlighted: vec![],
        };
        let mut rows = vec![section(SectionKey::NoDate, "S")];
        rows.extend((1..=8).map(task_row));
        let area = Rect::new(0, 0, 16, 6);
        let mut top = 0;
        let mut draw = |selected: usize| {
            let mut comfortable = list(&tasks, &rows, &LoadState::Ready);
            comfortable.context.density = Density::Comfortable;
            comfortable.selected = selected;
            let mut buf = Buffer::empty(area);
            comfortable.render(area, &mut buf, &mut top);
            screen(&buf).join("\n")
        };
        for selected in 1..8 {
            let screen = draw(selected);
            assert!(screen.contains(&format!("t{}", selected + 1)), "{screen}");
        }
        for selected in (1..8).rev() {
            let screen = draw(selected);
            assert!(screen.contains(&format!("t{selected}")), "{screen}");
            if selected > 1 {
                assert!(screen.contains(&format!("t{}", selected - 1)), "{screen}");
            }
        }
        assert!(
            draw(1).starts_with("  ⏷ S"),
            "the header above the first task"
        );
    }

    #[test]
    fn a_lone_list_that_scrolls_leaves_a_blank_column_before_its_scrollbar() {
        let tasks = Tasks {
            tasks: (1..=6).map(|i| task(i, &"x".repeat(40), None)).collect(),
            highlighted: vec![],
        };
        let rows: Vec<Row> = (1..=6).map(task_row).collect();
        let area = Rect::new(0, 0, 20, 4);
        let mut buf = Buffer::empty(area);
        let map = list(&tasks, &rows, &LoadState::Ready).render(area, &mut buf, &mut 0);
        assert!(map.scrollbar.is_some());
        // Words too long for a row are cut before it: no text reaches the column before
        // the scrollbar.
        for y in 0..4 {
            assert_eq!(buf[(18, y)].symbol(), " ", "{:?}", screen(&buf));
        }
    }

    #[test]
    fn a_comfortable_task_as_tall_as_the_list_shows_whole() {
        let tasks = Tasks {
            tasks: vec![
                task(1, "a", None),
                task(2, "aaaa bbbb cccc", None),
                task(3, "c", None),
            ],
            highlighted: vec![],
        };
        let rows: Vec<Row> = (1..=3).map(task_row).collect();
        // One column more than the rows take: the list scrolls, which leaves it blank. The
        // rows keep two more at the end, for the fold marker.
        let area = Rect::new(0, 0, 13, 3);
        let mut comfortable = list(&tasks, &rows, &LoadState::Ready);
        comfortable.context.density = Density::Comfortable;
        comfortable.selected = 1;
        let mut buf = Buffer::empty(area);
        comfortable.render(area, &mut buf, &mut 0);
        let lines = screen(&buf);
        assert!(lines[0].contains("aaaa"), "{lines:?}");
        assert!(lines[2].contains("cccc"), "{lines:?}");
    }

    #[test]
    fn an_empty_list_says_why() {
        let tasks = Tasks::default();
        let area = Rect::new(0, 0, 30, 3);
        let draw = |load: LoadState| {
            let mut buf = Buffer::empty(area);
            let map = list(&tasks, &[], &load).render(area, &mut buf, &mut 0);
            assert_eq!(map.rows.lines, []);
            screen(&buf)
        };
        let loading = draw(LoadState::Loading);
        assert_eq!(loading[0], "", "{loading:?}");
        assert_eq!(
            loading[1],
            format!("{}Loading…", " ".repeat(11)),
            "{loading:?}"
        );
        let failed = draw(LoadState::Failed("refused".into()));
        assert_eq!(failed[0], "  refused");
        assert!(failed[1].starts_with("  Press r"), "{failed:?}");
    }

    #[test]
    fn a_free_list_keeps_its_offset_and_stops_at_the_last_screen() {
        let tasks = Tasks {
            tasks: (1..=6).map(|n| task(n, "milk", None)).collect(),
            highlighted: vec![],
        };
        let rows: Vec<Row> = (1..=6).map(task_row).collect();
        let area = Rect::new(0, 0, 20, 3);
        let draw = |top: usize| {
            let mut free = list(&tasks, &rows, &LoadState::Ready);
            (free.selected, free.free) = (0, true);
            let mut top = top;
            let map = free.render(area, &mut Buffer::empty(area), &mut top);
            (top, map.rows.lines.first().copied().flatten())
        };
        // The selection is off screen, and the list stays where it was.
        assert_eq!(draw(2), (2, Some(2)));
        // Six rows and the blank one below them: the last screen starts at line 4.
        assert_eq!(draw(9), (4, Some(4)));
    }

    #[test]
    fn the_list_scrolls_by_lines_to_show_the_selection_and_its_neighbours() {
        let heights = [3, 3, 3, 3, 3];
        // From the top, the item after the selection comes into sight whole.
        assert_eq!(list_scroll(0, &heights, 0, 7), 0);
        assert_eq!(list_scroll(0, &heights, 1, 7), 2);
        // Going up, the item before it does.
        assert_eq!(list_scroll(9, &heights, 2, 7), 3);
        // With no room for the neighbours, the selection still shows whole.
        assert_eq!(list_scroll(0, &heights, 2, 4), 5);
        assert_eq!(list_scroll(0, &heights, 2, 5), 6);
        // The end shows the blank row below the last item, and no more.
        assert_eq!(list_scroll(0, &heights, 4, 7), 9);
        assert_eq!(list_scroll(100, &heights, 4, 7), 9);
        // A list that fits starts at the top.
        assert_eq!(list_scroll(5, &heights, 4, 40), 0);
    }
}
