//! Drawing. Wide terminals get a sidebar of views; narrow ones (e.g. a side panel in
//! herdr or tmux) only the list.

use std::time::Duration;

use chrono::{Days, Local, NaiveDate};
use nudo_core::model::Task;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use unicode_width::UnicodeWidthStr;

use super::app::{App, Done, Live, Mode, Row, SectionKey, View};
use crate::output::short_id;

/// Below this width the sidebar is hidden.
pub const SIDEBAR_MIN_WIDTH: u16 = 60;
const SIDEBAR_WIDTH: u16 = 24;
const DETAIL_SIDE_MIN_WIDTH: u16 = 80;
/// Columns left for typing below which an input prompt is shortened.
const INPUT_MIN_WIDTH: usize = 20;

/// Sidebar logo, drawn only when the sidebar is tall enough to keep every view.
#[rustfmt::skip]
const LOGO: [&str; 3] = [
    "╭─╮ ╷ ╷ ┌─╮ ╭─╮",
    "│ │ │ │ │ │ │ │",
    "╵ ╵ ╰─╯ └─╯ ╰─╯",
];

/// Pen path through each letter of the logo, as (row, column) in drawing order.
#[rustfmt::skip]
const LOGO_STROKES: [&[(usize, usize)]; 4] = [
    &[(2, 0), (1, 0), (0, 0), (0, 1), (0, 2), (1, 2), (2, 2)],
    &[(0, 4), (1, 4), (2, 4), (2, 5), (2, 6), (1, 6), (0, 6)],
    &[(0, 8), (1, 8), (2, 8), (2, 9), (2, 10), (1, 10), (0, 10), (0, 9)],
    &[(0, 13), (0, 12), (1, 12), (2, 12), (2, 13), (2, 14), (1, 14), (0, 14)],
];
/// Time the pen takes per cell; it waits a few steps before the first one and lifts for
/// a few between letters.
pub const LOGO_STEP: Duration = Duration::from_millis(30);
const LOGO_DELAY: u32 = 8;
const LOGO_PAUSE: u32 = 3;
/// Glow of the pen and of the cells it just drew, brightest first, from the 256-color
/// palette; past it they settle in the accent. Light backgrounds get deep blues.
const GLOW_DARK: [u8; 5] = [231, 195, 159, 123, 87];
const GLOW_LIGHT: [u8; 5] = [17, 19, 21, 27, 33];

const ACCENT: Color = Color::Cyan;
const DIM: Style = Style::new().fg(Color::DarkGray);

pub fn draw(frame: &mut Frame, app: &App) {
    let header_lines = header_lines(app, frame.area().width);
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(header_lines.len() as u16),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    frame.render_widget(Paragraph::new(header_lines), header);

    let main = if app.sidebar && body.width >= SIDEBAR_MIN_WIDTH {
        let [side, main] =
            Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Min(1)]).areas(body);
        draw_sidebar(frame, app, side);
        main
    } else {
        body
    };
    // A blank line between the header and the list, like the one above the views.
    let [_, main] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(main);

    if app.detail && app.selected_task().is_some() {
        // Side by side when both fit; otherwise the detail takes the whole width.
        if main.width >= DETAIL_SIDE_MIN_WIDTH {
            let [list, detail] =
                Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)])
                    .areas(main);
            draw_list(frame, app, list);
            draw_detail(frame, app, detail, true);
        } else {
            draw_detail(frame, app, main, false);
        }
    } else {
        draw_list(frame, app, main);
    }

    draw_footer(frame, app, footer);
    if app.mode == Mode::Help {
        draw_help(frame, frame.area());
    }
}

