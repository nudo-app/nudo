//! The list: its rows, scrolled by lines to keep the selection in sight, or why there are
//! none. Every row is measured, to scroll; only the ones on screen are built.

use ratatui::buffer::Buffer;
use ratatui::layout::{Margin, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Paragraph, Widget, Wrap};

use super::panel::{PanelProps, PanelScrollbar, bar_against_frame, button_on_top, panel};
use super::row_layout::{ListItem, ListRows, RowContext};
use super::task_row::row_text;
use crate::tui::app::frame_map::{Nav, PanelMap, PanelScroll, ScrollPanel};
use crate::tui::app::{LoadState, Row};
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
    pub panel: PanelProps,
}

/// Where the list drew its rows, and its button.
pub(in crate::tui) struct ListMap {
    /// The row each line shows.
    pub rows: PanelMap<usize>,
    pub nav: Option<(Rect, Nav)>,
    /// Its scrollbar, when the rows do not fit.
    pub scrollbar: Option<PanelScroll>,
}

impl<'a> TaskList<'a> {
    /// Draws the list in `outer`, scrolled from `top`, which it settles for this frame, and
    /// returns where it drew each row. With a button, the first row inside the frame is
    /// for it.
    pub(in crate::tui) fn render(self, outer: Rect, buf: &mut Buffer, top: &mut usize) -> ListMap {
        let area = if self.panel.framed {
            panel(outer, buf, self.panel.focused, self.context.theme)
        } else {
            outer
        };
        let (nav, area) = button_on_top(
            area,
            self.panel.nav,
            self.context.icons,
            buf,
            self.context.theme,
        );
        let (lines, scrollbar) = match self.message(area) {
            Some((message, at)) => {
                message.render(at, buf);
                (Vec::new(), None)
            }
            None => self.render_rows(outer, area, buf, top),
        };
        ListMap {
            rows: PanelMap {
                area: outer,
                inner: area,
                lines,
            },
            nav,
            scrollbar,
        }
    }

    /// What the list says instead of rows, and where: why the first load failed, or that it
    /// is loading, or that there is nothing to show.
    fn message(&self, area: Rect) -> Option<(Paragraph<'a>, Rect)> {
        let theme = self.context.theme;
        if let LoadState::Failed(why) | LoadState::Stopped(why) = self.load {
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
            return Some((Paragraph::new(lines).wrap(Wrap { trim: false }), inner));
        }
        if !self.rows.is_empty() {
            return None;
        }
        let message = if *self.load == LoadState::Loading {
            fl!("tui-loading")
        } else if !self.searching {
            fl!("tui-empty-list")
        } else {
            fl!("tui-empty-search")
        };
        Some((
            Paragraph::new(Line::styled(format!(" {message}"), theme.dim())),
            area,
        ))
    }

    /// Draws the rows on screen in `area`, inside `outer`, and returns the row of each
    /// line and the scrollbar, if the rows do not fit. Scrolled by lines, not by items, so a task that doesn't fit is cut at the
    /// bottom instead of leaving the rows below the last whole one blank.
    fn render_rows(
        &self,
        outer: Rect,
        area: Rect,
        buf: &mut Buffer,
        top: &mut usize,
    ) -> (Vec<Option<usize>>, Option<PanelScroll>) {
        let mut rows = ListRows::new(self.context, area.width as usize);
        let (items, selected) = rows.items(self.rows, self.selected);
        let heights: Vec<usize> = items.iter().map(|item| item.height).collect();
        let content_rows: usize = heights.iter().sum();
        let height = area.height as usize;
        *top = if self.free {
            // Where `list_scroll` stops too, so that going back to the selection is no jump.
            (*top).min((content_rows + 1).saturating_sub(height))
        } else {
            list_scroll(*top, &heights, selected, height)
        };
        let top = *top;
        let mut lines = Vec::with_capacity(height);
        let mut y = 0;
        for item in &items {
            let (start, end) = (y, y + item.height);
            y = end;
            if end <= top {
                continue;
            }
            if start >= top + height {
                break;
            }
            let (text, style) = self.item_text(&mut rows, item);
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
            lines.extend(std::iter::repeat_n(item.row, shown_rows as usize));
        }
        let PanelProps {
            focused, framed, ..
        } = self.panel;
        if framed && focused {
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
        (lines, scrollbar.flatten())
    }

    /// The text of an item on screen and its style.
    fn item_text(&self, rows: &mut ListRows, item: &ListItem) -> (Text<'static>, Style) {
        let Some(i) = item.row else {
            return (Text::raw(""), Style::new());
        };
        let row = &self.rows[i];
        let selected = self.show_selection && self.selected == i;
        let text = row_text(rows, row, item.section, selected);
        debug_assert_eq!(text.height(), item.height, "row {i} was measured wrong");
        // The selection has its own background, which wins. Both are the item's style,
        // under the spans, so a pill keeps its own.
        let RowContext { source, theme, .. } = self.context;
        let style = match row {
            _ if selected => theme.selection(),
            Row::Task { id, .. } if source.is_highlighted(*id) => theme.highlight(),
            _ => Style::new(),
        };
        (text, style)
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
            done: 0,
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
                " ▾ Today  1",
                "   ○ milk",
                "",
                " ▾ No date  1",
                "▌  ○ bread",
                ""
            ]
        );
        assert_eq!(
            map.rows.lines,
            [Some(0), Some(1), None, Some(2), Some(3)],
            "nothing below the last row"
        );
        assert_eq!(map.rows.inner, area);
        assert!(map.nav.is_none());
        let theme = Theme::default();
        assert_eq!(buf[(5, 1)].bg, theme.highlight().bg.unwrap());
        assert_eq!(buf[(5, 4)].bg, theme.selection().bg.unwrap());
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
        assert_eq!(draw(LoadState::Loading)[0], " Loading…");
        let failed = draw(LoadState::Failed("refused".into()));
        assert_eq!(failed[0], " refused");
        assert!(failed[1].starts_with(" Press r"), "{failed:?}");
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
