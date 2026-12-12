//! Drawing. Wide terminals get a sidebar of views; narrow ones (e.g. a side panel in
//! herdr or tmux) one panel at a time: the list, or the sidebar or the open task over the
//! whole width while it has the focus.
//!
//! Each panel is a widget in a module of its own, built from props that hold only what it
//! shows, never `&App`: the header, the sidebar, the list, the detail and the footer. This
//! module is the only one that reads `&App`: it lays the panels out, builds their props
//! from the state, and puts what they drew together into the [`FrameMap`].

use std::borrow::Cow;
use std::sync::Arc;
use std::time::Instant;

use nudo_core::model::{ProjectId, StageDef, StageId, Task, TaskId};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::widgets::Widget;

use super::app::{
    App, CompletedFilter, DashboardScope, DashboardTab, Focus, InputKind, Modal, View,
};
use crate::tui::app::frame_map::{FrameMap, ScrollPanel};
use crate::tui::shared::anim;
use crate::tui::shared::settings::Setting;
use crate::tui::shared::theme::Theme;
use dashboard::{Dashboard, DashboardProps};
use detail::DetailPane;
use footer::{Footer, FooterProps};
use header::{Header, HeaderProps};
use header_filter::FilterProps;
use list::TaskList;
use panel::{PanelProps, PanelScrollbar};
use panels::Panels;
use row_layout::{RowContext, TaskSource};
use sidebar::{SidebarEntry, SidebarSearchProps, SidebarView};

// The modules the TUI's tests reach into are visible to them; the others are the view's.
mod dashboard;
pub(in crate::tui) mod detail;
mod detail_comments;
mod detail_deps;
mod detail_fields;
mod detail_labels;
mod detail_links;
mod detail_margin;
mod detail_paint;
mod detail_question;
mod detail_remotes;
mod detail_section;
mod detail_subtasks;
mod detail_table;
mod footer;
mod footer_chips;
mod header;
mod header_filter;
pub(in crate::tui) mod hints;
pub(in crate::tui) mod hyperlink;
pub(in crate::tui) mod icons;
mod list;
mod list_gaps;
mod logo;
pub(in crate::tui) mod markdown;
mod markdown_cache;
mod markdown_code;
pub(in crate::tui) mod markdown_inline;
mod markdown_table;
pub(in crate::tui) mod panel;
mod panels;
mod pills;
mod project_title;
pub(in crate::tui) mod row_layout;
mod search_field;
mod sidebar;
pub(in crate::tui) mod task_row;
mod task_tree;
pub(in crate::tui) mod terminal_app;
mod text_selection;

pub use crate::tui::shared::layout::SIDEBAR_WIDTH;

