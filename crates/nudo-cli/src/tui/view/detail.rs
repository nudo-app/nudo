//! The open task: its title, its fields, its subtasks, its notes and its comments, scrolled,
//! with the text selected with the mouse shown reversed.

use std::borrow::Cow;

use chrono::{Local, NaiveDate};
use nudo_core::model::{Task, TaskId};
use ratatui::buffer::Buffer;
use ratatui::layout::{Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use unicode_width::UnicodeWidthStr;

use super::detail_comments;
use super::detail_labels::{self, LabelSpot};
use super::panel::{PanelProps, PanelScrollbar, button_on_top, panel};
use super::task_row::{check_and_title, title_spans};
use crate::tui::app::frame_map::{Nav, PanelMap};
use crate::tui::app::select::{DetailText, Selection, TextRow};
use crate::tui::components::with_selection_bar;
use crate::tui::shared::dates;
use crate::tui::shared::text::{Join, to_u16, wrap_spaced, wrap_spans_spaced};
use crate::tui::shared::theme::{ACCENT, DIM, Theme};
use crate::tui::view::markdown;
use crate::width::pad_to_width;

/// Width of a field's label column in the task detail.
pub(in crate::tui) const LABEL_WIDTH: usize = 9;

/// The open task and what the detail shows of it.
pub(in crate::tui) struct DetailPane<'a> {
    pub task: &'a Task,
    /// The name of its project.
    pub project: Cow<'a, str>,
    /// Its parent, when it is a subtask of a task that is there.
    pub parent: Option<&'a Task>,
    /// Its subtasks, in the order the detail lists them.
    pub subtasks: Vec<&'a Task>,
    /// The subtask the keys act on.
    pub highlighted: Option<TaskId>,
    /// Text dragged over with the mouse in it.
    pub selection: Option<&'a Selection>,
    /// First visible line, as the state has it.
    pub scroll: usize,
    /// The client's today, which its dates are relative to.
    pub today: NaiveDate,
    pub theme: Theme,
    pub icons: bool,
    pub panel: PanelProps,
}

/// Where the detail drew the task, and how far it scrolled it.
pub(in crate::tui) struct DetailMap {
    /// The whole panel, its frame included.
    pub area: Rect,
    /// First visible line, capped at the last screenful.
    pub scroll: usize,
    /// The text as laid out, to select it; `None` when it could not be laid out row for
    /// row.
    pub text: Option<DetailText>,
    /// The subtask each visible line shows, to click it; `None` when the text could not
    /// be laid out row for row.
    pub subtasks: Option<PanelMap<TaskId>>,
    /// Where each label's pill is, with its name, to click it off the task.
    pub labels: Vec<(Rect, String)>,
    pub nav: Option<(Rect, Nav)>,
}