/// The view on the left and the connection on the right; when both do not fit on one
/// line, the connection goes above the view.
fn header_lines(app: &App, width: u16) -> Vec<Line<'static>> {
    let mut left = vec![
        Span::styled(" nudo", Style::new().bold().fg(ACCENT)),
        Span::styled(" ▸ ", DIM),
        Span::styled(app.view_title(app.view).to_string(), Style::new().bold()),
    ];
    if !app.filter.is_empty() {
        left.push(Span::styled(
            format!("  /{}", app.filter),
            Style::new().fg(Color::Yellow),
        ));
    }
    if app.done != Done::Recent {
        left.push(Span::styled(format!("  done: {}", app.done.label()), DIM));
    }
    // Connected is the usual state, so the dot alone says it; the others are spelled out.
    let (status, color) = match app.live {
        Live::Connected => ("● ", Color::Green),
        Live::Connecting => ("○ connecting  ", Color::Yellow),
        Live::Offline => ("○ offline  ", Color::Red),
    };
    let left = Line::from(left);
    let right = Line::from(vec![
        Span::styled(status, Style::new().fg(color)),
        Span::styled(format!("{} ", app.server_label), DIM),
    ]);
    if left.width() + 1 + right.width() <= width as usize {
        let pad = width as usize - left.width() - right.width();
        let mut spans = left.spans;
        spans.push(Span::raw(" ".repeat(pad)));
        spans.extend(right.spans);
        vec![Line::from(spans)]
    } else {
        let mut status = vec![Span::raw(" ")];
        status.extend(right.spans);
        vec![Line::from(status), left]
    }
}