/// Draws `app`, which it only reads, and returns what it drew: where each panel is and how
/// far each one is scrolled, for `App::drawn` to take in.
pub fn draw(frame: &mut Frame, app: &App) -> FrameMap {
    // Only what this frame draws can be clicked; the offsets start where the state has them.
    let mut map = FrameMap::new(app.scroll());
    let screen = frame.area();
    let panels = Panels::new(app, screen.width);
    let header = Header::new(&header_props(app, panels.list()), screen.width);
    let footer = Footer::new(
        &footer_props(app),
        screen.width,
        footer::max_rows(screen.height),
    );
    map.input = footer.input();
    // The footer sits on a band of its own color, which starts half a row above it and ends
    // half a row below it, to set it off the panels and center the text.
    let band = match footer.height() {
        0 => 0,
        rows => rows + 2,
    };
    let [main, band_area] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(band)]).areas(screen);
    let footer_area = Rect {
        y: band_area.y.saturating_add(1).min(band_area.bottom()),
        // On a short screen the text wins over the bottom padding.
        height: footer.height().min(band_area.height.saturating_sub(1)),
        ..band_area
    };
    let mut preview = None;
    if let Some(props) = dashboard_props(app) {
        // The dashboard covers the header and the panels, so nothing of them can be clicked.
        let dashboard = Dashboard::new(props);
        map.dashboard_close = Some(dashboard.close_button(main));
        map.dashboard_tabs = dashboard.tab_buttons(main);
        preview = dashboard.preview_area(main);
        dashboard.render(main, frame.buffer_mut());
    } else {
        let [header_area, body] =
            Layout::vertical([Constraint::Length(header.height()), Constraint::Min(1)]).areas(main);
        map.header = header.buttons(header_area);
        if let Some((x, y)) = header.cursor(header_area) {
            frame.set_cursor_position((x, y));
        }
        header.render(header_area, frame.buffer_mut());
        panels::draw_body(app, &panels, &mut map, body, frame.buffer_mut());
        if let Some(at) = map.sidebar_cursor {
            frame.set_cursor_position(at);
        }
    }

    if let Some((column, row)) = footer.cursor() {
        let x = (footer_area.x + column).min(footer_area.right().saturating_sub(1));
        frame.set_cursor_position((x, footer_area.y + row));
    }
    map.add_chips = footer.chips(footer_area);
    map.input_area = footer.input_area(footer_area);
    paint_band(
        frame.buffer_mut(),
        band_area,
        footer_area,
        app.chrome().theme(),
    );
    let theme = app.chrome().theme();
    // A question or an input in the footer holds every key as a popup does: what is above
    // it darkens. The search is typed where it narrows the list, which stays in sight.
    if matches!(app.modal(), Modal::Confirm(_)) || app.modal().is_footer_input() {
        dim_behind(frame.buffer_mut(), main, theme);
    }
    footer.render(footer_area, frame.buffer_mut());
    // A popup darkens what is behind it, which it holds the keys of.
    if app.modal().dims_behind() {
        dim_behind(frame.buffer_mut(), screen, theme);
    }
    match app.modal() {
        Modal::Help(help) => {
            let drawn = help.render(screen, frame.buffer_mut(), theme);
            let bar = PanelScrollbar {
                panel: ScrollPanel::Help,
                total: drawn.total,
                top: drawn.scroll.offset,
                thick: true,
            };
            map.scrollbars
                .extend(bar.render(drawn.popup, drawn.text, frame.buffer_mut(), theme));
            map.help_scroll = Some(drawn.scroll);
            map.popup = Some(drawn.popup);
        }
        Modal::Pick(picker) => {
            let room = picker.room(screen, preview);
            let (first, popup) = picker.render(frame, room, theme);
            map.picker_scroll = Some(first);
            map.popup = Some(popup);
        }
        Modal::Labels(picker) | Modal::AddLabels { picker, .. } => {
            let (first, popup, rows) = picker.render(frame, screen, theme, app.chrome().icons());
            map.picker_scroll = Some(first);
            map.popup = Some(popup);
            map.popup_rows = Some(rows);
        }
        Modal::Color { picker, .. } => {
            let (popup, cells) = picker.render(frame, screen, theme);
            map.popup = Some(popup);
            map.popup_cells = cells;
        }
        _ => {}
    }
    map
}

/// The footer's band: `footer_area` on the popup surface, with the row above `band_area`'s
/// text half of it (its lower half takes the band's color, so the band starts half a row above
/// the text) and the row below the other half.
fn paint_band(buf: &mut Buffer, band_area: Rect, footer_area: Rect, theme: Theme) {
    let surface = theme.popup();
    buf.set_style(footer_area, ratatui::style::Style::new().bg(surface));
    let style = ratatui::style::Style::new().fg(surface);
    if band_area.height > 0 {
        for x in band_area.left()..band_area.right() {
            buf[(x, band_area.y)].set_symbol("▄").set_style(style);
        }
    }
    // Below the text goes the same: the upper half of the last row takes the band's color.
    if footer_area.bottom() < band_area.bottom() {
        for x in band_area.left()..band_area.right() {
            buf[(x, band_area.bottom() - 1)]
                .set_symbol("▀")
                .set_style(style);
        }
    }
}

/// The sidebar in `area`, `framed` beside the list, and where it drew its views and its
/// scrollbar.
fn draw_sidebar(app: &App, framed: bool, map: &mut FrameMap, area: Rect, buf: &mut Buffer) {
    let drawn = sidebar(app, framed).render(area, buf, &mut map.scroll);
    map.sidebar = Some(drawn.views);
    map.sidebar_cursor = drawn.caret;
    map.scrollbars.extend(drawn.scrollbar);
}

/// The list in `area`, and where it drew its rows, its button and its scrollbar.
fn draw_list(app: &App, map: &mut FrameMap, area: Rect, panel: PanelProps, buf: &mut Buffer) {
    let list = TaskList {
        load: app.session().load_state(),
        rows: app.rows(),
        context: row_context(app),
        selected: app.list().selected(),
        show_selection: app.has_selection(),
        searching: app.search_active(),
        free: app.scroll().list_free,
        selection: app.list_selection(),
        panel,
    };
    let drawn = list.render(area, buf, &mut map.scroll.list);
    map.list = Some(drawn.rows);
    map.list_text = Arc::new(drawn.texts);
    map.scrollbars.extend(drawn.scrollbar);
    if drawn.nav.is_some() {
        map.nav = drawn.nav;
    }
}

