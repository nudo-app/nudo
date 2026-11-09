//! Drawing. Wide terminals get a sidebar of views; narrow ones (e.g. a side panel in
//! herdr or tmux) one panel at a time: the list, or the sidebar or the open task over the
//! whole width while it has the focus.

use std::time::{Duration, Instant};

use chrono::{Days, Local, NaiveDate};
use nudo_core::model::Task;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::border;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Scrollbar,
    ScrollbarOrientation, ScrollbarState, Wrap,
};
use unicode_width::UnicodeWidthStr;

use super::app::{
    App, CompletedFilter, Focus, FrameMap, HintContext, Input, Live, LoadState, Mode, Nav,
    PanelMap, Picker, Purpose, Row, SectionKey, Status, Target, View,
};
use super::dates;
use super::icons;
use super::keymap::{self, Action};
use super::markdown;
use super::pill;
use super::select::{DetailText, TextRow};
use super::text::{Join, input_rows, truncate, wrap, wrap_spaced, wrap_spans, wrap_spans_spaced};
use super::theme::{self, ACCENT, DIM, Theme};
use crate::width::pad_to_width;

/// Below this width the sidebar is hidden.
pub const SIDEBAR_MIN_WIDTH: u16 = 60;
pub const SIDEBAR_WIDTH: u16 = 28;
const DETAIL_SIDE_MIN_WIDTH: u16 = 80;
/// Columns left for typing below which an input prompt is shortened.
pub(super) const INPUT_MIN_WIDTH: usize = 20;
/// Tallest the footer gets, however long its text; it also stays within a third of
/// the screen, so that the list keeps most of it.
const FOOTER_MAX_ROWS: usize = 5;
pub(super) const POPUP_WIDTH: u16 = 50;

/// Sidebar logo, drawn only when the sidebar is tall enough to keep every view.
#[rustfmt::skip]
const LOGO: [&str; 2] = [
    "╭╮ ╷╷ ┌╮ ╭╮",
    "╵╵ ╰╯ └╯ ╰╯",
];

/// Pen path through each letter of the logo, as (row, column) in drawing order.
#[rustfmt::skip]
const LOGO_STROKES: [&[(usize, usize)]; 4] = [
    &[(1, 0), (0, 0), (0, 1), (1, 1)],
    &[(0, 3), (1, 3), (1, 4), (0, 4)],
    &[(0, 6), (1, 6), (1, 7), (0, 7)],
    &[(0, 10), (0, 9), (1, 9), (1, 10)],
];
/// Time the pen takes per cell; it waits a few steps before the first one and lifts for
/// a few between letters.
pub const LOGO_STEP: Duration = Duration::from_millis(30);
const LOGO_DELAY: u32 = 8;
const LOGO_PAUSE: u32 = 3;

pub fn draw(frame: &mut Frame, app: &App) {
    // Only what this frame draws can be clicked.
    *app.frame_map.borrow_mut() = FrameMap::default();
    let header_lines = header_lines(app, frame.area().width);
    let footer = footer(
        app,
        frame.area().width,
        footer_max_rows(frame.area().height),
    );
    let [header, body, footer_area] = Layout::vertical([
        Constraint::Length(header_lines.len() as u16),
        Constraint::Min(1),
        Constraint::Length(footer.lines.len() as u16),
    ])
    .areas(frame.area());
    frame.render_widget(Paragraph::new(header_lines), header);

    if body.width < SIDEBAR_MIN_WIDTH && app.focus == Focus::Sidebar {
        // Without room for a column, the sidebar takes the whole width while it has the
        // focus, as the detail does.
        draw_sidebar(frame, app, body, false);
    } else {
        draw_main(frame, app, body);
    }

    if let Some((column, row)) = footer.cursor {
        let x = (footer_area.x + column).min(footer_area.right().saturating_sub(1));
        frame.set_cursor_position((x, footer_area.y + row));
    }
    frame.render_widget(Paragraph::new(footer.lines), footer_area);
    match &app.mode {
        Mode::Help => draw_help(frame, app, frame.area()),
        Mode::Pick(picker) => draw_picker(frame, app, picker, frame.area()),
        _ => {}
    }
}

/// The sidebar's column when it shows, and the list and the detail.
fn draw_main(frame: &mut Frame, app: &App, body: Rect) {
    let sidebar = app.sidebar && body.width >= SIDEBAR_MIN_WIDTH;
    let main = if sidebar {
        let [side, main] =
            Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Min(1)]).areas(body);
        draw_sidebar(frame, app, side, true);
        main
    } else {
        body
    };
    let room_beside = main.width >= DETAIL_SIDE_MIN_WIDTH;
    app.frame_map.borrow_mut().beside = room_beside;
    let beside = app.detail_open() && room_beside;
    // Without room for both, the detail takes the whole width while it has the focus.
    let detail_alone = !beside && app.detail_open() && app.focus == Focus::Detail;
    // Frames tell panels apart, and a lone panel keeps their two columns.
    let framed = sidebar || beside;
    // The top row has a button back to the list over a lone detail, or one that shows the
    // sidebar when it is hidden.
    let nav = if detail_alone {
        Some(Nav::List)
    } else if !sidebar {
        Some(Nav::Sidebar)
    } else {
        None
    };
    let main = if framed {
        main
    } else {
        // A row between the header and the list, like the one above the views, which
        // holds the button.
        let [top, main] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(main);
        if let Some(nav) = nav {
            draw_nav(frame, app, top, nav);
        }
        main
    };

    if beside {
        let [list, detail] =
            Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)])
                .areas(main);
        // Framed, the list gives its first row to the button.
        draw_list(frame, app, list, framed, nav.filter(|_| framed));
        draw_detail(frame, app, detail, framed, None);
    } else if detail_alone {
        // Framed, the detail gives its first row to the button.
        draw_detail(frame, app, main, framed, nav.filter(|_| framed));
    } else {
        draw_list(frame, app, main, framed, None);
    }
}

/// The button for `nav` at the start of `row`, after the margin, and where to click it.
fn draw_nav(frame: &mut Frame, app: &App, row: Rect, nav: Nav) {
    let icon = match (nav, app.icons) {
        (Nav::Sidebar, true) => icons::MENU,
        (Nav::Sidebar, false) => "☰",
        (Nav::List, true) => icons::ALL,
        (Nav::List, false) => "←",
    };
    let area = Rect {
        x: row.x + 1,
        width: 2.min(row.width.saturating_sub(1)),
        height: row.height.min(1),
        ..row
    };
    frame.render_widget(
        Paragraph::new(Line::styled(format!("{icon} "), Style::new().fg(ACCENT))),
        area,
    );
    app.frame_map.borrow_mut().nav = Some((area, nav));
}

const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
/// Waits shorter than this show nothing, so that a fast server does not flicker.
const SPINNER_AFTER: Duration = Duration::from_millis(150);
const SPINNER_STEP: Duration = Duration::from_millis(100);

/// The frame to draw after waiting this long, if any.
pub fn spinner_frame(waited: Duration) -> Option<usize> {
    let steps = waited.checked_sub(SPINNER_AFTER)?.as_millis() / SPINNER_STEP.as_millis();
    Some(steps as usize % SPINNER.len())
}

/// A version without its commit. Releases are compared by this: a different commit
/// alone is normal after a change that only touches the client.
fn semver(version: &str) -> &str {
    version.split('+').next().unwrap_or(version)
}

/// What goes left of the connection: when the server's version differs, a warning that
/// says so. Our own version is under the logo in the sidebar.
fn version_spans(app: &App) -> Option<Span<'static>> {
    match &app.server_version {
        Some(server) if semver(server) != semver(nudo_core::VERSION) => Some(Span::styled(
            format!("{} ", fl!("tui-server-version", version = server.as_str())),
            Style::new().fg(Color::Yellow),
        )),
        _ => None,
    }
}

/// Rows the sidebar needs for `views` views: a separator after the smart views, and
/// another after the inbox, which comes first among the projects.
fn view_rows(views: usize) -> usize {
    views + usize::from(views > 3) + usize::from(views > 4)
}