/// A line of the detail, with how it follows the one above, for copying a selection.
type DetailLine = (Line<'static>, Join);

impl DetailPane<'_> {
    /// Draws the task in `area`. Beside another panel it has a frame; alone, it needs none.
    /// With a button, its first row inside the frame is for it.
    pub(in crate::tui) fn render(self, area: Rect, buf: &mut Buffer) -> DetailMap {
        let PanelProps {
            focused, framed, ..
        } = self.panel;
        let (nav, inner) = if framed {
            let content = panel(area, buf, focused);
            let (nav, content) = button_on_top(content, self.panel.nav, self.icons, buf);
            (nav, content.inner(Margin::new(1, 0)))
        } else {
            (None, area.inner(Margin::new(1, 1)))
        };
        let (lines, ids, labels) = self.lines(inner.width as usize);
        let rows: Vec<TextRow> = lines
            .iter()
            .map(|(line, join)| TextRow::new(line, *join))
            .collect();
        let paragraph = Paragraph::new(lines.into_iter().map(|(line, _)| line).collect::<Vec<_>>())
            .wrap(Wrap { trim: false });
        let total = paragraph.line_count(inner.width);
        let last = total.saturating_sub(inner.height as usize);
        let scroll = self.scroll.min(last);
        paragraph.scroll((to_u16(scroll), 0)).render(inner, buf);
        // Every line is laid out to fit already; one the paragraph wraps again (only in a
        // detail too narrow for a field's label) would put the rows out of step with the
        // screen, so then nothing can be selected or clicked.
        let in_step = total == rows.len();
        let subtasks = in_step.then(|| PanelMap {
            area,
            inner,
            lines: ids
                .into_iter()
                .skip(scroll)
                .take(usize::from(inner.height))
                .collect(),
        });
        let labels = if in_step {
            detail_labels::on_screen(labels, inner, scroll)
        } else {
            Vec::new()
        };
        let text = in_step.then(|| {
            self.highlight_selection(inner, scroll, &rows, buf);
            DetailText {
                task: self.task.id,
                inner,
                last,
                rows,
            }
        });
        let thick = focused || !framed;
        PanelScrollbar {
            total,
            top: scroll,
            thick,
        }
        .render(area, inner, buf);
        DetailMap {
            area,
            scroll,
            text,
            subtasks,
            labels,
            nav,
        }
    }

    /// Every line of the detail, `width` columns wide: the title, its labels and a rule, the fields,
    /// the subtasks if it has any, the notes, and the comments if it has any. Next to them, the subtask each line
    /// shows, if any, and where the labels' pills are.
    fn lines(&self, width: usize) -> (Vec<DetailLine>, Vec<Option<TaskId>>, Vec<LabelSpot>) {
        let mut lines = self.title_lines(width);
        let (label_lines, labels) =
            detail_labels::label_lines(self.task, self.theme, self.icons, width, lines.len());
        lines.extend(label_lines);
        lines.push((rule(width), Join::Break));
        lines.extend(self.fields(width));
        let mut ids = vec![None; lines.len()];
        if !self.subtasks.is_empty() {
            let (sub_lines, sub_ids): (Vec<_>, Vec<_>) =
                self.subtask_lines(width).into_iter().unzip();
            lines.extend(sub_lines);
            ids.extend(sub_ids);
        }
        lines.extend(self.notes_lines(width));
        lines.extend(detail_comments::comment_lines(
            self.task,
            self.today,
            self.theme,
            width,
            rule(width),
        ));
        ids.resize(lines.len(), None);
        (lines, ids, labels)
    }

    /// The title with its check, wrapped under itself.
    fn title_lines(&self, width: usize) -> Vec<DetailLine> {
        let task = self.task;
        let (check, title_style) = if task.is_completed() {
            (
                Span::styled("✓ ", Style::new().fg(Color::Green).bold()),
                Style::new().bold().fg(Color::DarkGray),
            )
        } else {
            (Span::styled("○ ", Style::new().bold()), Style::new().bold())
        };
        let title = markdown::inline(&task.title, self.theme);
        wrap_spans_spaced(title, width.saturating_sub(2).max(1))
            .into_iter()
            .enumerate()
            .map(|(i, (row, space))| {
                let (lead, join) = if i == 0 {
                    (check.clone(), Join::Break)
                } else {
                    (Span::raw("  "), Join::Wrap { space, indent: 2 })
                };
                let mut spans = vec![lead];
                spans.extend(title_spans(row, title_style, task.is_completed()));
                (Line::from(spans), join)
            })
            .collect()
    }

    /// The id, the project, the parent, the due date and when it was created and done.
    fn fields(&self, width: usize) -> Vec<DetailLine> {
        let task = self.task;
        let today = self.today;
        let field = |label: String, value: Vec<Span<'static>>| field_lines(&label, value, width);
        let mut lines = field(
            fl!("tui-field-id"),
            vec![Span::styled(task.short_id(), DIM)],
        );
        lines.extend(field(
            fl!("tui-field-project"),
            vec![Span::styled(
                self.project.to_string(),
                Style::new().fg(ACCENT),
            )],
        ));
        if let Some(parent) = self.parent {
            lines.extend(field(
                fl!("tui-field-parent"),
                markdown::inline(&parent.title, self.theme),
            ));
        }
        if let Some(due) = task.due_date {
            let style = match (task.is_completed(), due.cmp(&today)) {
                (true, _) => Style::new(),
                (false, std::cmp::Ordering::Less) => Style::new().fg(Color::Red),
                (false, std::cmp::Ordering::Equal) => Style::new().fg(Color::Yellow),
                (false, std::cmp::Ordering::Greater) => Style::new(),
            };
            lines.extend(field(fl!("tui-field-due"), date_value(due, today, style)));
        }
        let created = task.created_at.with_timezone(&Local).date_naive();
        lines.extend(field(
            fl!("tui-field-created"),
            date_value(created, today, Style::new()),
        ));
        if let Some(done) = task.completed_at {
            let done = done.with_timezone(&Local).date_naive();
            lines.extend(field(
                fl!("tui-field-done"),
                date_value(done, today, Style::new().fg(Color::Green)),
            ));
        }
        lines
    }

    /// The subtasks under a header that counts the done ones, the highlighted one marked
    /// like a selected row of the list. Each line comes with the subtask it shows, if any:
    /// every row of a wrapped title has it.
    fn subtask_lines(&self, width: usize) -> Vec<(DetailLine, Option<TaskId>)> {
        let done = self.subtasks.iter().filter(|t| t.is_completed()).count();
        let mut lines = vec![
            ((Line::raw(""), Join::Break), None),
            (
                (
                    Line::from(vec![
                        Span::styled(fl!("tui-subtasks"), Style::new().bold()),
                        Span::styled(format!("  {done}/{}", self.subtasks.len()), DIM),
                    ]),
                    Join::Break,
                ),
                None,
            ),
            ((rule(width), Join::Break), None),
        ];
        for sub in &self.subtasks {
            let selected = self.highlighted == Some(sub.id);
            let (check, title_style) = check_and_title(sub);
            let title = markdown::inline(&sub.title, self.theme);
            for (i, (row, space)) in wrap_spans_spaced(title, width.saturating_sub(3).max(1))
                .into_iter()
                .enumerate()
            {
                let (lead, join) = if i == 0 {
                    (check.clone(), Join::Break)
                } else {
                    (Span::raw("  "), Join::Wrap { space, indent: 3 })
                };
                // The first column is left for the selection bar.
                let mut spans = vec![Span::raw(" "), lead];
                spans.extend(title_spans(
                    row,
                    title_style,
                    selected || sub.is_completed(),
                ));
                let line = Line::from(spans);
                let line = if selected {
                    self.selected_line(line, width)
                } else {
                    line
                };
                lines.push(((line, join), Some(sub.id)));
            }
        }
        lines
    }

    /// A line of the highlighted subtask: with the selection bar and background, padded
    /// to the full width, so the highlight reads as a row like the list's.
    fn selected_line(&self, line: Line<'static>, width: usize) -> Line<'static> {
        let pad = width.saturating_sub(line.width());
        let mut text = with_selection_bar(line.into());
        let mut line = text.lines.remove(0).style(self.theme.selection());
        line.push_span(Span::raw(" ".repeat(pad)));
        line
    }

    /// The notes under their header, rendered from Markdown, or a line that says there are
    /// none.
    fn notes_lines(&self, width: usize) -> Vec<DetailLine> {
        let mut lines = vec![
            (Line::raw(""), Join::Break),
            (
                Line::styled(fl!("tui-notes"), Style::new().bold()),
                Join::Break,
            ),
            (rule(width), Join::Break),
        ];
        let notes = &self.task.notes_md;
        if notes.trim().is_empty() {
            lines.push((Line::styled(fl!("tui-notes-empty"), DIM), Join::Break));
        } else {
            lines.extend(markdown::render_rows(notes, width, self.theme));
        }
        lines
    }

    /// Shows the text selected in the detail reversed, up to the end of each row's text. A
    /// selection made at another width means nothing once the text is laid out again.
    fn highlight_selection(&self, inner: Rect, scroll: usize, rows: &[TextRow], buf: &mut Buffer) {
        let Some(selection) = self.selection.filter(|s| s.width == inner.width) else {
            return;
        };
        for y in 0..inner.height {
            let row = scroll + usize::from(y);
            let (Some(text), Some((from, to))) = (rows.get(row), selection.columns(row)) else {
                continue;
            };
            let end = to.min(text.width().saturating_sub(1));
            if text.width() == 0 || from > end {
                continue;
            }
            for col in from..=end.min(usize::from(inner.width) - 1) {
                let cell = &mut buf[(inner.x + to_u16(col), inner.y + y)];
                cell.set_style(cell.style().add_modifier(Modifier::REVERSED));
            }
        }
    }
}

/// A rule across the detail, under a header.
fn rule(width: usize) -> Line<'static> {
    Line::styled("─".repeat(width), DIM)
}