/// The open task in `area`, if there is one, and where it drew it and how far it scrolled.
pub(in crate::tui) fn draw_detail(
    app: &App,
    map: &mut FrameMap,
    area: Rect,
    panel: PanelProps,
    buf: &mut Buffer,
) {
    let Some(task) = app.open_task() else {
        return;
    };
    let all = app.subtasks(task.id);
    let detail = DetailPane {
        task,
        stages: app.data().stage_defs(task.project_id),
        project: app.project_name(task.project_id),
        parent: task.parent_id.and_then(|id| app.task(id)),
        subtask_counts: (all.iter().filter(|t| !t.is_completed()).count(), all.len()),
        subtasks: all,
        highlighted: app.detail().item(),
        picked: app.detail().picked(),
        refs: app.task_refs(task),
        unloaded: detail_deps::unloaded(app, task),
        reveal: app.detail().reveal(),
        selection: app.detail_selection(task.id),
        scroll: app.detail_scroll().unwrap_or(0),
        anchor: app.detail().anchor(),
        today: app.today(),
        theme: app.chrome().theme(),
        icons: app.chrome().icons(),
        blink: app.chrome().blink_phase(),
        density: app.chrome().density(),
        ids: app.chrome().ids(),
        panel,
    };
    let drawn = detail.render(area, buf);
    map.detail = Some(drawn.area);
    map.detail_scroll = Some(drawn.scroll);
    map.detail_anchor = drawn.anchor;
    map.detail_text = drawn.text.map(Arc::new);
    map.detail_items = drawn.items;
    map.detail_labels = drawn.labels;
    map.detail_buttons = drawn.detail_buttons;
    map.scrollbars.extend(drawn.scrollbar);
    if drawn.nav.is_some() {
        map.nav = drawn.nav;
    }
}

/// Darkens every cell of `area`, for a popup over it: the colors go most of the way to
/// the terminal's background (see [`Theme::darkened`]), and bold, reversed and blinking
/// text lose those.
fn dim_behind(buf: &mut Buffer, area: Rect, theme: Theme) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let cell = &mut buf[(x, y)];
            let (fg, bg) = (
                theme.darkened(cell.fg, true),
                theme.darkened(cell.bg, false),
            );
            cell.set_fg(fg).set_bg(bg);
            // Bold and reversed text would stand out of the dark.
            cell.modifier
                .remove(Modifier::BOLD | Modifier::REVERSED | Modifier::SLOW_BLINK);
        }
    }
}

/// What the header shows of the view, the search, the label filter (its buttons only when
/// the `list` is on screen) and the connection.
fn header_props(app: &App, list: bool) -> HeaderProps<'_> {
    HeaderProps {
        title: app.view_title(app.list().view()),
        git: app.view_is_git(app.list().view()),
        // Every view has a dashboard: its project's, or every project's (ADR 0119).
        dashboard: true,
        path: app.view_path(app.list().view()),
        search: match app.modal() {
            Modal::Input(input) if input.kind == InputKind::Search => Some(input.field.text()),
            _ => app.search_active().then_some(app.search().filter()),
        },
        search_cursor: match app.modal() {
            Modal::Input(input) if input.kind == InputKind::Search => Some(input.field.cursor()),
            _ => None,
        },
        completed: (app.list().done() != CompletedFilter::Hidden)
            .then(|| app.list().done().label()),
        filter: FilterProps {
            labels: app.label_filter().labels(),
            buttons: list,
            theme: app.chrome().theme(),
        },
        live: app.chrome().live(),
        server_is_local: app.chrome().server_is_local(),
        server_label: app.chrome().server_label(),
        server_api: app.chrome().server_api(),
        spinner: app.chrome().spinner(),
        icons: app.chrome().icons(),
    }
}

/// What the dashboard shows, while it is open: its project's title, or All's, and its tabs.
fn dashboard_props(app: &App) -> Option<DashboardProps<'_>> {
    let view = match app.dashboard().scope()? {
        DashboardScope::Project(id) => View::Project(id),
        DashboardScope::All => View::All,
    };
    let tabs = app.dashboard().tabs();
    Some(DashboardProps {
        title: app.view_title(view),
        git: app.view_is_git(view),
        path: app.view_path(view),
        tabs: tabs.iter().map(|tab| tab.title()).collect(),
        current: app.dashboard().tab().index(tabs),
        theme: app.chrome().theme(),
        icons: app.chrome().icons(),
        settings: (app.dashboard().tab() == DashboardTab::Settings)
            .then(|| dashboard::settings_body(app)),
        stats: (app.dashboard().tab() == DashboardTab::Stats).then(|| dashboard::stats_body(app)),
        factory: (app.dashboard().tab() == DashboardTab::Factory)
            .then(|| dashboard::factory_body(app)),
    })
}