fn draw_sidebar(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::new().borders(Borders::RIGHT).border_style(DIM);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let width = inner.width as usize;
    let views = app.views();
    // A blank line above the views; the logo and another blank above that when the
    // views still fit below them.
    let mut lines = vec![Line::raw("")];
    let view_lines = views.len() + usize::from(views.len() > 3);
    if inner.height as usize >= 1 + LOGO.len() + 1 + view_lines {
        lines.extend(logo_lines(app));
        lines.push(Line::raw(""));
    }
    for (i, view) in views.into_iter().enumerate() {
        if i == 3 {
            lines.push(Line::styled("─".repeat(width.saturating_sub(1)), DIM));
        }
        let current = view == app.view;
        let marker = match view {
            View::Project(id) if Some(id) == app.home_project => "▸ ",
            _ if current => "› ",
            _ => "  ",
        };
        let name = app.view_title(view);
        let count = app.view_count(view);
        let count = if count > 0 {
            count.to_string()
        } else {
            String::new()
        };
        let space = width.saturating_sub(marker.width() + count.width() + 1);
        let name = truncate(&name, space);
        let pad = space.saturating_sub(name.width());
        let style = if current {
            Style::new().bold().fg(ACCENT)
        } else {
            Style::new()
        };
        lines.push(Line::from(vec![
            Span::styled(marker, style),
            Span::styled(name, style),
            Span::raw(" ".repeat(pad)),
            Span::styled(count, DIM),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

/// Steps of the pen at which each cell of the logo is drawn.
fn logo_schedule() -> impl Iterator<Item = (u32, (usize, usize))> {
    let mut step = LOGO_DELAY;
    LOGO_STROKES.into_iter().flat_map(move |letter| {
        let start = step;
        step += letter.len() as u32 + LOGO_PAUSE;
        (start..).zip(letter.iter().copied())
    })
}

/// Steps from the first cell until the last one has stopped glowing.
fn logo_steps() -> u32 {
    logo_schedule().last().map_or(0, |(at, _)| at) + GLOW_DARK.len() as u32 + 1
}

/// Step of the pen while the logo is being drawn.
fn logo_step(app: &App) -> Option<u32> {
    let step = app.logo_since?.elapsed().as_millis() / LOGO_STEP.as_millis();
    u32::try_from(step).ok().filter(|&s| s < logo_steps())
}

/// Whether the logo still needs frames to finish drawing itself.
pub fn logo_animating(app: &App) -> bool {
    logo_step(app).is_some()
}

/// The logo, or as much of it as the pen has drawn, the newest cells glowing.
fn logo_lines(app: &App) -> Vec<Line<'static>> {
    let accent = Style::new().bold().fg(ACCENT);
    let grid: Vec<Vec<char>> = LOGO.iter().map(|row| row.chars().collect()).collect();
    let Some(step) = logo_step(app) else {
        return LOGO
            .iter()
            .map(|row| Line::styled(format!("  {row}"), accent))
            .collect();
    };
    let glow = if app.light { GLOW_LIGHT } else { GLOW_DARK };
    let mut styles: Vec<Vec<Option<Style>>> =
        grid.iter().map(|row| vec![None; row.len()]).collect();
    for (at, (row, col)) in logo_schedule().take_while(|&(at, _)| at <= step) {
        styles[row][col] = Some(match glow.get((step - at) as usize) {
            Some(&color) => Style::new().bold().fg(Color::Indexed(color)),
            None => accent,
        });
    }
    grid.iter()
        .zip(styles)
        .map(|(row, styles)| {
            let mut spans = vec![Span::raw("  ")];
            spans.extend(row.iter().zip(styles).map(|(c, style)| match style {
                Some(style) => Span::styled(c.to_string(), style),
                None => Span::raw(" "),
            }));
            Line::from(spans)
        })
        .collect()
}

fn draw_list(frame: &mut Frame, app: &App, area: Rect) {
    let rows = app.rows();
    if rows.is_empty() {
        let message = if app.filter.is_empty() {
            "Nothing here. Press a to add a task."
        } else {
            "No tasks match the search."
        };
        frame.render_widget(
            Paragraph::new(Line::styled(format!(" {message}"), DIM)),
            area,
        );
        return;
    }
    let width = area.width as usize;
    // A blank line before every section but the first. Drawing only: the selection
    // indexes rows, so it is shifted by the gaps above it.
    let mut items = Vec::new();
    let mut selected = app.selected;
    let mut section = None;
    for (i, row) in rows.iter().enumerate() {
        if let Row::Section { key, .. } = row {
            section = Some(*key);
            if i > 0 {
                items.push(ListItem::new(""));
                if i <= app.selected {
                    selected += 1;
                }
            }
        }
        items.push(ListItem::new(row_text(
            app,
            row,
            section,
            width,
            i == app.selected,
        )));
    }
    // Room below the last task: with the scroll padding, reaching the end shows it.
    items.push(ListItem::new(""));
    // Never scroll past the end, so a taller window (or a shorter list) shows from the top.
    let offset = app.list_offset.get().min(last_offset(&items, area.height));
    let list = List::new(items).scroll_padding(1).highlight_style(
        Style::new()
            .bg(selection_bg(app.light))
            .add_modifier(Modifier::BOLD),
    );
    let mut state = ListState::default()
        .with_offset(offset)
        .with_selected(Some(selected));
    frame.render_stateful_widget(list, area, &mut state);
    app.list_offset.set(state.offset());
}

/// Background of the selected row, a shade off the terminal's own. Terminals without
/// 24-bit color (macOS Terminal) misread an RGB one, so they get the nearest of the
/// 256-color palette.
fn selection_bg(light: bool) -> Color {
    static TRUECOLOR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let truecolor = *TRUECOLOR
        .get_or_init(|| std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit"));
    match (light, truecolor) {
        (false, true) => Color::Rgb(58, 64, 92),
        (false, false) => Color::Indexed(238),
        (true, true) => Color::Rgb(204, 212, 238),
        (true, false) => Color::Indexed(252),
    }
}

/// Title of the selected open task: fixed entries of the 256-color palette, so it
/// looks the same in every terminal, lighter on dark backgrounds.
fn selected_fg(light: bool) -> Color {
    if light {
        Color::Indexed(62)
    } else {
        Color::Indexed(105)
    }
}

/// Title of the selected completed task: still faded, but readable on the selection.
fn selected_done_fg(light: bool) -> Color {
    if light {
        Color::Indexed(242)
    } else {
        Color::Indexed(248)
    }
}

/// Lowest offset that still fills the area to the bottom.
fn last_offset(items: &[ListItem], height: u16) -> usize {
    let mut rows = 0;
    for (i, item) in items.iter().enumerate().rev() {
        rows += item.height();
        if rows >= height as usize {
            return i + (rows > height as usize) as usize;
        }
    }
    0
}

/// A list row. The project and due date go beside the title when it fits on one line;
/// otherwise the title wraps across the whole row and they go on a line below it. The
/// date is left out when the section header already says it.
fn row_text<'a>(
    app: &'a App,
    row: &Row,
    section: Option<SectionKey>,
    width: usize,
    selected: bool,
) -> Text<'a> {
    match row {
        Row::Section {
            key,
            title,
            count,
            more,
            collapsed,
        } => {
            let arrow = if *collapsed { "▸" } else { "▾" };
            let color = match key {
                SectionKey::Overdue => Color::Red,
                SectionKey::Today => Color::Yellow,
                SectionKey::Completed | SectionKey::Yesterday => Color::DarkGray,
                _ => ACCENT,
            };
            let mut spans = vec![
                Span::styled(format!(" {arrow} {title}"), Style::new().bold().fg(color)),
                Span::styled(format!("  {count}"), DIM),
            ];
            if *more > 0 {
                spans.push(Span::styled(format!(" · {more} more"), DIM));
            }
            Line::from(spans).into()
        }
        Row::Task { id, depth } => {
            let Some(task) = app.task(*id) else {
                return Text::raw("");
            };
            let indent = "   ".repeat(1 + *depth as usize);
            let (check, title_style) = check_and_title(app, task, selected);
            let notes = if task.notes_md.trim().is_empty() {
                ""
            } else {
                " ≡"
            };
            // Easy to spot on open tasks; faded with the rest of a completed one.
            let notes_style = if task.is_completed() {
                DIM
            } else {
                Style::new().fg(ACCENT)
            };

            // Right side: project (in mixed views) and due date.
            let mut right = Vec::new();
            if app.is_global() {
                right.push(Span::styled(
                    format!(" {}", app.project_name(task.project_id)),
                    DIM,
                ));
            }
            let section_date = match section {
                Some(SectionKey::Today) => Some(app.today),
                Some(SectionKey::Date(d)) => Some(d),
                _ => None,
            };
            if let (Some(due), false) = (task.due_date, task.is_completed())
                && Some(due) != section_date
            {
                let (text, style) = due_label(due, app.today);
                right.push(Span::styled(format!("  {text}"), style));
            }
            let right_width: usize = right.iter().map(|s| s.content.width()).sum::<usize>() + 1;

            let left_width = indent.width() + 2;
            let beside = width.saturating_sub(left_width + right_width + notes.width());
            let below = !right.is_empty() && task.title.width() > beside;
            let space = if below {
                width.saturating_sub(left_width + notes.width())
            } else {
                beside
            };
            let mut title = wrap(&task.title, space.max(1)).into_iter();
            let first = title.next().unwrap_or_default();
            let rest: Vec<String> = title.collect();
            let (first_notes, pad) = if rest.is_empty() {
                (notes, space.saturating_sub(first.width()))
            } else {
                ("", space.saturating_sub(first.width()) + notes.width())
            };

            let mut spans = vec![
                Span::raw(indent),
                check,
                Span::styled(first, title_style),
                Span::styled(first_notes, notes_style),
            ];
            if !below {
                spans.push(Span::raw(" ".repeat(pad)));
                spans.extend(right.iter().cloned());
                spans.push(Span::raw(" "));
            }
            let mut lines = vec![Line::from(spans)];
            let last = rest.len();
            for (i, text) in rest.into_iter().enumerate() {
                let mut spans = vec![
                    Span::raw(" ".repeat(left_width)),
                    Span::styled(text, title_style),
                ];
                if i + 1 == last {
                    spans.push(Span::styled(notes, notes_style));
                }
                lines.push(Line::from(spans));
            }
            if below {
                let mut spans = vec![Span::raw(" ".repeat(left_width))];
                spans.extend(right.into_iter().enumerate().map(|(i, span)| {
                    // Only the gap between the project and the date stays.
                    if i == 0 {
                        Span::styled(span.content.trim_start().to_string(), span.style)
                    } else {
                        span
                    }
                }));
                lines.push(Line::from(spans));
            }
            Text::from(lines)
        }
    }
}

/// The check of a task and the style of its title, in the list or among the subtasks
/// of the open task.
fn check_and_title(app: &App, task: &Task, selected: bool) -> (Span<'static>, Style) {
    if task.is_completed() {
        // Dark gray all but vanishes on the selected row's background.
        let faded = if selected {
            Style::new().fg(selected_done_fg(app.light))
        } else {
            DIM
        };
        (
            Span::styled("✓ ", Style::new().fg(Color::Green)),
            faded.add_modifier(Modifier::CROSSED_OUT),
        )
    } else {
        // The selected open task stands out in color, beyond the row's background.
        let style = if selected {
            Style::new().fg(selected_fg(app.light))
        } else {
            Style::new()
        };
        (Span::styled("○ ", style), style)
    }
}

fn due_label(due: NaiveDate, today: NaiveDate) -> (String, Style) {
    if due < today {
        (
            due.format("%-d %b").to_string(),
            Style::new().fg(Color::Red),
        )
    } else if due == today {
        ("today".into(), Style::new().fg(Color::Yellow))
    } else if Some(due) == today.checked_add_days(Days::new(1)) {
        ("tomorrow".into(), Style::new())
    } else if due < today.checked_add_days(Days::new(7)).unwrap_or(due) {
        (due.format("%a").to_string(), Style::new())
    } else {
        (due.format("%-d %b").to_string(), DIM)
    }
}

/// The open task. Beside the list it is set apart by a border; alone, it needs none.
fn draw_detail(frame: &mut Frame, app: &App, area: Rect, beside: bool) {
    let Some(task) = app.selected_task() else {
        return;
    };
    let borders = if beside { Borders::LEFT } else { Borders::NONE };
    let block = Block::new().borders(borders).border_style(DIM);
    let inner = block.inner(area).inner(ratatui::layout::Margin::new(1, 1));
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let rule = || Line::styled("─".repeat(width), DIM);

    // Header: the title with its check, then a rule.
    let (check, title_style) = if task.is_completed() {
        (
            Span::styled("✓ ", Style::new().fg(Color::Green).bold()),
            Style::new().bold().fg(Color::DarkGray),
        )
    } else {
        (Span::styled("○ ", Style::new().bold()), Style::new().bold())
    };
    let mut lines = Vec::new();
    for (i, text) in wrap(&task.title, width.saturating_sub(2).max(1))
        .into_iter()
        .enumerate()
    {
        let lead = if i == 0 {
            check.clone()
        } else {
            Span::raw("  ")
        };
        lines.push(Line::from(vec![lead, Span::styled(text, title_style)]));
    }
    lines.push(rule());

    // Fields.
    let field = |label: &'static str, value: Vec<Span<'static>>| field_lines(label, value, width);
    lines.extend(field("id", vec![Span::styled(short_id(&task.id), DIM)]));
    lines.extend(field(
        "project",
        vec![Span::styled(
            app.project_name(task.project_id).to_string(),
            Style::new().fg(ACCENT),
        )],
    ));
    if let Some(parent) = task.parent_id.and_then(|id| app.task(id)) {
        lines.extend(field("parent", vec![Span::raw(parent.title.clone())]));
    }
    if let Some(due) = task.due_date {
        let style = match (task.is_completed(), due.cmp(&app.today)) {
            (true, _) => Style::new(),
            (false, std::cmp::Ordering::Less) => Style::new().fg(Color::Red),
            (false, std::cmp::Ordering::Equal) => Style::new().fg(Color::Yellow),
            (false, std::cmp::Ordering::Greater) => Style::new(),
        };
        lines.extend(field("due", date_value(due, app.today, style)));
    }
    let created = task.created_at.with_timezone(&Local).date_naive();
    lines.extend(field(
        "created",
        date_value(created, app.today, Style::new()),
    ));
    if let Some(done) = task.completed_at {
        let done = done.with_timezone(&Local).date_naive();
        lines.extend(field(
            "done",
            date_value(done, app.today, Style::new().fg(Color::Green)),
        ));
    }

    let subtasks = app.subtasks(task.id);
    if !subtasks.is_empty() {
        let done = subtasks.iter().filter(|t| t.is_completed()).count();
        let highlighted = app.detail_subtask().map(|t| t.id);
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::styled("Subtasks", Style::new().bold()),
            Span::styled(format!("  {done}/{}", subtasks.len()), DIM),
        ]));
        lines.push(rule());
        for sub in subtasks {
            let selected = highlighted == Some(sub.id);
            let (check, title_style) = check_and_title(app, sub, selected);
            let line = Line::from(vec![check, Span::styled(sub.title.clone(), title_style)]);
            // Padded to the full width, so the highlight reads as a row like the list's.
            lines.push(if selected {
                let pad = width.saturating_sub(line.width());
                let mut line = line.style(
                    Style::new()
                        .bg(selection_bg(app.light))
                        .add_modifier(Modifier::BOLD),
                );
                line.push_span(Span::raw(" ".repeat(pad)));
                line
            } else {
                line
            });
        }
    }

    lines.push(Line::raw(""));
    lines.push(Line::styled("Notes", Style::new().bold()));
    lines.push(rule());
    if task.notes_md.trim().is_empty() {
        lines.push(Line::styled("None yet. Press n to write some.", DIM));
    } else {
        lines.extend(task.notes_md.trim_end().lines().map(note_line));
    }
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let last = paragraph
        .line_count(inner.width)
        .saturating_sub(inner.height as usize);
    let scroll = app.detail_scroll.get().min(last);
    app.detail_scroll.set(scroll);
    frame.render_widget(paragraph.scroll((scroll as u16, 0)), inner);
}