/// A field of the task detail: its label, then the value beside it. A value too long for
/// the line wraps under itself, keeping its parts (a date, how far it is) whole where it
/// can; when even that leaves too little room, the value goes below the label.
/// Each line comes with how it follows the one above.
fn field_lines(label: &str, value: Vec<Span<'static>>, width: usize) -> Vec<DetailLine> {
    let label = Span::styled(pad_to_width(label, LABEL_WIDTH), DIM);
    let value_width: usize = value.iter().map(|s| s.content.width()).sum();
    if LABEL_WIDTH + value_width <= width {
        let mut spans = vec![label];
        spans.extend(value);
        return vec![(Line::from(spans), Join::Break)];
    }
    let mut wrap = FieldWrap::new(label, width);
    for span in value {
        let pieces = wrap_spaced(&span.content, wrap.room);
        for (i, (piece, spaced)) in pieces.into_iter().enumerate() {
            // Parts of a value are apart, and so are the words of one, unless a word too
            // long for a row was cut.
            wrap.push_piece(piece, i == 0 || spaced, span.style);
        }
    }
    wrap.finish()
}

/// The lines of a field whose value wraps, as [`field_lines`] lays them out.
struct FieldWrap {
    lines: Vec<DetailLine>,
    line: Vec<Span<'static>>,
    /// How `line` follows the one above.
    join: Join,
    /// The columns of `line` taken by the value.
    used: usize,
    /// The columns before the value on every line but the first.
    indent: usize,
    /// The columns the value has on a line.
    room: usize,
    label: Span<'static>,
}

