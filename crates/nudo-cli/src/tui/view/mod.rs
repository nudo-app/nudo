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

use nudo_core::model::{ProjectId, Task, TaskId};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::widgets::Widget;

use super::app::{App, CompletedFilter, DashboardTab, Focus, Modal, View};
use crate::tui::app::frame_map::FrameMap;
use crate::tui::shared::anim;
use dashboard::{Dashboard, DashboardProps};
use detail::DetailPane;
use footer::{Footer, FooterProps};
use header::{Header, HeaderProps};
use header_filter::FilterProps;
use list::TaskList;
use panel::PanelProps;
use panels::Panels;
use row_layout::{RowContext, TaskSource};
use sidebar::{SidebarEntry, SidebarView};

// The modules the TUI's tests reach into are visible to them; the others are the view's.
mod dashboard;
pub(in crate::tui) mod detail;
mod detail_comments;
mod detail_deps;
mod detail_fields;
mod detail_labels;
mod detail_links;
mod detail_margin;
mod detail_remotes;
mod detail_section;
mod detail_subtasks;
mod detail_table;
mod footer;
mod header;
mod header_filter;
pub(in crate::tui) mod hints;
pub(in crate::tui) mod hyperlink;
pub(in crate::tui) mod icons;
mod list;
mod list_gaps;
mod logo;
pub(in crate::tui) mod markdown;
mod markdown_code;
pub(in crate::tui) mod markdown_inline;
mod markdown_table;
pub(in crate::tui) mod panel;
mod panels;
mod pills;
mod project_title;
pub(in crate::tui) mod row_layout;
mod sidebar;
pub(in crate::tui) mod task_row;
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
        &footer_props(app, panels.room_beside),
        screen.width,
        footer::max_rows(screen.height),
    );
    map.input = footer.input();
    let [main, footer_area] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(footer.height())]).areas(screen);
    if let Some(props) = dashboard_props(app) {
        // The dashboard covers the header and the panels, so nothing of them can be clicked.
        let dashboard = Dashboard::new(props);
        map.dashboard_close = Some(dashboard.close_button(main));
        map.dashboard_tabs = dashboard.tab_buttons(main);
        dashboard.render(main, frame.buffer_mut());
    } else {
        let [header_area, body] =
            Layout::vertical([Constraint::Length(header.height()), Constraint::Min(1)]).areas(main);
        map.header = header.buttons(header_area);
        header.render(header_area, frame.buffer_mut());
        panels::draw_body(app, &panels, &mut map, body, frame.buffer_mut());
    }

    if let Some((column, row)) = footer.cursor() {
        let x = (footer_area.x + column).min(footer_area.right().saturating_sub(1));
        frame.set_cursor_position((x, footer_area.y + row));
    }
    map.add_chips = footer.chips(footer_area);
    footer.render(footer_area, frame.buffer_mut());
    match app.modal() {
        Modal::Help(help) => {
            map.help_scroll = Some(help.render(screen, frame.buffer_mut(), app.chrome().theme()));
        }
        Modal::Pick(picker) => {
            map.picker_scroll = Some(picker.render(frame, screen, app.chrome().theme()));
        }
        Modal::Labels(picker) | Modal::AddLabels { picker, .. } => {
            let (theme, icons) = (app.chrome().theme(), app.chrome().icons());
            map.picker_scroll = Some(picker.render(frame, screen, theme, icons));
        }
        _ => {}
    }
    map
}

/// The sidebar in `area`, `framed` beside the list, and where it drew its views and its
/// scrollbar.
fn draw_sidebar(app: &App, framed: bool, map: &mut FrameMap, area: Rect, buf: &mut Buffer) {
    let (views, scrollbar) = sidebar(app, framed).render(area, buf, &mut map.scroll);
    map.sidebar = Some(views);
    map.scrollbars.extend(scrollbar);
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
    let detail = DetailPane {
        task,
        project: app.project_name(task.project_id),
        parent: task.parent_id.and_then(|id| app.task(id)),
        subtasks: app.subtasks(task.id),
        subtask_counts: {
            let all = app.subtasks(task.id);
            (all.iter().filter(|t| t.is_completed()).count(), all.len())
        },
        highlighted: app.detail().item(),
        refs: app.task_refs(task),
        unloaded: detail_deps::unloaded(app, task),
        reveal: app.detail().reveal(),
        selection: app.detail_selection(task.id),
        scroll: app.detail_scroll().unwrap_or(0),
        anchor: app.detail().anchor(),
        today: app.today(),
        theme: app.chrome().theme(),
        icons: app.chrome().icons(),
        stage_pill: app.chrome().stage_pill(),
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

/// What the header shows of the view, the search, the label filter (its buttons only when
/// the `list` is on screen) and the connection.
fn header_props(app: &App, list: bool) -> HeaderProps<'_> {
    HeaderProps {
        title: app.view_title(app.list().view()),
        git: app.view_is_git(app.list().view()),
        dashboard: list && matches!(app.list().view(), View::Project(_)),
        path: app.view_path(app.list().view()),
        search: app.search_active().then_some(app.search().filter()),
        completed: (app.list().done() != CompletedFilter::Recent)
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

/// What the dashboard shows, while it is open: its project's title and its tabs.
fn dashboard_props(app: &App) -> Option<DashboardProps<'_>> {
    let view = View::Project(app.dashboard().project()?);
    Some(DashboardProps {
        title: app.view_title(view),
        git: app.view_is_git(view),
        path: app.view_path(view),
        tabs: DashboardTab::ALL.map(DashboardTab::title).to_vec(),
        current: app.dashboard().tab().index(),
        theme: app.chrome().theme(),
        icons: app.chrome().icons(),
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
    SidebarView {
        entries: app.views().into_iter().map(entry).collect(),
        current: app.list().view(),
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
        stage_pill: app.chrome().stage_pill(),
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
}

/// What the footer shows: the input or question that is open, a message, or the keys.
fn footer_props(app: &App, beside: bool) -> FooterProps<'_> {
    let add_target = match app.modal() {
        Modal::Input(input) | Modal::AddLabels { input, .. } => app.add_target_name(input),
        _ => None,
    };
    FooterProps {
        modal: app.modal(),
        status: app.chrome().status(),
        slow_write: app.chrome().slow_write(),
        ready: app.session().is_ready(),
        hints: app.hint_context(beside),
        dashboard_hints: app.dashboard().is_open().then(dashboard::hints),
        key_hints: app.chrome().key_hints(),
        add_target,
        theme: app.chrome().theme(),
        icons: app.chrome().icons(),
    }
}