/// Width of a field's label column in the task detail.
const LABEL_WIDTH: usize = 9;

/// A field of the task detail: its label, then the value beside it. A value too long for
/// the line wraps under itself, keeping its parts (a date, how far it is) whole where it
/// can; when even that leaves too little room, the value goes below the label.
fn field_lines(label: &'static str, value: Vec<Span<'static>>, width: usize) -> Vec<Line<'static>> {
    let label = Span::styled(format!("{label:<LABEL_WIDTH$}"), DIM);
    let value_width: usize = value.iter().map(|s| s.content.width()).sum();
    if LABEL_WIDTH + value_width <= width {
        let mut spans = vec![label];
        spans.extend(value);
        return vec![Line::from(spans)];
    }
    let (mut lines, indent) = if width >= LABEL_WIDTH + 12 {
        (Vec::new(), LABEL_WIDTH)
    } else {
        (vec![Line::from(label.clone())], 2)
    };
    let room = width.saturating_sub(indent).max(1);
    let mut line: Vec<Span<'static>> = Vec::new();
    let mut used = 0;
    for span in value {
        for piece in wrap(&span.content, room) {
            let sep = usize::from(used > 0);
            if used > 0 && used + sep + piece.width() > room {
                lines.push(Line::from(std::mem::take(&mut line)));
                used = 0;
            }
            if line.is_empty() {
                line.push(if lines.is_empty() {
                    label.clone()
                } else {
                    Span::raw(" ".repeat(indent))
                });
            }
            let text = if used > 0 { format!(" {piece}") } else { piece };
            used += text.width();
            line.push(Span::styled(text, span.style));
        }
    }
    if !line.is_empty() {
        lines.push(Line::from(line));
    }
    lines
}

