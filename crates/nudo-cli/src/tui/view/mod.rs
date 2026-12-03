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

use super::app::{App, CompletedFilter, Focus, Modal, View};
use crate::tui::app::frame_map::{FrameMap, Nav};
use crate::tui::shared::anim;
use crate::tui::shared::layout::SIDEBAR_MIN_WIDTH;
use detail::DetailPane;
use footer::{Footer, FooterProps};
use header::{Header, HeaderProps};
use header_filter::FilterProps;
use list::TaskList;
use panel::{PanelProps, nav_button};
use row_layout::{RowContext, TaskSource};
use sidebar::{SidebarEntry, SidebarView};

// The modules the TUI's tests reach into are visible to them; the others are the view's.
pub(in crate::tui) mod detail;
mod detail_comments;
mod detail_deps;
mod detail_fields;
mod detail_labels;
mod detail_links;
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
mod pills;
pub(in crate::tui) mod row_layout;
mod sidebar;
pub(in crate::tui) mod task_row;
mod text_selection;

pub const SIDEBAR_WIDTH: u16 = 28;
const DETAIL_SIDE_MIN_WIDTH: u16 = 80;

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
    let [header_area, body, footer_area] = Layout::vertical([
        Constraint::Length(header.height()),
        Constraint::Min(1),
        Constraint::Length(footer.height()),
    ])
    .areas(screen);
    map.header = header.buttons(header_area);
    header.render(header_area, frame.buffer_mut());

    if panels.sidebar == SidebarAt::Alone {
        // Without room for a column, the sidebar takes the whole width while it has the
        // focus, as the detail does.
        draw_sidebar(app, false, &mut map, body, frame.buffer_mut());
    } else {
        draw_main(app, &panels, &mut map, body, frame.buffer_mut());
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

/// Where the sidebar goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SidebarAt {
    /// Too narrow for its column, it takes the whole width.
    Alone,
    Column,
    Hidden,
}

/// Where the open task goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DetailAt {
    Beside,
    /// Without room for both, it takes the whole width while it has the focus.
    Alone,
    /// None is open, or it leaves the room to the list.
    Hidden,
}

/// Which panels a frame `width` columns wide draws.
struct Panels {
    sidebar: SidebarAt,
    /// There is room for the detail beside the list.
    room_beside: bool,
    detail: DetailAt,
}

impl Panels {
    fn new(app: &App, width: u16) -> Self {
        let sidebar = match () {
            () if width < SIDEBAR_MIN_WIDTH && app.focus() == Focus::Sidebar => SidebarAt::Alone,
            () if app.chrome().sidebar() && width >= SIDEBAR_MIN_WIDTH => SidebarAt::Column,
            () => SidebarAt::Hidden,
        };
        let main = match sidebar {
            SidebarAt::Column => width.saturating_sub(SIDEBAR_WIDTH),
            _ => width,
        };
        let room_beside = main >= DETAIL_SIDE_MIN_WIDTH;
        let detail = match () {
            () if !app.detail_open() => DetailAt::Hidden,
            () if room_beside => DetailAt::Beside,
            () if app.focus() == Focus::Detail => DetailAt::Alone,
            () => DetailAt::Hidden,
        };
        Self {
            sidebar,
            room_beside,
            detail,
        }
    }

    /// Whether the list is on screen.
    fn list(&self) -> bool {
        self.sidebar != SidebarAt::Alone && self.detail != DetailAt::Alone
    }
}

/// The sidebar's column when it shows, and the list and the detail.
fn draw_main(app: &App, panels: &Panels, map: &mut FrameMap, body: Rect, buf: &mut Buffer) {
    let with_sidebar = panels.sidebar == SidebarAt::Column;
    let room_beside = panels.room_beside;
    let beside = panels.detail == DetailAt::Beside;
    let detail_alone = panels.detail == DetailAt::Alone;
    let main = if with_sidebar {
        let [side, main] =
            Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Min(1)]).areas(body);
        draw_sidebar(app, true, map, side, buf);
        main
    } else {
        body
    };
    map.beside = room_beside;
    // Frames tell panels apart, and a lone panel keeps their two columns.
    let framed = with_sidebar || beside;
    // The top row has a button back to the list over a lone detail, or one that shows the
    // sidebar when it is hidden.
    let nav = match () {
        () if detail_alone => Some(Nav::List),
        () if !with_sidebar => Some(Nav::Sidebar),
        () => None,
    };
    let main = if framed {
        main
    } else {
        // A row between the header and the list, like the one above the views, which
        // holds the button.
        let [top, main] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(main);
        if let Some(nav) = nav {
            map.nav = Some((
                nav_button(nav, app.chrome().icons(), top, buf, app.chrome().theme()),
                nav,
            ));
        }
        main
    };
    // Framed, the panel with the button gives its first row to it.
    let panel = |focus, nav: Option<Nav>| PanelProps {
        focused: app.focus() == focus,
        framed,
        nav: nav.filter(|_| framed),
    };
    if beside {
        let [list, detail] =
            Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)])
                .areas(main);
        draw_list(app, map, list, panel(Focus::List, nav), buf);
        draw_detail(app, map, detail, panel(Focus::Detail, None), buf);
    } else if detail_alone {
        draw_detail(app, map, main, panel(Focus::Detail, nav), buf);
    } else {
        draw_list(app, map, main, panel(Focus::List, None), buf);
    }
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
        add_target,
        theme: app.chrome().theme(),
        icons: app.chrome().icons(),
    }
}
