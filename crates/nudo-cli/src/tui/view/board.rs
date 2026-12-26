//! The factory view as a board: a column per section of the list's rows, each with its
//! header fixed above a [`TaskList`] of its tasks, which scrolls on its own. When not all
//! fit, a window of them shows, with `‹` and `›` in the headers at its ends.

use std::ops::Range;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::{Paragraph, Widget};

use super::list::{Narrowed, TaskList};
use super::panel::{PanelProps, bar_against_frame, button_on_frame, panel};
use super::row_layout::{ListRows, RowContext};
use super::task_row::row_text_and_title;
use super::task_tree::Branch;
use crate::tui::app::frame_map::{
    BoardColumn, BoardDrawn, DraftDrawn, ListDrawn, Nav, PanelMap, PanelScroll, ScrollPanel,
};
use crate::tui::app::select::{ListText, Selection};
use crate::tui::app::{BoardScroll, DraftRow, LoadState, Row, board_columns};
use crate::tui::shared::layout::{BOARD_GAP, board_widths};
use crate::tui::shared::text::truncate;

/// The cells of a header before its title: the fold arrow and a space on each side of it.
const HEADER_LEAD: usize = 3;

/// The sections of the factory view and how the board sits on screen.
pub(in crate::tui) struct Board<'a> {
    pub rows: &'a [Row],
    pub context: RowContext<'a>,
    /// The index of the selected row.
    pub selected: usize,
    /// The selection shows.
    pub show_selection: bool,
    /// The mouse scrolled the board: it stays where it is instead of following the
    /// selection, while it keeps the width of `last_width`.
    pub free: bool,
    /// The width of the board in the last frame, if it drew one.
    pub last_width: Option<u16>,
    pub scroll: &'a BoardScroll,
    pub selection: Option<&'a Selection>,
    /// The title of a task being edited in its row.
    pub draft: Option<DraftRow<'a>>,
    pub panel: PanelProps,
}

/// What the board drew, and what goes to the shared fields of the map.
pub(in crate::tui) struct BoardMap {
    pub list: ListDrawn,
    pub board: BoardDrawn,
    pub nav: Option<(Rect, Nav)>,
    pub scrollbars: Vec<PanelScroll>,
    pub draft: Option<DraftDrawn>,
}

/// What the columns drew.
#[derive(Default)]
struct Columns {
    drawn: Vec<BoardColumn>,
    texts: Vec<ListText>,
    scrollbars: Vec<PanelScroll>,
    draft: Option<DraftDrawn>,
}

impl<'a> Board<'a> {
    pub(in crate::tui) fn render(mut self, outer: Rect, buf: &mut Buffer) -> BoardMap {
        let (icons, theme) = (self.context.icons, self.context.theme);
        let area = if self.panel.framed {
            panel(outer, buf, self.panel.focused, theme)
        } else {
            // The margin of the list without a frame.
            Rect {
                x: outer.x.saturating_add(1),
                width: outer.width.saturating_sub(1),
                ..outer
            }
        };
        let nav = button_on_frame(outer, self.panel.nav, icons, buf, theme);
        let sections = board_columns(self.rows);
        let widths = board_widths(area.width, sections.len());
        let draft_column = self.draft.as_ref().map(|draft| {
            sections
                .iter()
                .position(|c| c.start < draft.slot && draft.slot <= c.end)
                .unwrap_or(0)
        });
        // The column the board keeps in sight: the draft's, else the selected row's.
        let focus = draft_column
            .or_else(|| sections.iter().position(|c| c.contains(&self.selected)))
            .unwrap_or(0);
        let follow = !self.free || draft_column.is_some() || self.last_width != Some(area.width);
        let shown = widths.len();
        let mut first = self.scroll.first.min(sections.len() - shown);
        if follow && shown > 0 {
            first = first.clamp((focus + 1).saturating_sub(shown), focus);
        }
        let mut scroll = BoardScroll {
            first,
            tops: self.scroll.tops.clone(),
        };
        let mut drawn = Columns::default();
        let mut arrows = Vec::new();
        let mut x = area.x;
        for (k, width) in widths.into_iter().enumerate() {
            let at = first + k;
            let column = Rect { x, width, ..area };
            x += width + BOARD_GAP;
            // Between columns, and after the last one when two cells are left beside it:
            // with a single one the line would double the frame.
            if k + 1 < shown || column.right() + 1 < area.right() {
                for y in area.top()..area.bottom() {
                    buf[(column.right(), y)]
                        .set_symbol("│")
                        .set_style(theme.dim());
                }
            }
            let section = sections[at].clone();
            let left = (k == 0 && at > 0).then(|| lead_row(&sections[at - 1]));
            let right = (k + 1 == shown)
                .then(|| sections.get(at + 1).map(lead_row))
                .flatten();
            self.header(column, &section, (left, right), buf, &mut arrows);
            let draft = (draft_column == Some(at))
                .then(|| self.draft.take())
                .flatten();
            self.column(
                column,
                section,
                (draft, follow && at == focus),
                buf,
                (&mut drawn, &mut scroll),
            );
        }
        BoardMap {
            list: ListDrawn {
                rows: PanelMap {
                    area: outer,
                    inner: area,
                    lines: Vec::new(),
                },
                text: drawn.texts.into(),
            },
            board: BoardDrawn {
                width: area.width,
                scroll,
                columns: drawn.drawn,
                arrows,
            },
            nav,
            scrollbars: drawn.scrollbars,
            draft: drawn.draft,
        }
    }