/// A date in full, followed by how far it is from today.
fn date_value(date: NaiveDate, today: NaiveDate, style: Style) -> Vec<Span<'static>> {
    let days = (date - today).num_days();
    let relative = match days {
        0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        -1 => "yesterday".to_string(),
        d if d > 0 => format!("in {d} days"),
        d => format!("{} days ago", -d),
    };
    vec![
        Span::styled(date.format("%a %-d %b %Y").to_string(), style),
        Span::styled(format!(" · {relative}"), DIM),
    ]
}

/// A line of notes, with the commonest Markdown made readable: headings in bold,
/// list bullets and checkboxes as symbols.
fn note_line(line: &str) -> Line<'static> {
    let indent = &line[..line.len() - line.trim_start().len()];
    let rest = line.trim_start();
    if let Some(heading) = rest.strip_prefix('#') {
        let heading = heading.trim_start_matches('#').trim();
        return Line::styled(heading.to_string(), Style::new().bold().fg(ACCENT));
    }
    let (mark, text) = if let Some(t) = rest
        .strip_prefix("- [ ] ")
        .or_else(|| rest.strip_prefix("* [ ] "))
    {
        (Span::raw("○ "), t)
    } else if let Some(t) = ["- [x] ", "- [X] ", "* [x] ", "* [X] "]
        .iter()
        .find_map(|p| rest.strip_prefix(p))
    {
        (Span::styled("✓ ", Style::new().fg(Color::Green)), t)
    } else if let Some(t) = rest.strip_prefix("- ").or_else(|| rest.strip_prefix("* ")) {
        (Span::styled("• ", DIM), t)
    } else {
        return Line::raw(line.to_string());
    };
    Line::from(vec![
        Span::raw(indent.to_string()),
        mark,
        Span::raw(text.to_string()),
    ])
}

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let line = match &app.mode {
        Mode::Input(input) => {
            let mut prompt = format!(" {}: ", input.prompt());
            // Long prompts drop their explanation when it would leave little room to type.
            if (area.width as usize).saturating_sub(prompt.width()) < INPUT_MIN_WIDTH
                && let Some((short, _)) = input.prompt().split_once(" (")
            {
                prompt = format!(" {short}: ");
            }
            let width = (area.width as usize).saturating_sub(prompt.width());
            let chars: Vec<char> = input.text.chars().collect();
            let offset = input_offset(&chars, input.cursor, app.input_offset.get(), width);
            app.input_offset.set(offset);
            let (visible, cursor_x) = input_window(&chars, input.cursor, offset, width);
            let x = area.x + (prompt.width() + cursor_x) as u16;
            frame.set_cursor_position((x.min(area.right().saturating_sub(1)), area.y));
            Line::from(vec![
                Span::styled(prompt, Style::new().fg(ACCENT)),
                Span::raw(visible),
            ])
        }
        Mode::ConfirmDelete { title, .. } => Line::from(vec![
            Span::styled(" Delete ", Style::new().fg(Color::Red)),
            Span::styled(format!("“{title}”"), Style::new().bold()),
            Span::styled(" and its subtasks? y/n", Style::new().fg(Color::Red)),
        ]),
        _ => match &app.status {
            Some((message, true)) => {
                Line::styled(format!(" {message}"), Style::new().fg(Color::Red))
            }
            Some((message, false)) => {
                Line::styled(format!(" {message}"), Style::new().fg(Color::Green))
            }
            None => hints(area.width, app.detail && app.selected_task().is_some()),
        },
    };
    frame.render_widget(Paragraph::new(line), area);
}