/// Whether a sidebar with `height` rows inside its frame has room for the logo and the
/// row below it, on top of the views. The version goes below the logo with a separator,
/// one row more than that, so the last view may need scrolling, and the scrollbar says so.
fn logo_fits(height: usize, views: usize) -> bool {
    height >= LOGO.len() + 1 + view_rows(views)
}

/// Columns below which a project's path says too little to be worth showing.
const MIN_PATH_WIDTH: usize = 8;

/// The view on the left, and the connection on the right, after a warning when the
/// server's version differs. The warning takes whatever room is left, so it never decides
/// the layout; when the view, with its project's whole path, and the connection do not
/// fit on one line, the connection goes above the view. The path follows the name, cut to
/// what the rest of its line leaves, always with a gap.
fn header_lines(app: &App, width: u16) -> Vec<Line<'static>> {
    let mut left = vec![Span::styled(
        format!(" {}", app.view_title(app.view)),
        Style::new().bold(),
    )];
    if app.view_is_git(app.view) {
        let tag = match app.icons {
            true => icons::GIT.to_string(),
            false => format!("[{}]", fl!("tui-project-git")),
        };
        left.push(Span::styled(format!(" {tag}"), DIM));
    }
    // The path goes here when it fits, so the tag above stays when it does not.
    let path_at = left.len();
    if app.search_active() {
        left.push(Span::styled(
            format!("  /{}", app.filter),
            Style::new().fg(Color::Yellow),
        ));
    }
    if app.done != CompletedFilter::Recent {
        left.push(Span::styled(
            format!("  {}", fl!("tui-header-done", what = app.done.label())),
            DIM,
        ));
    }
    // Connected is the usual state, so the dot alone says it; the others are spelled out,
    // offline with its reason.
    let (on, connecting, offline) = match (app.icons, app.server_is_local) {
        (true, true) => (icons::LOCAL, icons::CONNECTING, icons::OFFLINE),
        (true, false) => (icons::REMOTE, icons::CONNECTING, icons::OFFLINE),
        (false, _) => ("●", "○", "○"),
    };
    let (status, color) = match app.live {
        Live::Connected => (format!("{on} "), Color::Green),
        Live::Connecting => (
            format!("{connecting} {}  ", fl!("tui-live-connecting")),
            Color::Yellow,
        ),
        Live::Offline(why) => (format!("{offline} {}  ", why.label()), Color::Red),
    };
    let mut left = Line::from(left);
    let mut right = Line::from(vec![
        Span::styled(status, Style::new().fg(color)),
        Span::styled(format!("{} ", app.server_label), DIM),
    ]);
    if let Some(frame) = app.spinner {
        right
            .spans
            .insert(0, Span::styled(format!("{} ", SPINNER[frame]), DIM));
    }
    let path = app.view_path(app.view);
    // A path takes its own " ()", then a gap before the right side and the last column.
    let path_cells = |path: &str| path.width() + " ()".len() + 2;
    let width = width as usize;
    let one_line = left.width() + 1 + right.width() <= width
        && path.is_none_or(|path| left.width() + path_cells(path) + right.width() <= width);
    // The warning leaves the whole path on the line it shares with it.
    let taken = right.width()
        + match (one_line, path) {
            (true, Some(path)) => left.width() + path_cells(path),
            (true, None) => left.width() + 1,
            (false, _) => 1,
        };
    if let Some(warning) = version_spans(app).filter(|w| taken + w.width() <= width) {
        right.spans.insert(0, warning);
    }
    if let Some(path) = path {
        let used = left.width() + if one_line { right.width() } else { 0 };
        let room = width.saturating_sub(used + path_cells(""));
        if room >= MIN_PATH_WIDTH {
            let path = truncate(path, room);
            left.spans
                .insert(path_at, Span::styled(format!(" ({path})"), DIM));
        }
    }
    if one_line {
        let pad = width - left.width() - right.width();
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

/// Draws a panel's frame and returns the area inside it. Only the focused panel shows it,
/// in thin rounded lines of the accent color; the others keep its cells but leave them
/// blank, so that moving the focus does not rewrap the text.
fn panel(frame: &mut Frame, area: Rect, focused: bool) -> Rect {
    let block = Block::new().borders(Borders::ALL);
    let block = if focused {
        block
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(ACCENT))
    } else {
        block.border_set(border::EMPTY)
    };
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

/// In a focused panel, puts the selection bar against the frame: it moves from the first
/// column onto the cell of the frame's left line, from that line on. The right line is left
/// alone; the background stops half a cell short of it.
fn bar_against_frame(frame: &mut Frame, inner: Rect) {
    let Some(left) = inner.x.checked_sub(1) else {
        return;
    };
    let buffer = frame.buffer_mut();
    for y in inner.top()..inner.bottom() {
        if buffer[(inner.x, y)].symbol() != "▌" {
            continue;
        }
        buffer[(inner.x, y)].set_symbol(" ");
        buffer[(left, y)].set_symbol("▐").set_fg(ACCENT);
    }
}

/// The part of a scrollbar that shows where the view is; it has no track, so it only adds
/// a mark to the frame. It sits to the right of the frame's line, in the terminal's own
/// text color, to stand out from the accent color of the focused panel on any background.
pub(super) const SCROLL_THUMB: &str = "▐";

/// The thumb of a panel without the focus: a thin line alone in the blank column its hidden
/// frame leaves. Only the focused panel gets the thick one, a second cue for the focus.
pub(super) const SCROLL_THUMB_THIN: &str = "│";

/// Draws a scrollbar along `content`'s rows in the last column of `panel`: the focused
/// panel's frame, or the column every other panel leaves blank, so nothing moves when it shows. It
/// shows only if some of the `total` lines don't fit; `top` is the first one in view.
/// Only the `focused` panel gets the thick thumb.
fn draw_scrollbar(
    frame: &mut Frame,
    panel: Rect,
    content: Rect,
    total: usize,
    top: usize,
    focused: bool,
) {
    let rows = content.height as usize;
    if total <= rows || panel.width == 0 {
        return;
    }
    let track = Rect {
        x: panel.right() - 1,
        width: 1,
        ..content
    };
    let last = total - rows;
    // Positions go from 0 to `content_length - 1`, so the thumb reaches the end at `last`.
    let mut state = ScrollbarState::new(last + 1)
        .viewport_content_length(rows)
        .position(top.min(last));
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(None)
        .end_symbol(None)
        .track_symbol(None)
        .thumb_symbol(if focused {
            SCROLL_THUMB
        } else {
            SCROLL_THUMB_THIN
        })
        .thumb_style(Style::new().fg(Color::Reset));
    frame.render_stateful_widget(scrollbar, track, &mut state);
}

/// Columns a project name keeps in the sidebar before the open count gives way.
const MIN_NAME: usize = 3;

/// The views, in `area`. Over the whole width it has no frame, as a lone list or detail:
/// a blank row on top, so the views start where the list rows do, and the last column
/// left for the scrollbar.
#[expect(
    clippy::too_many_lines,
    reason = "frame, rows, counts and scrollbar drawn in one function; one widget per panel in #413"
)]
fn draw_sidebar(frame: &mut Frame, app: &App, area: Rect, framed: bool) {
    let focused = app.focus == Focus::Sidebar;
    let inner = if framed {
        panel(frame, area, focused)
    } else {
        Rect {
            y: area.y.saturating_add(1).min(area.bottom()),
            height: area.height.saturating_sub(1),
            width: area.width.saturating_sub(1),
            ..area
        }
    };
    let width = inner.width as usize;
    let views = app.views();
    // The logo when the views still fit, followed by the version and a separator.
    let mut lines = Vec::new();
    // The view of each line, for the mouse.
    let mut line_views = Vec::new();
    if logo_fits(inner.height as usize, views.len()) {
        lines.extend(logo_lines(app));
        lines.push(Line::styled(format!("  v{}", nudo_core::VERSION), DIM));
        lines.push(Line::styled("─".repeat(width.saturating_sub(1)), DIM));
    }
    let mut current_line = None;
    let view_count = views.len();
    for (i, view) in views.into_iter().enumerate() {
        if i == 3 {
            lines.push(Line::styled("─".repeat(width.saturating_sub(1)), DIM));
        }
        line_views.resize(lines.len(), None);
        line_views.push(Some(view));
        let current = view == app.view;
        if current {
            // Nothing above the first view can be selected, so it brings the logo with it.
            current_line = Some(if i == 0 { 0 } else { lines.len() });
        }
        // The current view is marked like a selected task: the accent bar, which wins
        // over the home project's marker, and the selection background.
        let (marker, marker_style) = match view {
            _ if current => ("▌ ", Style::new().fg(ACCENT)),
            View::Project(id) if Some(id) == app.home_project => ("▸ ", Style::new()),
            _ => ("  ", Style::new()),
        };
        let icon = view_icon(app, view);
        let name = app.view_title(view);
        let count = app.view_count(view);
        let mut count = if count > 0 {
            count.to_string()
        } else {
            String::new()
        };
        let overdue = app.overdue_count(view);
        let mut overdue = if overdue > 0 {
            overdue.to_string()
        } else {
            String::new()
        };
        // Both counts need a slash between them. When the name would be squeezed too much,
        // the open count goes first: the overdue one is the actionable one.
        let cells = |overdue: &str, count: &str| {
            overdue.width() + count.width() + usize::from(!overdue.is_empty() && !count.is_empty())
        };
        let room = width.saturating_sub(marker.width() + icon.width() + 1);
        if cells(&overdue, &count) + MIN_NAME > room {
            count.clear();
        }
        if cells(&overdue, &count) + MIN_NAME > room && overdue.width() > room {
            overdue.clear();
        }
        let slash = if !overdue.is_empty() && !count.is_empty() {
            "/"
        } else {
            ""
        };
        let space = room.saturating_sub(cells(&overdue, &count));
        let name = truncate(&name, space);
        let pad = space.saturating_sub(name.width());
        let mut spans = vec![
            Span::styled(marker, marker_style),
            Span::raw(icon),
            Span::raw(name),
            Span::raw(" ".repeat(pad)),
            Span::styled(overdue, Style::new().fg(Color::Red)),
            Span::styled(slash, DIM),
            Span::styled(count, DIM),
        ];
        let line = if current {
            // The spans leave the last column empty: pad it so the background reaches it.
            let filled: usize = spans.iter().map(Span::width).sum();
            spans.push(Span::raw(" ".repeat(width.saturating_sub(filled))));
            Line::from(spans).style(app.theme.selection())
        } else {
            Line::from(spans)
        };
        lines.push(line);
        if i == 3 && view_count > 4 {
            lines.push(Line::styled("─".repeat(width.saturating_sub(1)), DIM));
        }
    }
    let total = lines.len();
    let offset = sidebar_scroll(app, current_line, total, inner.height);
    line_views.resize(total, None);
    app.frame_map.borrow_mut().sidebar = Some(PanelMap {
        area,
        inner,
        lines: line_views
            .into_iter()
            .skip(offset)
            .take(inner.height as usize)
            .collect(),
    });
    frame.render_widget(Paragraph::new(lines).scroll((offset as u16, 0)), inner);
    if framed && focused {
        bar_against_frame(frame, inner);
    }
    draw_scrollbar(frame, area, inner, total, offset, focused || !framed);
}

