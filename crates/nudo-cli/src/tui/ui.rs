//! Drawing. Wide terminals get a sidebar of views; narrow ones (e.g. a side panel in
//! herdr or tmux) only the list.

use chrono::{Days, NaiveDate};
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

const ACCENT: Color = Color::Cyan;
const DIM: Style = Style::new().fg(Color::DarkGray);

pub fn draw(frame: &mut Frame, app: &App) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    draw_header(frame, app, header);

    let main = if body.width >= SIDEBAR_MIN_WIDTH {
        let [side, main] =
            Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Min(1)]).areas(body);
        draw_sidebar(frame, app, side);
        main
    } else {
        body
    };

    if app.detail && app.selected_task().is_some() {
        // Side by side when both fit; otherwise the detail takes the whole width.
        if main.width >= DETAIL_SIDE_MIN_WIDTH {
            let [list, detail] =
                Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)])
                    .areas(main);
            draw_list(frame, app, list);
            draw_detail(frame, app, detail);
        } else {
            draw_detail(frame, app, main);
        }
    } else {
        draw_list(frame, app, main);
    }

    draw_footer(frame, app, footer);
    if app.mode == Mode::Help {
        draw_help(frame, frame.area());
    }
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let mut left = vec![
        Span::styled(" nudo", Style::new().bold().fg(ACCENT)),
        Span::styled(" ▸ ", DIM),
        Span::styled(app.view_title(app.view), Style::new().bold()),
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
    let (dot, label, color) = match app.live {
        Live::Connected => ("●", "live", Color::Green),
        Live::Connecting => ("○", "connecting", Color::Yellow),
        Live::Offline => ("○", "offline", Color::Red),
    };
    let right = Line::from(vec![
        Span::styled(format!("{dot} {label}"), Style::new().fg(color)),
        Span::styled(format!("  {} ", app.server_label), DIM),
    ])
    .right_aligned();
    frame.render_widget(Paragraph::new(Line::from(left)), area);
    frame.render_widget(Paragraph::new(right), area);
}

fn draw_sidebar(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::new().borders(Borders::RIGHT).border_style(DIM);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let width = inner.width as usize;
    let mut lines = Vec::new();
    for (i, view) in app.views().into_iter().enumerate() {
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
        items.push(ListItem::new(row_text(app, row, section, width)));
    }
    // Room below the last task: with the scroll padding, reaching the end shows it.
    items.push(ListItem::new(""));
    // Never scroll past the end, so a taller window (or a shorter list) shows from the top.
    let offset = app.list_offset.get().min(last_offset(&items, area.height));
    let list = List::new(items).scroll_padding(1).highlight_style(
        Style::new()
            .bg(Color::Rgb(40, 44, 60))
            .add_modifier(Modifier::BOLD),
    );
    let mut state = ListState::default()
        .with_offset(offset)
        .with_selected(Some(selected));
    frame.render_stateful_widget(list, area, &mut state);
    app.list_offset.set(state.offset());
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

/// A list row. Long titles wrap within their column; the project and due date stay on
/// the first line. The date is left out when the section header already says it.
fn row_text<'a>(app: &'a App, row: &Row, section: Option<SectionKey>, width: usize) -> Text<'a> {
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
            let (check, title_style) = if task.is_completed() {
                (
                    Span::styled("✓ ", Style::new().fg(Color::Green)),
                    DIM.add_modifier(Modifier::CROSSED_OUT),
                )
            } else {
                (Span::raw("○ "), Style::new())
            };
            let notes = if task.notes_md.trim().is_empty() {
                ""
            } else {
                " ≡"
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
            right.push(Span::raw(" "));
            let right_width: usize = right.iter().map(|s| s.content.width()).sum();

            let left_width = indent.width() + 2;
            let space = width.saturating_sub(left_width + right_width + notes.width());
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
                Span::styled(first_notes, DIM),
                Span::raw(" ".repeat(pad)),
            ];
            spans.extend(right);
            let mut lines = vec![Line::from(spans)];
            let last = rest.len();
            for (i, text) in rest.into_iter().enumerate() {
                let mut spans = vec![
                    Span::raw(" ".repeat(left_width)),
                    Span::styled(text, title_style),
                ];
                if i + 1 == last {
                    spans.push(Span::styled(notes, DIM));
                }
                lines.push(Line::from(spans));
            }
            Text::from(lines)
        }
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

fn draw_detail(frame: &mut Frame, app: &App, area: Rect) {
    let Some(task) = app.selected_task() else {
        return;
    };
    let block = Block::new()
        .borders(Borders::LEFT)
        .border_style(DIM)
        .title(Span::styled(format!(" {} ", short_id(&task.id)), DIM));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines = vec![
        Line::styled(task.title.clone(), Style::new().bold()),
        Line::raw(""),
        Line::from(vec![
            Span::styled("project  ", DIM),
            Span::raw(app.project_name(task.project_id).to_string()),
        ]),
    ];
    if let Some(due) = task.due_date {
        let (text, style) = due_label(due, app.today);
        lines.push(Line::from(vec![
            Span::styled("due      ", DIM),
            Span::styled(format!("{due} ({text})"), style),
        ]));
    }
    if let Some(done) = task.completed_at {
        lines.push(Line::from(vec![
            Span::styled("done     ", DIM),
            Span::raw(done.format("%Y-%m-%d").to_string()),
        ]));
    }
    let subtasks: Vec<_> = app
        .tasks
        .iter()
        .filter(|t| t.parent_id == Some(task.id))
        .collect();
    if !subtasks.is_empty() {
        lines.push(Line::raw(""));
        for sub in subtasks {
            let check = if sub.is_completed() { "✓" } else { "○" };
            lines.push(Line::raw(format!("{check} {}", sub.title)));
        }
    }
    lines.push(Line::raw(""));
    if task.notes_md.trim().is_empty() {
        lines.push(Line::styled("No notes. Press n to write some.", DIM));
    } else {
        lines.extend(task.notes_md.lines().map(|l| Line::raw(l.to_string())));
    }
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        inner.inner(ratatui::layout::Margin::new(1, 0)),
    );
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
            None => hints(area.width),
        },
    };
    frame.render_widget(Paragraph::new(line), area);
}

/// Key hints that fit the footer, with `? help` always on the right: the help lists
/// every key, so it is the one hint that must not be dropped.
fn hints(width: u16) -> Line<'static> {
    let all = [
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
        ("j k ↑ ↓", "move"),
        ("g G", "top / bottom"),
        ("tab ⇧tab", "next / prev view"),
        ("1 2 3 4", "Today Upcoming All Inbox"),
        ("0", "starting project"),
        ("⏎", "open task / fold section"),
        ("x space", "done / not done"),
        ("a  A", "add task / subtask"),
        ("e", "edit title"),
        ("d", "due: today, fri, +3d…"),
        ("n", "notes in $EDITOR"),
        ("D", "delete"),
        ("c", "done: all, none, today…"),
        ("s /", "search (esc clears)"),
        ("r", "reload"),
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