    /// The header of `section` in the first line of `column`, with `‹` before it or `›`
    /// after it when there are columns out of sight on that side, `left` and `right` being
    /// the rows a click on them leads to.
    fn header(
        &self,
        column: Rect,
        section: &Range<usize>,
        (left, right): (Option<usize>, Option<usize>),
        buf: &mut Buffer,
        arrows: &mut Vec<(Rect, usize)>,
    ) {
        let theme = self.context.theme;
        let Some(Row::Section {
            key,
            title,
            count,
            more,
            collapsed,
        }) = self.rows.get(section.start)
        else {
            return;
        };
        if column.height == 0 {
            return;
        }
        let selected = self.show_selection && self.selected == section.start;
        // The margin takes `‹`, and the selection bar over it.
        let line = Rect {
            x: column.x.saturating_add(1),
            width: column
                .width
                .saturating_sub(1 + u16::from(right.is_some()) * 2),
            height: 1,
            ..column
        };
        let tail = match *more {
            0 => format!("  {count}"),
            more => format!("  {count} · {}", fl!("tui-section-more", count = more)),
        };
        let room = usize::from(line.width).saturating_sub(HEADER_LEAD + Text::from(tail).width());
        let row = Row::Section {
            key: *key,
            title: truncate(title, room.max(1)),
            count: *count,
            more: *more,
            collapsed: *collapsed,
        };
        let mut rows = ListRows::new(self.context, usize::from(line.width));
        let (text, _) = row_text_and_title(&mut rows, &row, None, (selected, Branch::default()));
        let style = if selected {
            theme.selection()
        } else {
            Style::default()
        };
        Paragraph::new(text).style(style).render(line, buf);
        bar_against_frame(line, buf, theme);
        if let Some(row) = left {
            let at = Rect {
                x: column.x,
                width: 2.min(column.width),
                ..line
            };
            // On the margin, where the selection bar goes, or beside it.
            let cell = &mut buf[(column.x + u16::from(selected), column.y)];
            cell.set_symbol("‹").set_style(theme.text());
            arrows.push((at, row));
        }
        if let Some(row) = right {
            let at = Rect {
                x: column.right().saturating_sub(2),
                width: 2.min(column.width),
                height: 1,
                y: column.y,
            };
            buf[(column.right().saturating_sub(1), column.y)]
                .set_symbol("›")
                .set_style(theme.text());
            arrows.push((at, row));
        }
    }

    /// The tasks of `section` below its header, and the column's part of the map. The
    /// column with the selection `follow`s it; the others stay where they were.
    fn column(
        &self,
        column: Rect,
        section: Range<usize>,
        (draft, follow): (Option<DraftRow<'a>>, bool),
        buf: &mut Buffer,
        (drawn, scroll): (&mut Columns, &mut BoardScroll),
    ) {
        let Some(Row::Section { key, .. }) = self.rows.get(section.start) else {
            return;
        };
        let start = section.start;
        let tasks = start + 1..section.end;
        let below = Rect {
            y: column.y.saturating_add(1),
            height: column.height.saturating_sub(1),
            ..column
        };
        let mut lines = vec![Some(start)];
        if !tasks.is_empty() && below.height > 0 {
            let top = scroll.tops.entry(*key).or_default();
            let selected = tasks.contains(&self.selected);
            let list = TaskList {
                load: &LoadState::Ready,
                rows: &self.rows[tasks.clone()],
                context: self.context,
                selected: if selected {
                    self.selected - tasks.start
                } else {
                    0
                },
                show_selection: self.show_selection && selected,
                narrowed_by: Narrowed::Factory,
                welcome: None,
                free: !follow,
                selection: self.selection,
                draft: draft.map(|draft| DraftRow {
                    slot: draft.slot.saturating_sub(tasks.start),
                    ..draft
                }),
                panel: PanelProps {
                    framed: false,
                    nav: None,
                    ..self.panel
                },
                scroll_panel: ScrollPanel::Column(*key),
            };
            let map = list.render(below, buf, top);
            lines.extend(
                map.drawn
                    .rows
                    .lines
                    .iter()
                    .map(|line| line.map(|i| i + tasks.start)),
            );
            drawn.texts.extend(map.drawn.text.iter().cloned());
            drawn.scrollbars.extend(map.scrollbar);
            drawn.draft = drawn.draft.take().or(map.draft);
        }
        lines.truncate(usize::from(column.height));
        drawn.drawn.push(BoardColumn {
            key: *key,
            rows: PanelMap {
                area: column,
                inner: column,
                lines,
            },
        });
    }
}

/// The row a `‹` or a `›` selects in a column out of sight: its first task, or its header.
fn lead_row(section: &Range<usize>) -> usize {
    (section.start + 1).min(section.end - 1)
}