/// What goes before a view's name with `tui.icons` on: its icon, and nothing for a
/// project, which has none.
fn view_icon(app: &App, view: View) -> String {
    let icon = match view {
        _ if !app.icons => return String::new(),
        View::Today => icons::TODAY,
        View::Upcoming => icons::UPCOMING,
        View::All => icons::ALL,
        View::Project(_) if app.view_is_inbox(view) => icons::INBOX,
        View::Project(_) => return String::new(),
    };
    format!("{icon} ")
}

/// First visible line of the sidebar. The current view comes into sight when it changes
/// or the height does, and only then: in between, the wheel can leave it out of sight.
fn sidebar_scroll(app: &App, current_line: Option<usize>, total: usize, height: u16) -> usize {
    let mut offset = app.sidebar_offset.get();
    let shown = Some((app.view, height));
    // Before the projects load, a project view has no line yet: it waits for them.
    if let Some(line) = current_line
        && app.sidebar_shown_view.get() != shown
    {
        app.sidebar_shown_view.set(shown);
        let rows = height as usize;
        if line < offset {
            offset = line;
        } else if line >= offset + rows {
            offset = line + 1 - rows;
        }
    }
    let offset = offset.min(total.saturating_sub(height as usize));
    app.sidebar_offset.set(offset);
    offset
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
    logo_schedule().last().map_or(0, |(at, _)| at) + theme::GLOW_LEN as u32 + 1
}

/// Step of the pen at `now` while the logo is being drawn.
fn logo_step_at(app: &App, now: Instant) -> Option<u32> {
    let elapsed = now.saturating_duration_since(app.logo_since?);
    let step = elapsed.as_millis() / LOGO_STEP.as_millis();
    u32::try_from(step).ok().filter(|&s| s < logo_steps())
}

fn logo_step(app: &App) -> Option<u32> {
    logo_step_at(app, Instant::now())
}