impl FieldWrap {
    /// The value goes beside the label when it leaves it some room, or else below it.
    fn new(label: Span<'static>, width: usize) -> Self {
        let (lines, indent) = if width >= LABEL_WIDTH + 12 {
            (Vec::new(), LABEL_WIDTH)
        } else {
            (vec![(Line::from(label.clone()), Join::Break)], 2)
        };
        Self {
            lines,
            line: Vec::new(),
            join: Join::Break,
            used: 0,
            indent,
            room: width.saturating_sub(indent).max(1),
            label,
        }
    }

    /// Adds `piece` to the line, or to a new one if it does not fit, after a space if the
    /// line has some value already. `space` says whether a line it starts follows the one
    /// above with a space.
    fn push_piece(&mut self, piece: String, space: bool, style: Style) {
        if self.used > 0 && self.used + 1 + piece.width() > self.room {
            self.lines
                .push((Line::from(std::mem::take(&mut self.line)), self.join));
            self.used = 0;
        }
        if self.line.is_empty() {
            self.start_line(space);
        }
        let text = if self.used > 0 {
            format!(" {piece}")
        } else {
            piece
        };
        self.used += text.width();
        self.line.push(Span::styled(text, style));
    }

    /// Starts a line with the label, if it is the first one, or else with the indent.
    fn start_line(&mut self, space: bool) {
        if self.lines.is_empty() {
            self.join = Join::Break;
            self.line.push(self.label.clone());
        } else {
            self.join = Join::Wrap {
                space,
                indent: self.indent,
            };
            self.line.push(Span::raw(" ".repeat(self.indent)));
        }
    }

    fn finish(mut self) -> Vec<DetailLine> {
        if !self.line.is_empty() {
            self.lines.push((Line::from(self.line), self.join));
        }
        self.lines
    }
}