/// Key hints that fit the footer, with `? help` always on the right: the help lists
/// every key, so it is the one hint that must not be dropped.
fn hints(width: u16, detail: bool) -> Line<'static> {
    let mut all = vec![
        ("a", "add"),
        ("x", "done"),
        ("d", "due"),
        ("e", "edit"),
        ("n", "notes"),
        ("⏎", "open"),
        ("tab", "view"),
        ("s", "search"),
        ("c", "completed"),
        ("q", "quit"),
    ];
    if detail {
        // First, so a narrow footer still says how to get back to the list.
        all.retain(|(key, _)| *key != "⏎");
        all.insert(0, ("⏎", "close"));
        all.insert(1, ("← →", "prev/next"));
    }
    let hint = |key: &'static str, what: &'static str| {
        [
            Span::styled(format!(" {key}"), Style::new().fg(ACCENT)),
            Span::styled(format!(" {what} "), DIM),
        ]
    };
    let help = hint("?", "help");
    let help_width: usize = help.iter().map(|s| s.content.width()).sum();
    let room = (width as usize).saturating_sub(help_width);

    let mut spans = Vec::new();
    let mut used = 0;
    for (key, what) in all {
        let len = key.width() + what.width() + 3;
        if used + len > room {
            break;
        }
        used += len;
        spans.extend(hint(key, what));
    }
    if help_width <= width as usize {
        spans.push(Span::raw(" ".repeat(room - used)));
        spans.extend(help);
    }
    Line::from(spans)
}