/// Whether the logo still needs frames at `now` to finish drawing itself.
pub fn logo_animating_at(app: &App, now: Instant) -> bool {
    logo_step_at(app, now).is_some()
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
    let glow = app.theme.glow();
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

/// The list, in `outer`. With `nav`, its first row inside the frame is for that button.
#[expect(
    clippy::too_many_lines,
    reason = "frame, rows, scrolling and hit areas drawn in one function; one widget per panel in #413"
)]
fn draw_list(frame: &mut Frame, app: &App, outer: Rect, framed: bool, nav: Option<Nav>) {
    let focused = app.focus == Focus::List;
    let mut area = if framed {
        panel(frame, outer, focused)
    } else {
        outer
    };
    if let Some(nav) = nav {
        let [top, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
        draw_nav(frame, app, top, nav);
        area = rest;
    }
    let rows = app.rows();
    app.frame_map.borrow_mut().list = Some(PanelMap {
        area: outer,
        inner: area,
        lines: Vec::new(),
    });
    if let LoadState::Failed(why) | LoadState::Stopped(why) = &app.load_state {
        let mut lines: Vec<Line> = why
            .lines()
            .map(|line| Line::styled(line, Style::new().fg(Color::Red)))
            .collect();
        let hint = if matches!(app.load_state, LoadState::Stopped(_)) {
            fl!("tui-start-quit")
        } else {
            fl!("tui-start-retry")
        };
        lines.push(Line::styled(hint, DIM));
        // The margin of the empty list, on every wrapped line too.
        let inner = area.inner(Margin::new(1, 0));
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
        return;
    }
    if rows.is_empty() {
        let message = if app.load_state == LoadState::Loading {
            fl!("tui-loading")
        } else if !app.search_active() {
            fl!("tui-empty-list")
        } else {
            fl!("tui-empty-search")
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
    let mut items: Vec<(Text, Style)> = Vec::new();
    // The row of each item, for the mouse; the gaps stand for none.
    let mut item_rows = Vec::new();
    let mut selected = app.selected;
    // With no selection shown, the list still scrolls as if it were there.
    let shown = app.has_selection().then_some(app.selected);
    let mut section = None;
    for (i, row) in rows.iter().enumerate() {
        if let Row::Section { key, .. } = row {
            section = Some(*key);
            if i > 0 {
                items.push((Text::raw(""), Style::new()));
                item_rows.push(None);
                if i <= app.selected {
                    selected += 1;
                }
            }
        }
        let text = row_text(app, row, section, width, shown == Some(i));
        item_rows.push(Some(i));
        // The selection has its own background, which wins. Both are the item's style,
        // under the spans, so a pill keeps its own.
        let style = match row {
            _ if shown == Some(i) => app.theme.selection(),
            Row::Task { id, .. } if app.is_highlighted(*id) => app.theme.highlight(),
            _ => Style::new(),
        };
        items.push((text, style));
    }
    let heights: Vec<usize> = items.iter().map(|(text, _)| text.height()).collect();
    let content_rows: usize = heights.iter().sum();
    // Scrolled by lines, not by items, so a task that doesn't fit is cut at the bottom
    // instead of leaving the rows below the last whole one blank.
    let height = area.height as usize;
    let top = list_scroll(app.list_offset.get(), &heights, selected, height);
    app.list_offset.set(top);
    let mut lines = Vec::with_capacity(height);
    let mut y = 0;
    for ((text, style), (row, rows_high)) in items.iter().zip(item_rows.iter().zip(&heights)) {
        let (start, end) = (y, y + rows_high);
        y = end;
        if end <= top {
            continue;
        }
        if start >= top + height {
            break;
        }
        let skip = top.saturating_sub(start);
        let shown_rows = (end.min(top + height) - start - skip) as u16;
        let rect = Rect {
            y: area.y + (start + skip - top) as u16,
            height: shown_rows,
            ..area
        };
        frame.render_widget(
            Paragraph::new(text.clone())
                .style(*style)
                .scroll((skip as u16, 0)),
            rect,
        );
        lines.extend(std::iter::repeat_n(*row, shown_rows as usize));
    }
    if framed && focused {
        bar_against_frame(frame, area);
    }
    if let Some(list) = app.frame_map.borrow_mut().list.as_mut() {
        list.lines = lines;
    }
    if content_rows > height {
        // One more row: the room below the last task.
        draw_scrollbar(
            frame,
            outer,
            area,
            content_rows + 1,
            top,
            focused || !framed,
        );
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
            _ if end - start + 2 > height => vec![],
            _ if start < previous => vec![after, before],
            _ => vec![before, after],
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

/// A list row, with the selection bar when it is the selected one.
fn row_text<'a>(
    app: &'a App,
    row: &Row,
    section: Option<SectionKey>,
    width: usize,
    selected: bool,
) -> Text<'a> {
    let text = unmarked_row_text(app, row, section, width, selected);
    if selected {
        with_selection_bar(text)
    } else {
        text
    }
}

/// Puts the selection bar in the first column of a row, which every row keeps blank.
fn with_selection_bar<'a>(mut text: Text<'a>) -> Text<'a> {
    let bar = Style::new().fg(ACCENT);
    for line in &mut text.lines {
        if let Some(first) = line.spans.first_mut()
            && let Some(rest) = first.content.strip_prefix(' ')
        {
            first.content = rest.to_string().into();
            line.spans.insert(0, Span::styled("▌", bar));
        }
    }
    text
}

/// A list row without the selection bar. A task's due date is left out when the section
/// header already says it; see [`task_row_layout`] for where the rest goes.
#[expect(
    clippy::too_many_lines,
    reason = "section headers and task rows laid out in one function; one widget per panel in #413"
)]
fn unmarked_row_text<'a>(
    app: &'a App,
    row: &Row,
    section: Option<SectionKey>,
    width: usize,
    selected: bool,
) -> Text<'a> {
    let faded = Color::DarkGray;
    let dim = Style::new().fg(faded);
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
                SectionKey::Completed | SectionKey::CompletedResults | SectionKey::Yesterday => {
                    faded
                }
                _ => ACCENT,
            };
            let icon = match key {
                SectionKey::Overdue if app.icons => format!("{} ", icons::OVERDUE),
                SectionKey::Today if app.icons => format!("{} ", icons::TODAY),
                SectionKey::Upcoming if app.icons => format!("{} ", icons::UPCOMING),
                _ => String::new(),
            };
            let mut spans = vec![
                Span::styled(
                    format!(" {arrow} {icon}{title}"),
                    Style::new().bold().fg(color),
                ),
                Span::styled(format!("  {count}"), dim),
            ];
            if *more > 0 {
                let more = *more;
                spans.push(Span::styled(
                    format!(" · {}", fl!("tui-section-more", count = more)),
                    dim,
                ));
            }
            Line::from(spans).into()
        }
        Row::Task { id, depth } => {
            let Some(task) = app.task(*id) else {
                return Text::raw("");
            };
            let indent = "   ".repeat(1 + *depth as usize);
            let (check, title_style) = check_and_title(task);
            let notes = match (task.notes_md.trim().is_empty(), app.icons) {
                (true, _) => "",
                (false, true) => icons::NOTES,
                (false, false) => " ≡",
            };
            // Easy to spot on open tasks; faded with the rest of a completed one.
            let notes_style = if task.is_completed() {
                dim
            } else {
                Style::new().fg(ACCENT)
            };

            let left_width = indent.width() + 2;

            // Below the title: the pills, in this order. The due date, unless the
            // section header already says it; then the project, in mixed views, unless
            // the parent just above shows it, faded on a completed task.
            let section_date = match section {
                Some(SectionKey::Today) => Some(app.today),
                Some(SectionKey::Date(d)) => Some(d),
                _ => None,
            };
            let mut pills: Vec<(String, Color, Color)> = Vec::new();
            if let (Some(due), false) = (task.due_date, task.is_completed())
                && Some(due) != section_date
            {
                pills.push(due_label(due, app.today, &app.theme));
            }
            if app.is_global() && *depth == 0 {
                let (bg, fg) = if task.is_completed() {
                    app.theme.done_pill()
                } else {
                    app.theme.quiet_pill(true)
                };
                pills.push((app.project_name(task.project_id).into_owned(), bg, fg));
            }
            // A pill always shows whole, except one wider than the whole row, which is
            // cut to fit it; a row without room for even an empty pill shows none.
            let room = width.saturating_sub(left_width + 1);
            if room > pill::width("…") {
                for (label, _, _) in &mut pills {
                    *label = truncate(label, room - 2);
                }
            } else {
                pills.clear();
            }
            let pill_widths: Vec<usize> = pills.iter().map(|(l, _, _)| pill::width(l)).collect();

            let title = markdown::inline(&task.title, &app.theme);
            let mut layout = task_row_layout(title, left_width, &pill_widths, notes.width(), width);
            let plain = selected || task.is_completed();
            layout.title = layout
                .title
                .into_iter()
                .map(|row| title_spans(row, title_style, plain))
                .collect();
            let pills = pills
                .iter()
                .map(|(label, bg, fg)| pill::pill(label, *bg, *fg, app.icons))
                .collect();
            task_row_text(layout, indent, check, notes, notes_style, pills)
        }
    }
}

/// Where the parts of a task row go, in columns.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct TaskRowLayout {
    /// Title lines; the first sits after the check, the rest under the first.
    pub title: Vec<Vec<Span<'static>>>,
    /// Whether the notes marker follows the first title line (else the last).
    pub notes_on_first: bool,
    /// The pill lines below the title: the indices of the pills on each, in order.
    /// Empty when the task has no pills.
    pub pills: Vec<Vec<usize>>,
}

/// Lays out a task row `width` columns wide: `left_width` for the indent and check and
/// `notes_width` for the notes marker, with one free column at the end. The title starts
/// right after the check on every line. Below it go the pills, `pill_widths` columns
/// each, left to right and a space apart; a pill that does not fit in the rest of a line
/// starts the next one, so none is cut here.
pub(super) fn task_row_layout(
    title: Vec<Span<'static>>,
    left_width: usize,
    pill_widths: &[usize],
    notes_width: usize,
    width: usize,
) -> TaskRowLayout {
    let space = width.saturating_sub(left_width + 1 + notes_width).max(1);
    let title = wrap_spans(title, space);
    let notes_on_first = title.len() <= 1;

    let room = width.saturating_sub(left_width + 1);
    let mut pills: Vec<Vec<usize>> = Vec::new();
    let mut used = 0;
    for (i, &w) in pill_widths.iter().enumerate() {
        match pills.last_mut() {
            Some(line) if used + 1 + w <= room => {
                line.push(i);
                used += 1 + w;
            }
            _ => {
                pills.push(vec![i]);
                used = w;
            }
        }
    }
    TaskRowLayout {
        title,
        notes_on_first,
        pills,
    }
}