/// The views in sidebar order, with their counts, and where the logo's pen is.
fn sidebar(app: &App, framed: bool) -> SidebarView {
    let entry = |view| SidebarEntry {
        view,
        icon: view_icon(app, view),
        name: app.view_title(view),
        count: app.view_count(view),
        overdue: app.overdue_count(view),
        home: matches!(view, View::Project(id) if Some(id) == app.session().home_project()),
    };
    let (views, current, search) = app.sidebar_listing();
    SidebarView {
        entries: views.into_iter().map(entry).collect(),
        current,
        search: search.map(|(text, cursor)| SidebarSearchProps { text, cursor }),
        logo_step: anim::logo_step_at(app.chrome().logo_since(), Instant::now()),
        theme: app.chrome().theme(),
        focused: app.focus() == Focus::Sidebar,
        framed,
        // The server under the version, as a column or over the whole width.
        connection: header::sidebar_connection(&header_props(app, false)),
    }
}

/// What goes before a view's name with `tui.icons` on: its icon, and nothing for a
/// project, which has none.
fn view_icon(app: &App, view: View) -> String {
    let icon = match view {
        _ if !app.chrome().icons() => return String::new(),
        View::Today => icons::TODAY,
        View::Upcoming => icons::UPCOMING,
        View::All => icons::ALL,
        View::Project(_) if app.view_is_inbox(view) => icons::INBOX,
        View::Project(_) => return String::new(),
    };
    format!("{icon} ")
}

/// What the rows of the list are drawn from.
pub(in crate::tui) fn row_context(app: &App) -> RowContext<'_> {
    RowContext {
        source: app,
        today: app.today(),
        theme: app.chrome().theme(),
        icons: app.chrome().icons(),
        blink: app.chrome().blink_phase(),
        density: app.chrome().density(),
        global: app.is_global(),
        ids: app.chrome().ids(),
    }
}

impl TaskSource for App {
    fn task(&self, id: TaskId) -> Option<&Task> {
        Self::task(self, id)
    }

    fn project_name(&self, id: ProjectId) -> Cow<'_, str> {
        Self::project_name(self, id)
    }

    fn is_highlighted(&self, id: TaskId) -> bool {
        Self::is_highlighted(self, id)
    }

    fn stage_def(&self, project: ProjectId, stage: StageId) -> Option<&StageDef> {
        self.data().stage_def(project, stage)
    }
}

/// What the footer shows: the input or question that is open, a message, or the keys.
fn footer_props(app: &App) -> FooterProps<'_> {
    let add_target = match app.modal() {
        Modal::Input(input) | Modal::AddLabels { input, .. } => app.add_target_name(input),
        _ => None,
    };
    FooterProps {
        modal: app.modal(),
        status: app.chrome().status(),
        slow_write: app.chrome().slow_write(),
        ready: app.session().is_ready(),
        hints: app.hint_context(),
        dashboard_hints: app.dashboard().is_open().then(|| {
            dashboard::hints(
                app.dashboard().tab(),
                app.dashboard().setting() == Setting::Server,
            )
        }),
        key_hints: app.chrome().key_hints(),
        add_target,
        theme: app.chrome().theme(),
        icons: app.chrome().icons(),
    }
}

#[cfg(test)]
mod tests {
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::style::{Color, Modifier, Style};

    use super::dim_behind;
    use crate::tui::shared::theme::Theme;

    #[test]
    fn behind_a_popup_every_cell_is_darkened_and_loses_its_weight() {
        let theme = Theme::new(false, true).with_background((0, 0, 0));
        let area = Rect::new(0, 0, 2, 1);
        let mut buf = Buffer::empty(area);
        let style = Style::new()
            .fg(Color::Rgb(200, 100, 50))
            .bg(Color::Rgb(100, 100, 100))
            .add_modifier(Modifier::BOLD | Modifier::REVERSED);
        buf.set_style(area, style);
        buf[(1, 0)].set_fg(Color::Reset).set_bg(Color::Reset);
        dim_behind(&mut buf, area, theme);
        let cell = &buf[(0, 0)];
        assert_eq!(cell.fg, theme.darkened(Color::Rgb(200, 100, 50), true));
        assert_eq!(cell.bg, theme.darkened(Color::Rgb(100, 100, 100), false));
        assert!(
            !cell
                .modifier
                .intersects(Modifier::BOLD | Modifier::REVERSED)
        );
        // The terminal's own colors: its text faint, its background as it is.
        let cell = &buf[(1, 0)];
        assert_eq!(cell.fg, theme.darkened(Color::Reset, true));
        assert_eq!(cell.bg, Color::Reset);
    }
}