fn draw_help(frame: &mut Frame, area: Rect) {
    let keys = [
        ("j k ↑ ↓", "move (open task: subtasks, scroll)"),
        ("← →", "open task: previous / next"),
        ("g G", "top / bottom"),
        ("tab ⇧tab", "next / prev view"),
        ("1 2 3 4", "Today Upcoming All Inbox"),
        ("0", "starting project"),
        ("⏎", "open / close task, fold section"),
        ("x space", "done / not done"),
        ("a  A", "add task / subtask"),
        ("e", "edit title"),
        ("d", "due: today, fri, +3d…"),
        ("n", "notes in $EDITOR"),
        ("D", "delete"),
        ("c", "done: all, none, today…"),
        ("s /", "search (esc clears)"),
        ("r", "reload"),
        ("b", "show / hide sidebar"),
        ("q", "quit"),
    ];
    let lines: Vec<Line> = keys
        .iter()
        .map(|(k, what)| {
            Line::from(vec![
                Span::styled(format!(" {k:<10}"), Style::new().fg(ACCENT)),
                Span::raw(*what),
            ])
        })
        .collect();
    let height = (lines.len() as u16 + 2).min(area.height);
    let width = 50.min(area.width);
    let popup = Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    };
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .border_style(Style::new().fg(ACCENT))
                .title(" keys · any key closes "),
        ),
        popup,
    );
}