/// Builds a task row from its layout: the first title line after the indent and check,
/// continuation lines under it, and the pill lines below them, a space between pills.
fn task_row_text(
    layout: TaskRowLayout,
    indent: String,
    check: Span<'static>,
    notes: &'static str,
    notes_style: Style,
    pills: Vec<Vec<Span<'static>>>,
) -> Text<'static> {
    let left_width = indent.width() + 2;
    let mut title = layout.title.into_iter();
    let first = title.next().unwrap_or_default();
    let rest: Vec<Vec<Span<'static>>> = title.collect();
    let first_notes = if layout.notes_on_first { notes } else { "" };

    let mut spans = vec![Span::raw(indent), check];
    spans.extend(first);
    spans.push(Span::styled(first_notes, notes_style));
    let mut lines = vec![Line::from(spans)];
    let last = rest.len();
    for (i, text) in rest.into_iter().enumerate() {
        let mut spans = vec![Span::raw(" ".repeat(left_width))];
        spans.extend(text);
        if i + 1 == last {
            spans.push(Span::styled(notes, notes_style));
        }
        lines.push(Line::from(spans));
    }
    for line in layout.pills {
        let mut spans = vec![Span::raw(" ".repeat(left_width))];
        for (n, i) in line.into_iter().enumerate() {
            if n > 0 {
                spans.push(Span::raw(" "));
            }
            spans.extend(pills.get(i).cloned().unwrap_or_default());
        }
        lines.push(Line::from(spans));
    }
    Text::from(lines)
}

/// Puts the row's style under the Markdown styles of a title. With `plain`, the title
/// keeps its own colors (a selected or completed row) and only bold, italic and the like
/// show.
fn title_spans(row: Vec<Span<'static>>, base: Style, plain: bool) -> Vec<Span<'static>> {
    row.into_iter()
        .map(|span| {
            let style = if plain {
                Style {
                    fg: None,
                    bg: None,
                    ..span.style
                }
            } else {
                span.style
            };
            Span::styled(span.content, base.patch(style))
        })
        .collect()
}

/// The check of a task and the style of its title, in the list or among the subtasks
/// of the open task. A selected row only adds the selection's background and weight.
fn check_and_title(task: &Task) -> (Span<'static>, Style) {
    if task.is_completed() {
        (Span::styled("✓ ", Style::new().fg(Color::Green)), DIM)
    } else {
        (Span::styled("○ ", Style::new()), Style::new())
    }
}

/// The label of a due date and its pill's background and text colors: red when overdue,
/// yellow today, a quiet one this week and a fainter one later on.
fn due_label(due: NaiveDate, today: NaiveDate, theme: &Theme) -> (String, Color, Color) {
    let (label, (bg, fg)) = if due < today {
        (dates::short(due), (Color::Red, Color::Black))
    } else if due == today {
        (fl!("tui-today"), (Color::Yellow, Color::Black))
    } else if Some(due) == today.checked_add_days(Days::new(1)) {
        (fl!("tui-tomorrow"), theme.quiet_pill(false))
    } else if due < today.checked_add_days(Days::new(7)).unwrap_or(due) {
        (dates::weekday(due), theme.quiet_pill(false))
    } else {
        (dates::short(due), theme.quiet_pill(true))
    };
    (label, bg, fg)
}

/// The open task. Beside another panel it has a frame; alone, it needs none. With `nav`, its
/// first row inside the frame is for that button.
#[expect(
    clippy::too_many_lines,
    reason = "title, metadata, notes, subtasks and scrolling drawn in one function; one widget per panel in #413"
)]
fn draw_detail(frame: &mut Frame, app: &App, area: Rect, framed: bool, nav: Option<Nav>) {
    let Some(task) = app.open_task() else {
        return;
    };
    app.frame_map.borrow_mut().detail = Some(area);
    let focused = app.focus == Focus::Detail;
    let inner = if framed {
        let mut content = panel(frame, area, focused);
        if let Some(nav) = nav {
            let [top, rest] =
                Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(content);
            draw_nav(frame, app, top, nav);
            content = rest;
        }
        content.inner(Margin::new(1, 0))
    } else {
        area.inner(Margin::new(1, 1))
    };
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
    // Each line with how it follows the one above, for copying a selection.
    let mut lines: Vec<(Line<'static>, Join)> = Vec::new();
    let title = markdown::inline(&task.title, &app.theme);
    for (i, (row, space)) in wrap_spans_spaced(title, width.saturating_sub(2).max(1))
        .into_iter()
        .enumerate()
    {
        let (lead, join) = if i == 0 {
            (check.clone(), Join::Break)
        } else {
            (Span::raw("  "), Join::Wrap { space, indent: 2 })
        };
        let mut spans = vec![lead];
        spans.extend(title_spans(row, title_style, task.is_completed()));
        lines.push((Line::from(spans), join));
    }
    lines.push((rule(), Join::Break));

    // Fields.
    let field = |label: String, value: Vec<Span<'static>>| field_lines(label, value, width);
    lines.extend(field(
        fl!("tui-field-id"),
        vec![Span::styled(task.short_id(), DIM)],
    ));
    lines.extend(field(
        fl!("tui-field-project"),
        vec![Span::styled(
            app.project_name(task.project_id).to_string(),
            Style::new().fg(ACCENT),
        )],
    ));
    if let Some(parent) = task.parent_id.and_then(|id| app.task(id)) {
        lines.extend(field(
            fl!("tui-field-parent"),
            markdown::inline(&parent.title, &app.theme),
        ));
    }
    if let Some(due) = task.due_date {
        let style = match (task.is_completed(), due.cmp(&app.today)) {
            (true, _) => Style::new(),
            (false, std::cmp::Ordering::Less) => Style::new().fg(Color::Red),
            (false, std::cmp::Ordering::Equal) => Style::new().fg(Color::Yellow),
            (false, std::cmp::Ordering::Greater) => Style::new(),
        };
        lines.extend(field(
            fl!("tui-field-due"),
            date_value(due, app.today, style),
        ));
    }
    let created = task.created_at.with_timezone(&Local).date_naive();
    lines.extend(field(
        fl!("tui-field-created"),
        date_value(created, app.today, Style::new()),
    ));
    if let Some(done) = task.completed_at {
        let done = done.with_timezone(&Local).date_naive();
        lines.extend(field(
            fl!("tui-field-done"),
            date_value(done, app.today, Style::new().fg(Color::Green)),
        ));
    }

    let subtasks = app.subtasks(task.id);
    if !subtasks.is_empty() {
        let done = subtasks.iter().filter(|t| t.is_completed()).count();
        let highlighted = app.detail_subtask().map(|t| t.id);
        lines.push((Line::raw(""), Join::Break));
        lines.push((
            Line::from(vec![
                Span::styled(fl!("tui-subtasks"), Style::new().bold()),
                Span::styled(format!("  {done}/{}", subtasks.len()), DIM),
            ]),
            Join::Break,
        ));
        lines.push((rule(), Join::Break));
        for sub in subtasks {
            let selected = highlighted == Some(sub.id);
            let (check, title_style) = check_and_title(sub);
            let title = markdown::inline(&sub.title, &app.theme);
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
                // Padded to the full width, so the highlight reads as a row like the list's.
                let line = if selected {
                    let pad = width.saturating_sub(line.width());
                    let mut text = with_selection_bar(line.into());
                    let mut line = text.lines.remove(0).style(app.theme.selection());
                    line.push_span(Span::raw(" ".repeat(pad)));
                    line
                } else {
                    line
                };
                lines.push((line, join));
            }
        }
    }

    lines.push((Line::raw(""), Join::Break));
    lines.push((
        Line::styled(fl!("tui-notes"), Style::new().bold()),
        Join::Break,
    ));
    lines.push((rule(), Join::Break));
    if task.notes_md.trim().is_empty() {
        lines.push((Line::styled(fl!("tui-notes-empty"), DIM), Join::Break));
    } else {
        lines.extend(markdown::render_rows(&task.notes_md, width, &app.theme));
    }
    let rows: Vec<TextRow> = lines
        .iter()
        .map(|(line, join)| TextRow::new(line, *join))
        .collect();
    let paragraph = Paragraph::new(lines.into_iter().map(|(line, _)| line).collect::<Vec<_>>())
        .wrap(Wrap { trim: false });
    let total = paragraph.line_count(inner.width);
    let last = total.saturating_sub(inner.height as usize);
    let scroll = app.detail_scroll().map_or(0, |cell| {
        cell.set(cell.get().min(last));
        cell.get()
    });
    frame.render_widget(paragraph.scroll((scroll as u16, 0)), inner);
    // Every line is laid out to fit already; one the paragraph wraps again (only in a
    // detail too narrow for a field's label) would put the rows out of step with the
    // screen, so then nothing can be selected.
    if total == rows.len() {
        highlight_selection(frame, app, task.id, inner, scroll, &rows);
        app.frame_map.borrow_mut().detail_text = Some(DetailText {
            task: task.id,
            inner,
            last,
            rows,
        });
    }
    draw_scrollbar(frame, area, inner, total, scroll, focused || !framed);
}