/// A date in full, followed by how far it is from today.
fn date_value(date: NaiveDate, today: NaiveDate, style: Style) -> Vec<Span<'static>> {
    let days = (date - today).num_days();
    let relative = match days {
        0 => fl!("tui-today"),
        1 => fl!("tui-tomorrow"),
        -1 => fl!("tui-yesterday"),
        d if d > 0 => fl!("tui-in-days", count = d),
        d => {
            let ago = -d;
            fl!("tui-days-ago", count = ago)
        }
    };
    vec![
        Span::styled(dates::full(date), style),
        Span::styled(format!(" · {relative}"), DIM),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::row_layout::testing::task;
    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn pane<'a>(task: &'a Task, subtasks: Vec<&'a Task>) -> DetailPane<'a> {
        DetailPane {
            task,
            project: "nudo".into(),
            parent: None,
            subtasks,
            highlighted: None,
            selection: None,
            scroll: 0,
            today: day("2026-10-19"),
            theme: Theme::default(),
            icons: false,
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
    fn the_detail_lines_up_its_fields_and_counts_the_done_subtasks() {
        let parent = task(0xab_c100, "due today", Some("2026-10-19"));
        let mut done = task(0xab_c102, "the second", None);
        done.completed_at = Some("2026-10-18T12:00:00Z".parse().unwrap());
        let open = task(0xab_c101, "the first", None);
        let area = Rect::new(0, 0, 40, 20);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, vec![&open, &done]).render(area, &mut buf);
        let rows = screen(&buf);
        assert_eq!(rows[1], " ○ due today");
        let label = |label: &str| format!(" {}", pad_to_width(label, LABEL_WIDTH));
        assert!(
            rows[3].starts_with(&format!("{}abc100", label("id"))),
            "{rows:#?}"
        );
        assert!(rows[4].starts_with(&format!("{}nudo", label("project"))));
        assert!(rows[5].starts_with(&format!("{}Mon 19 Oct", label("due"))));
        assert_eq!(rows[8], " Subtasks  1/2");
        assert_eq!(rows[10..12], ["  ○ the first", "  ✓ the second"]);
        assert_eq!(map.area, area);
        assert_eq!(map.scroll, 0);
        // Every line of the text, laid out row for row, can be selected.
        let text = map.text.expect("the text as laid out");
        assert_eq!(text.inner, Rect::new(1, 1, 38, 18));
        assert_eq!(text.rows.len(), 15, "{rows:#?}");
        assert_eq!(text.last, 0);
    }

    /// The subtask the map gives each screen row of `buf`, by its title's first word.
    fn subtask_rows(map: &DetailMap, buf: &Buffer, subtasks: &[&Task]) -> Vec<(String, String)> {
        let lines = &map.subtasks.as_ref().expect("the subtasks' lines").lines;
        let rows = screen(buf);
        lines
            .iter()
            .enumerate()
            .filter_map(|(i, id)| {
                let sub = subtasks.iter().find(|t| Some(t.id) == *id)?;
                Some((rows[i + 1].trim().to_string(), sub.title.clone()))
            })
            .collect()
    }

    #[test]
    fn the_map_gives_every_row_of_a_subtask_its_id() {
        let parent = task(0xab_c100, "due today", None);
        let short = task(0xab_c101, "short", None);
        let long = task(
            0xab_c102,
            "a long subtask title that has to wrap over two rows",
            None,
        );
        let subtasks = [&short, &long];
        let area = Rect::new(0, 0, 40, 14);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, subtasks.to_vec()).render(area, &mut buf);
        let inner = Rect::new(1, 1, 38, 12);
        let sub_map = map.subtasks.as_ref().unwrap();
        assert_eq!((sub_map.area, sub_map.inner), (area, inner));
        assert_eq!(sub_map.lines.len(), 12);
        let rows = subtask_rows(&map, &buf, &subtasks);
        assert_eq!(rows.len(), 3, "{:#?}", screen(&buf));
        assert!(rows[0].0.starts_with("○ short"), "{rows:#?}");
        assert!(rows[1].0.starts_with("○ a long"), "{rows:#?}");
        // Every wrapped row of a title is that subtask's.
        assert_eq!(rows[1].1, long.title);
        assert_eq!(rows[2].1, long.title);
        // Not the header, the rule or the notes.
        let first = sub_map.lines.iter().position(Option::is_some).unwrap();
        assert!(screen(&buf)[first + 1].contains("short"));
        assert_eq!(sub_map.lines[first - 1], None);

        // Scrolled, the lines follow what is on screen.
        let mut buf = Buffer::empty(area);
        let mut scrolled = pane(&parent, subtasks.to_vec());
        scrolled.scroll = 3;
        let map = scrolled.render(area, &mut buf);
        assert_eq!(map.scroll, 3);
        let rows = subtask_rows(&map, &buf, &subtasks);
        assert_eq!(rows.len(), 3);
        assert!(rows[0].0.starts_with("○ short"), "{rows:#?}");
        let first_scrolled = map.subtasks.unwrap().lines.iter().position(Option::is_some);
        assert_eq!(first_scrolled, Some(first - 3));
    }

    #[test]
    fn a_detail_too_narrow_for_its_labels_has_no_subtasks_to_click() {
        let parent = task(0xab_c100, "due today", None);
        let sub = task(0xab_c101, "short", None);
        let area = Rect::new(0, 0, 8, 30);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, vec![&sub]).render(area, &mut buf);
        assert!(map.text.is_none());
        assert!(map.subtasks.is_none());
    }

    fn relative(date: &str) -> String {
        let spans = date_value(day(date), day("2026-10-19"), Style::new());
        spans[1].content.to_string()
    }

    #[test]
    fn relative_dates_use_the_right_plural() {
        assert_eq!(relative("2026-10-19"), " · today");
        assert_eq!(relative("2026-10-20"), " · tomorrow");
        assert_eq!(relative("2026-10-18"), " · yesterday");
        assert_eq!(relative("2026-10-21"), " · in 2 days");
        assert_eq!(relative("2026-10-17"), " · 2 days ago");
        assert_eq!(relative("2029-07-16"), " · in 1001 days");
    }
}