/// Cuts `text` to `width` columns, with an ellipsis if it does not fit.
/// Splits text into lines of at most `width` columns, breaking between words; a word
/// longer than a line is split where it overflows.
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let sep = usize::from(!line.is_empty());
        if line.width() + sep + word.width() <= width {
            if sep == 1 {
                line.push(' ');
            }
            line.push_str(word);
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        for c in word.chars() {
            let w = unicode_width::UnicodeWidthChar::width(c).unwrap_or(0);
            if line.width() + w > width && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            line.push(c);
        }
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

fn char_width(c: char) -> usize {
    unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)
}

/// First character to show of an input `width` columns wide. Starts from the previous
/// frame's offset and moves only as far as needed to keep the cursor in view, with a
/// column after it and a `…` in front when text is hidden on the left; it moves back
/// when the text ends before the right edge.
fn input_offset(chars: &[char], cursor: usize, previous: usize, width: usize) -> usize {
    let span =
        |from: usize, to: usize| -> usize { chars[from..to].iter().copied().map(char_width).sum() };
    let used = |from: usize, to: usize| usize::from(from > 0) + span(from, to) + 1;
    let mut offset = previous.min(cursor);
    while offset < cursor && used(offset, cursor) + 1 > width {
        offset += 1;
    }
    while offset > 0 && used(offset - 1, chars.len()) <= width {
        offset -= 1;
    }
    offset
}

/// The visible part of an input from `offset`, with `…` marking text hidden on either
/// side, and the cursor's column within it.
fn input_window(chars: &[char], cursor: usize, offset: usize, width: usize) -> (String, usize) {
    let mut out = String::new();
    let mut used = 0;
    if offset > 0 {
        out.push('…');
        used = 1;
    }
    let mut cursor_x = used;
    for (i, &c) in chars.iter().enumerate().skip(offset) {
        if i == cursor {
            cursor_x = used;
        }
        let w = char_width(c);
        let last = i + 1 == chars.len();
        // Room for the character, plus a column for `…` unless it is the last one.
        if used + w + usize::from(!last) > width {
            out.push('…');
            return (out, cursor_x);
        }
        out.push(c);
        used += w;
    }
    if cursor >= chars.len() {
        cursor_x = used;
    }
    (out, cursor_x)
}

fn truncate(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = unicode_width::UnicodeWidthChar::width(c).unwrap_or(0);
        if used + w + 1 > width {
            break;
        }
        out.push(c);
        used += w;
    }
    if width > 0 {
        out.push('…');
    }
    out
}