/// Shows the text selected in the detail reversed, up to the end of each row's text.
fn highlight_selection(
    frame: &mut Frame,
    app: &App,
    task: uuid::Uuid,
    inner: Rect,
    scroll: usize,
    rows: &[TextRow],
) {
    let Some(selection) = app.detail_selection(task, inner.width) else {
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
        let buffer = frame.buffer_mut();
        for col in from..=end.min(usize::from(inner.width) - 1) {
            let cell = &mut buffer[(inner.x + col as u16, inner.y + y)];
            cell.set_style(cell.style().add_modifier(Modifier::REVERSED));
        }
    }
}

/// Width of a field's label column in the task detail.
pub(super) const LABEL_WIDTH: usize = 9;

/// A field of the task detail: its label, then the value beside it. A value too long for
/// the line wraps under itself, keeping its parts (a date, how far it is) whole where it
/// can; when even that leaves too little room, the value goes below the label.
/// Each line comes with how it follows the one above.
fn field_lines(
    label: String,
    value: Vec<Span<'static>>,
    width: usize,
) -> Vec<(Line<'static>, Join)> {
    let label = Span::styled(pad_to_width(&label, LABEL_WIDTH), DIM);
    let value_width: usize = value.iter().map(|s| s.content.width()).sum();
    if LABEL_WIDTH + value_width <= width {
        let mut spans = vec![label];
        spans.extend(value);
        return vec![(Line::from(spans), Join::Break)];
    }
    let (mut lines, indent) = if width >= LABEL_WIDTH + 12 {
        (Vec::new(), LABEL_WIDTH)
    } else {
        (vec![(Line::from(label.clone()), Join::Break)], 2)
    };
    let room = width.saturating_sub(indent).max(1);
    let mut line: Vec<Span<'static>> = Vec::new();
    // How `line` follows the one above.
    let mut join = Join::Break;
    let mut used = 0;
    for span in value {
        for (i, (piece, spaced)) in wrap_spaced(&span.content, room).into_iter().enumerate() {
            let sep = usize::from(used > 0);
            if used > 0 && used + sep + piece.width() > room {
                lines.push((Line::from(std::mem::take(&mut line)), join));
                used = 0;
            }
            if line.is_empty() {
                // Parts of a value are apart, and so are the words of one, unless a
                // word too long for a row was cut.
                join = Join::Wrap {
                    space: i == 0 || spaced,
                    indent,
                };
                line.push(if lines.is_empty() {
                    join = Join::Break;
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
        lines.push((Line::from(line), join));
    }
    lines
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

/// What the footer shows, one line per row.
struct Footer {
    lines: Vec<Line<'static>>,
    /// Text cursor as (column, row) within the footer.
    cursor: Option<(u16, u16)>,
}

fn footer_max_rows(height: u16) -> usize {
    (height as usize / 3).clamp(1, FOOTER_MAX_ROWS)
}

fn footer(app: &App, width: u16, max_rows: usize) -> Footer {
    // Every row starts with this margin.
    let text_width = (width as usize).saturating_sub(1);
    let plain = |lines| Footer {
        lines,
        cursor: None,
    };
    match &app.mode {
        Mode::Input(input) => match &app.status {
            // A failed save leaves the input open: the error goes above it.
            Some(Status {
                text, error: true, ..
            }) if max_rows > 1 => over_input(
                app,
                input,
                text_width,
                max_rows,
                status_lines(text, text_width, 1, Color::Red),
            ),
            // A slow save leaves it open too: say why the next `enter` waits. No other
            // message shows here, so none can stand in for this one.
            _ if app.slow_write && max_rows > 1 => over_input(
                app,
                input,
                text_width,
                max_rows,
                status_lines(&fl!("tui-saving"), text_width, 1, Color::Yellow),
            ),
            _ => input_footer(app, input, text_width, max_rows),
        },
        Mode::ConfirmDeleteProject {
            name,
            open,
            completed,
            ..
        } => {
            let tasks = project_tasks(*open, *completed);
            plain(confirm_delete_lines(
                name,
                |name| {
                    fl!(
                        "tui-confirm-delete-project",
                        name = name,
                        tasks = tasks.as_str()
                    )
                },
                text_width,
                max_rows,
            ))
        }
        Mode::ConfirmDeleteTask {
            title,
            open,
            completed,
            ..
        } => {
            let subtasks = (open + completed > 0).then(|| task_subtasks(*open, *completed));
            plain(confirm_delete_lines(
                title,
                |name| match &subtasks {
                    Some(subtasks) => fl!(
                        "tui-confirm-delete-task-subtasks",
                        name = name,
                        subtasks = subtasks.as_str()
                    ),
                    None => fl!("tui-confirm-delete-task", name = name),
                },
                text_width,
                max_rows,
            ))
        }
        _ => plain(match &app.status {
            Some(Status { text, error, .. }) => {
                let color = if *error { Color::Red } else { Color::Green };
                status_lines(text, text_width, max_rows, color)
            }
            // The keys do nothing yet.
            None if app.load_state != LoadState::Ready => Vec::new(),
            None if app.slow_write => {
                status_lines(&fl!("tui-saving"), text_width, max_rows, Color::Yellow)
            }
            None => hints(width, max_rows, &app.hint_context()),
        }),
    }
}

/// The input with `lines` above it; the input gives up one row for them.
fn over_input(
    app: &App,
    input: &Input,
    text_width: usize,
    max_rows: usize,
    mut lines: Vec<Line<'static>>,
) -> Footer {
    let mut footer = input_footer(app, input, text_width, max_rows - 1);
    lines.append(&mut footer.lines);
    Footer {
        lines,
        cursor: footer.cursor.map(|(column, row)| (column, row + 1)),
    }
}

/// Puts the margin in front of each wrapped row.
fn margined(rows: Vec<Vec<Span<'static>>>) -> Vec<Line<'static>> {
    rows.into_iter()
        .map(|row| {
            let mut spans = vec![Span::raw(" ")];
            spans.extend(row);
            Line::from(spans)
        })
        .collect()
}

/// What goes with a project: `its 12 tasks (3 open, 9 completed)`.
fn project_tasks(open: u64, completed: u64) -> String {
    let total = open + completed;
    fl!(
        "tui-project-tasks",
        total = total,
        parts = count_parts(open, completed)
    )
}

/// What goes with a task: `its 3 subtasks (1 open, 2 completed)`.
fn task_subtasks(open: u64, completed: u64) -> String {
    let total = open + completed;
    fl!(
        "tui-task-subtasks",
        total = total,
        parts = count_parts(open, completed)
    )
}

/// The counts that are not zero: `3 open, 9 completed`.
fn count_parts(open: u64, completed: u64) -> String {
    let mut parts = Vec::new();
    if open > 0 {
        parts.push(fl!("tui-count-open", count = open));
    }
    if completed > 0 {
        parts.push(fl!("tui-count-completed", count = completed));
    }
    parts.join(", ")
}

/// The question about deleting the project or task `title`, wrapped. A title too long
/// for `max_rows` is shortened, so that the keys that answer stay in view. `message`
/// builds the question around the name it is given.
fn confirm_delete_lines(
    title: &str,
    message: impl Fn(&str) -> String,
    width: usize,
    max_rows: usize,
) -> Vec<Line<'static>> {
    // The title stands out, so the message is written around a placeholder that cannot
    // be in it, and split there. This lets a translation put the name anywhere.
    const NAME: &str = "\u{E000}";
    let message = message(NAME);
    let (start, end) = message.split_once(NAME).unwrap_or((&message, ""));
    let red = Style::new().fg(Color::Red);
    let question = |title: String| {
        let spans = vec![
            Span::styled(start.to_string(), red),
            Span::styled(format!("“{title}”"), Style::new().bold()),
            Span::styled(end.to_string(), red),
        ];
        wrap_spans(spans, width)
    };
    let mut rows = question(title.to_string());
    let mut room = title.width().min(width * max_rows);
    while rows.len() > max_rows && room > 0 {
        room -= 1;
        rows = question(truncate(title, room));
    }
    // Too narrow even without the title: the end is what says how to answer.
    let hidden = rows.len().saturating_sub(max_rows);
    margined(rows.split_off(hidden))
}

/// The message, wrapped, ending in `…` if it does not fit in `max_rows`.
fn status_lines(text: &str, width: usize, max_rows: usize, color: Color) -> Vec<Line<'static>> {
    let mut rows = wrap(text, width);
    if rows.len() > max_rows {
        rows.truncate(max_rows);
        let last = rows.last_mut().expect("at least one row");
        if last.width() >= width {
            last.pop();
        }
        last.push('…');
    }
    let style = Style::new().fg(color);
    margined(
        rows.into_iter()
            .map(|row| vec![Span::styled(row, style)])
            .collect(),
    )
}

/// Columns the project's name may take in the pill of the add input.
const INPUT_PILL_MAX: usize = 20;

/// The prompt and the text, wrapped. Past `max_rows` it shows the rows around the
/// cursor, with `…` in the margin next to hidden ones.
fn input_footer(app: &App, input: &Input, width: usize, max_rows: usize) -> Footer {
    let (name, hint) = input.prompt();
    // What follows the name: the counter of a title and the explanation, in parentheses.
    let counter = input
        .title_chars()
        .zip(input.char_limit())
        .map(|(chars, limit)| format!("{chars}/{limit}"));
    let full = match (&counter, &hint) {
        (Some(counter), Some(hint)) => format!(" ({counter}, {hint}): "),
        (Some(counter), None) => format!(" ({counter}): "),
        (None, Some(hint)) => format!(" ({hint}): "),
        (None, None) => ": ".to_string(),
    };
    let short = match &counter {
        Some(counter) => format!(" ({counter}): "),
        None => ": ".to_string(),
    };
    // The project a new task goes to, as a pill after the name.
    let target = app
        .add_target_name(input)
        .map(|project| truncate(&project, INPUT_PILL_MAX));
    let pill_width = target.as_deref().map_or(0, |t| 1 + pill::width(t));
    // When the prompt would leave little room to type, the explanation goes first, then
    // the pill; the counter always stays.
    let candidates = [(full, true), (short.clone(), true), (short, false)];
    let fits = |rest: &str, with_pill: bool| {
        let used = name.width() + rest.width() + if with_pill { pill_width } else { 0 };
        width.saturating_sub(used) >= INPUT_MIN_WIDTH
    };
    let (rest, with_pill) = candidates
        .iter()
        .find(|(rest, with_pill)| fits(rest, *with_pill))
        .unwrap_or(&candidates[2])
        .clone();
    let target = target.filter(|_| with_pill);
    let prompt_width = name.width() + rest.width() + target.as_deref().map_or(0, |_| pill_width);
    let prompt_color = if input.title_over_limit() {
        Color::Red
    } else {
        ACCENT
    };
    let prompt_style = Style::new().fg(prompt_color);
    let mut prompt = vec![Span::styled(name, prompt_style)];
    if let Some(target) = &target {
        let (bg, fg) = app.theme.quiet_pill(true);
        prompt.push(Span::raw(" "));
        prompt.extend(pill::pill(target, bg, fg, app.icons));
    }
    prompt.push(Span::styled(rest, prompt_style));
    let chars: Vec<char> = input.text.chars().collect();
    let layout = input_rows(&chars, prompt_width, input.cursor, width);
    let total = layout.rows.len();
    let visible = total.min(max_rows);
    let first = input_scroll(app.input_offset.get(), layout.cursor_row, total, visible);
    app.input_offset.set(first);

    let mut prompt = Some(prompt);
    let lines = layout
        .rows
        .into_iter()
        .enumerate()
        .skip(first)
        .take(visible)
        .map(|(row, text)| {
            let hidden = (row == first && first > 0)
                || (row + 1 == first + visible && first + visible < total);
            let margin = if hidden { "…" } else { " " };
            let mut spans = vec![Span::styled(margin, DIM)];
            if row == 0
                && let Some(prompt) = prompt.take()
            {
                spans.extend(prompt);
            }
            spans.push(Span::raw(text));
            Line::from(spans)
        })
        .collect();
    Footer {
        lines,
        cursor: Some((
            (1 + layout.cursor_column) as u16,
            (layout.cursor_row - first) as u16,
        )),
    }
}

/// First row to show of an input with `visible` rows on screen. Starts from the
/// previous frame's and moves only as far as needed to keep the cursor in view.
fn input_scroll(previous: usize, cursor_row: usize, total: usize, visible: usize) -> usize {
    previous
        .min(total - visible)
        .min(cursor_row)
        .max((cursor_row + 1).saturating_sub(visible))
}

/// Keys and labels of the footer, left to right: a key is offered only if pressing it
/// does something now, and its label says what. The help popup stays the full reference.
pub fn footer_hints(context: &HintContext) -> Vec<(&'static str, String)> {
    let &HintContext {
        focus,
        target,
        filtered,
        task_open,
        project_deletable,
        to_parent,
    } = context;
    let mut actions = keymap::HINTS.to_vec();
    // First, so a narrow footer still says how to get back to the list.
    match focus {
        Focus::List => {
            let on_task = matches!(target, Target::Task { .. });
            let on_section = matches!(target, Target::Section { .. });
            actions.retain(|a| match a {
                Action::ToggleDone => on_task || on_section,
                Action::FocusRight => on_task || task_open,
                _ => on_task || !a.on_subtask(),
            });
            if task_open || filtered {
                actions.insert(0, Action::Back);
            }
        }
        Focus::Detail => {
            actions.retain(|a| *a != Action::FocusRight);
            actions.splice(0..0, [Action::Back, Action::FocusLeft]);
        }
        Focus::Sidebar => {
            actions.retain(|a| match a {
                Action::Delete | Action::EditTitle => project_deletable,
                Action::FocusRight => false,
                _ => !a.on_subtask(),
            });
            actions.insert(0, Action::FocusRight);
        }
    }
    let label = |action: Action, what| match (action, target) {
        (Action::FocusRight, _) if focus == Focus::Sidebar => fl!("tui-hint-tasks"),
        (Action::EditTitle, _) if focus == Focus::Sidebar => fl!("tui-hint-rename"),
        (Action::FocusLeft, _) if to_parent => fl!("tui-hint-parent"),
        (Action::Back, _) if focus == Focus::List && !task_open => fl!("tui-hint-clear"),
        (Action::ToggleDone, Target::Task { completed: true }) => fl!("tui-hint-undone"),
        (Action::ToggleDone, Target::Section { collapsed: false }) => fl!("tui-hint-fold"),
        (Action::ToggleDone, Target::Section { collapsed: true }) => fl!("tui-hint-unfold"),
        _ => what,
    };
    actions
        .into_iter()
        .filter_map(|action| {
            let (key, what) = action.hint()?;
            Some((key, label(action, what)))
        })
        .collect()
}

/// Rows the key hints may take, however many more the footer has.
const HINT_ROWS: usize = 2;

/// Key hints that fit the footer, in order on up to two rows, with `? help` always on the
/// right of the last one: the help lists every key, so it is the one hint that must not be
/// dropped. A space goes before each hint, and one more after the help.
fn hints(width: u16, max_rows: usize, context: &HintContext) -> Vec<Line<'static>> {
    let width = width as usize;
    let cells = |key: &str, what: &str| key.width() + what.width() + 2;
    let used = |row: &[(&str, String)]| row.iter().map(|(k, w)| cells(k, w)).sum::<usize>();
    let (help_key, help_what) = Action::Help.hint().expect("help has a footer hint");
    let help_width = cells(help_key, &help_what) + 1;
    let max_rows = max_rows.clamp(1, HINT_ROWS);
    // Only the last row there can be keeps room for the help; the others end in a blank
    // column, as the help's does.
    let room = |row: usize| match row + 1 == max_rows {
        true => width.saturating_sub(help_width),
        false => width.saturating_sub(1),
    };

    let mut rows: Vec<Vec<(&'static str, String)>> = vec![Vec::new()];
    for (key, what) in footer_hints(context) {
        let len = cells(key, &what);
        let last = rows.len() - 1;
        if used(&rows[last]) + len > room(last) {
            if rows.len() == max_rows || len > room(rows.len()) {
                break;
            }
            rows.push(Vec::new());
        }
        rows.last_mut().expect("a row").push((key, what));
    }
    // A row too full for the help leaves it one of its own, with its last hint if that
    // fits beside it.
    let last = rows.len() - 1;
    if help_width <= width && rows.len() < max_rows && used(&rows[last]) + help_width > width {
        let mut next = Vec::new();
        if let Some((key, what)) = rows[last].pop() {
            match cells(key, &what) + help_width <= width {
                true => next.push((key, what)),
                false => rows[last].push((key, what)),
            }
        }
        rows.push(next);
    }

    let hint = |key: &'static str, what: &str| {
        [
            Span::styled(format!(" {key}"), Style::new().fg(ACCENT)),
            Span::styled(format!(" {what}"), DIM),
        ]
    };
    let count = rows.len();
    rows.into_iter()
        .enumerate()
        .map(|(i, row)| {
            let taken = used(&row);
            let mut spans: Vec<Span<'static>> = row
                .into_iter()
                .flat_map(|(key, what)| hint(key, &what))
                .collect();
            if i + 1 == count && help_width <= width {
                spans.push(Span::raw(" ".repeat(width - help_width - taken)));
                spans.extend(hint(help_key, &help_what));
                spans.push(Span::raw(" "));
            }
            Line::from(spans)
        })
        .collect()
}

/// A centered popup for `rows` rows of text and its borders, as tall as the screen allows.
fn popup_area(area: Rect, rows: usize) -> Rect {
    let height = (rows as u16 + 2).min(area.height);
    let width = POPUP_WIDTH.min(area.width);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

/// The projects that match what is typed, under an input row.
fn draw_picker(frame: &mut Frame, app: &App, picker: &Picker, area: Rect) {
    let matches = picker.matches(app);
    let selected = picker.selected.min(matches.len().saturating_sub(1));
    let popup = popup_area(area, matches.len().max(1) + 1);
    let room = (popup.width as usize).saturating_sub(4);
    let items: Vec<ListItem> = if matches.is_empty() {
        vec![ListItem::new(Line::styled(
            format!(" {}", fl!("tui-picker-no-match")),
            Style::new().dim(),
        ))]
    } else {
        matches
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let name = truncate(&app.project_name(*id), room);
                ListItem::new(if i == selected {
                    let row = Line::raw(format!(" {name}"));
                    with_selection_bar(row.into())
                } else {
                    Line::raw(format!(" {name}")).into()
                })
            })
            .collect()
    };
    let (title, bottom) = match &picker.purpose {
        Purpose::Move { title, .. } => (
            format!(
                " {} ",
                fl!(
                    "tui-picker-move-title",
                    title = truncate(title, room.saturating_sub(7))
                )
            ),
            format!(" {} ", fl!("tui-picker-move-hint")),
        ),
        Purpose::Goto => (
            format!(" {} ", fl!("tui-picker-goto-title")),
            format!(" {} ", fl!("tui-picker-goto-hint")),
        ),
    };
    let block = Block::bordered()
        .border_style(Style::new().fg(ACCENT))
        .title(title)
        .title_bottom(bottom);
    let inner = block.inner(popup);
    let list = List::new(items).highlight_style(app.theme.selection());
    let mut state = ListState::default()
        .with_offset(app.move_offset.get())
        .with_selected((!matches.is_empty()).then_some(selected));
    frame.render_widget(Clear, popup);
    frame.render_widget(block, popup);
    let [input, rows] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
    let typed = format!("> {}", picker.query);
    let cursor = input.x + typed.width() as u16;
    frame.render_widget(Paragraph::new(typed), input);
    frame.set_cursor_position((cursor.min(input.right().saturating_sub(1)), input.y));
    frame.render_stateful_widget(list, rows, &mut state);
    app.move_offset.set(state.offset());
}

fn draw_help(frame: &mut Frame, app: &App, area: Rect) {
    // A leading space and the key padded to `KEY_COLUMN` come before each description.
    const KEY_COLUMN: usize = 10;
    let indent = 1 + KEY_COLUMN;
    let width = POPUP_WIDTH.min(area.width) as usize;
    // Two columns for the borders.
    let room = width.saturating_sub(2 + indent).max(1);
    let mut lines: Vec<Line> = Vec::new();
    for (k, what) in keymap::help_rows() {
        let mut rows = wrap(&what, room).into_iter();
        let key = Span::styled(format!(" {k:<KEY_COLUMN$}"), Style::new().fg(ACCENT));
        lines.push(Line::from(vec![
            key,
            Span::raw(rows.next().unwrap_or_default()),
        ]));
        for row in rows {
            lines.push(Line::from(vec![
                Span::raw(" ".repeat(indent)),
                Span::raw(row),
            ]));
        }
    }
    let popup = popup_area(area, lines.len());
    let height = popup.height;
    // The borders take two rows. A window resized while the help is open may leave the
    // offset past the end.
    let last = lines
        .len()
        .saturating_sub(height.saturating_sub(2) as usize);
    app.help_last.set(last);
    app.help_offset.set(app.help_offset.get().min(last));
    let title = if last == 0 {
        format!(" {} ", fl!("tui-help-title"))
    } else {
        format!(" {} ", fl!("tui-help-title-scroll"))
    };
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines)
            .scroll((app.help_offset.get() as u16, 0))
            .block(
                Block::bordered()
                    .border_style(Style::new().fg(ACCENT))
                    .title(title),
            ),
        popup,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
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

    #[test]
    fn project_tasks_counts_and_pluralizes() {
        assert_eq!(project_tasks(1, 0), "its 1 task (1 open)");
        assert_eq!(project_tasks(0, 1), "its 1 task (1 completed)");
        assert_eq!(project_tasks(3, 9), "its 12 tasks (3 open, 9 completed)");
        assert_eq!(project_tasks(1, 1), "its 2 tasks (1 open, 1 completed)");
        assert_eq!(
            project_tasks(1000, 234),
            "its 1234 tasks (1000 open, 234 completed)"
        );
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

    #[test]
    fn due_labels_keep_their_format() {
        let today = day("2026-10-19");
        assert_eq!(
            due_label(day("2026-10-09"), today, &Theme::default()).0,
            "9 Oct"
        );
        assert_eq!(due_label(today, today, &Theme::default()).0, "today");
        assert_eq!(
            due_label(day("2026-10-20"), today, &Theme::default()).0,
            "tomorrow"
        );
        assert_eq!(
            due_label(day("2026-10-23"), today, &Theme::default()).0,
            "Fri"
        );
        assert_eq!(
            due_label(day("2026-11-03"), today, &Theme::default()).0,
            "3 Nov"
        );
    }
}
