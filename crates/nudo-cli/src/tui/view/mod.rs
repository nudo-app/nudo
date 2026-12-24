//! Drawing. Wide terminals get a sidebar of views; narrow ones (e.g. a side panel in
//! herdr or tmux) one panel at a time: the list, or the sidebar or the open task over the
//! whole width while it has the focus.
//!
//! Each panel is a widget in a module of its own, built from props that hold only what it
//! shows, never `&App`: the header, the sidebar, the list, the detail and the footer. This
//! module is the only one that reads `&App`: it lays the panels out, builds their props
//! from the state, and puts what they drew together into the [`FrameMap`].

use std::borrow::Cow;
use std::time::Instant;

use nudo_core::model::{ProjectId, StageDef, StageId, Task, TaskId};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::widgets::Widget;

use super::app::{
    App, CompletedFilter, DashboardScope, DashboardTab, Focus, InputKind, Modal, View,
};
use crate::tui::app::frame_map::FrameMap;
use crate::tui::shared::anim;
use crate::tui::shared::settings::Setting;
use dashboard::{Dashboard, DashboardProps};
use detail::DetailPane;
use dim::{dim_around, dim_behind, dim_behind_except};
use footer::{Footer, FooterProps};
use header::{Header, HeaderProps};
use header_filter::FilterProps;
use list::{Narrowed, TaskList};
use panel::PanelProps;
use panels::Panels;
use row_layout::{RowContext, TaskSource};
use sidebar::{SidebarEntry, SidebarSearchProps, SidebarView};

// The modules the TUI's tests reach into are visible to them; the others are the view's.
mod add_row;
mod dashboard;
pub(in crate::tui) mod detail;
mod detail_comments;
mod detail_deps;
mod detail_fields;
mod detail_labels;
mod detail_laid;
mod detail_links;
mod detail_margin;
mod detail_paint;
mod detail_question;
mod detail_remotes;
mod detail_section;
mod detail_subtasks;
mod detail_table;
mod dim;
mod footer;
mod footer_chips;
mod header;
mod header_filter;
pub(in crate::tui) mod hints;
pub(in crate::tui) mod hyperlink;
pub(in crate::tui) mod icons;
mod list;
mod list_gaps;
mod list_scroll;
mod logo;
pub(in crate::tui) mod markdown;
mod markdown_cache;
mod markdown_code;
mod markdown_table;
mod marked;
pub(in crate::tui) mod panel;
mod panels;
mod pills;
mod popup;
mod project_title;
pub(in crate::tui) mod row_layout;
mod row_pills;
mod search_field;
mod section_row;
pub(in crate::tui) mod sidebar;
pub(in crate::tui) mod task_row;
mod task_tree;
pub(in crate::tui) mod terminal_app;
mod text_selection;
mod update_notice;

pub use crate::tui::shared::layout::SIDEBAR_WIDTH;

/// `area` without its first row when `top_margin` asks for it and there is room for more. The row left is `Reset`, so the theme's background is painted on it.
fn below_the_top_margin(area: Rect, top_margin: bool) -> Rect {
    if !top_margin || area.height < 2 {
        return area;
    }
    Rect {
        y: area.y + 1,
        height: area.height - 1,
        ..area
    }
}

/// Draws `app`, which it only reads, and returns what it drew: where each panel is and how
/// far each one is scrolled, for `App::drawn` to take in.
pub fn draw(frame: &mut Frame, app: &App) -> FrameMap {
    // Only what this frame draws can be clicked; the offsets start where the state has them.
    let mut map = FrameMap::new(app.scroll());
    let screen = below_the_top_margin(frame.area(), app.chrome().top_margin());
    let panels = Panels::new(app, screen.width);
    let header = Header::new(&header_props(app, panels.list()), screen.width);
    let props = footer_props(app);
    let mut footer = Footer::new(&props, screen.width, footer::max_rows(screen.height));
    map.input = footer.input();
    // The footer sits on a band of its own color, which starts half a row above it and fills
    // the screen's last row, to set it off the panels.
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
        map.factory_rows = dashboard.factory_rows(main);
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
        if let Some(at) = map.text_cursor {
            frame.set_cursor_position(at);
        }
    }

    footer.draft_keys(&props, &map.add_chips);
    if let Some((column, row)) = footer.cursor() {
        let x = (footer_area.x + column).min(footer_area.right().saturating_sub(1));
        frame.set_cursor_position((x, footer_area.y + row));
    }
    map.input_area = map.input_area.or_else(|| footer.input_area(footer_area));
    footer::paint_band(
        frame.buffer_mut(),
        band_area,
        footer_area,
        app.chrome().theme(),
    );
    let theme = app.chrome().theme();
    // A question or an input in the footer holds every key as a popup does: what is above
    // it darkens. The search is typed where it narrows the list, which stays in sight, and
    // so is the draft of a new task.
    if app.modal().dims_main() {
        dim_behind(frame.buffer_mut(), main, theme);
    }
    if app.modal().dims_around_draft() {
        dim_around(frame.buffer_mut(), main, map.draft_area, theme);
    }
    footer.render(footer_area, frame.buffer_mut());
    // A popup darkens what is behind it, which it holds the keys of.
    if app.modal().dims_behind() {
        // The notice that the versions dialog copied its command stays at full strength:
        // the dialog is where the user is looking, and it has no room for it.
        let notice = (matches!(app.modal(), Modal::Versions(_)) && copied_notice(app))
            .then_some(footer_area);
        dim_behind_except(frame.buffer_mut(), screen, notice, theme);
    }
    popup::draw_popup(frame, app, screen, preview, &mut map);
    map
}

/// Whether the footer says that the versions dialog copied something.
fn copied_notice(app: &App) -> bool {
    app.chrome().status().is_some_and(|status| {
        !status.error
            && [fl!("tui-versions-copied"), fl!("tui-versions-copied-part")].contains(&status.text)
    })
}

/// The sidebar in `area`, `framed` beside the list, and where it drew its views and its
/// scrollbar.
fn draw_sidebar(app: &App, framed: bool, map: &mut FrameMap, area: Rect, buf: &mut Buffer) {
    let drawn = sidebar(app, framed).render(area, buf, &mut map.scroll);
    map.sidebar = Some(drawn.views);
    map.text_cursor = drawn.caret;
    map.scrollbars.extend(drawn.scrollbar);
}

/// What an empty project says to a user with no open task anywhere: what a project is and
/// how to start, in the inbox; and what the project is, in any other. Nothing in the global
/// views, which no project owns.
fn welcome(app: &App) -> Option<String> {
    let View::Project(id) = app.list().view() else {
        return None;
    };
    if app.has_open_task() {
        return None;
    }
    Some(if app.view_is_inbox(View::Project(id)) {
        if app.session().following() {
            fl!("tui-welcome-inbox-follow")
        } else {
            fl!("tui-welcome-inbox")
        }
    } else {
        fl!(
            "tui-welcome-project",
            name = app.project_name(id).into_owned()
        )
    })
}

/// The list in `area`, and where it drew its rows, its button and its scrollbar.
fn draw_list(app: &App, map: &mut FrameMap, area: Rect, panel: PanelProps, buf: &mut Buffer) {
    let draft = app.list_draft();
    let narrowed_by = match (app.search_active(), app.list().factory()) {
        (true, _) => Narrowed::Search,
        (false, true) => Narrowed::Factory,
        (false, false) => Narrowed::Nothing,
    };
    let list = TaskList {
        load: app.session().load_state(),
        rows: app.rows(),
        context: row_context(app),
        selected: app.list().selected(),
        show_selection: app.has_selection() && draft.is_none(),
        narrowed_by,
        welcome: (narrowed_by == Narrowed::Nothing)
            .then(|| welcome(app))
            .flatten(),
        free: app.scroll().list_free,
        selection: app.list_selection(),
        draft,
        panel,
    };
    let drawn = list.render(area, buf, &mut map.scroll.list);
    map.list = Some(drawn.drawn);
    map.scrollbars.extend(drawn.scrollbar);
    map.take_draft(drawn.draft);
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
    let draft = app.subtask_draft();
    let detail = DetailPane {
        task,
        stages: app.data().stage_defs(task.project_id),
        project: app.project_name(task.project_id),
        parent: task.parent_id.and_then(|id| app.task(id)),
        subtask_counts: (all.iter().filter(|t| !t.is_completed()).count(), all.len()),
        subtasks: all,
        draft,
        highlighted: app.detail().item().filter(|_| draft.is_none()),
        marked: app.marked().to_vec(),
        picked: app.detail().picked(),
        refs: app.open_task_refs(task),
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
    map.detail = Some(drawn.drawn);
    map.take_draft(drawn.draft);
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
        // Every view has a dashboard: its project's, or every project's.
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
        live: app.chrome().live().clone(),
        server_is_local: app.chrome().server_is_local(),
        server_label: app.chrome().server_label(),
        server_api: app.chrome().server_api(),
        update: app.update_notice(),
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
        labels: (app.dashboard().tab() == DashboardTab::Labels)
            .then(|| dashboard::labels_body(app)),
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
/// project, which has none unless it is shared (then a mark, with icons or without).
fn view_icon(app: &App, view: View) -> String {
    let icon = match view {
        // Without icons a shared project is still marked: it is the one thing that tells it.
        View::Project(_) if !app.chrome().icons() && app.view_is_shared(view) => {
            return "⇄ ".to_string();
        }
        _ if !app.chrome().icons() => return String::new(),
        View::Today => icons::TODAY,
        View::Upcoming => icons::UPCOMING,
        View::All => icons::ALL,
        View::Project(_) if app.view_is_inbox(view) => icons::INBOX,
        View::Project(_) if app.view_is_shared(view) => icons::SHARED,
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

    fn is_marked(&self, id: TaskId) -> bool {
        Self::is_marked(self, id)
    }

    fn stage_def(&self, project: ProjectId, stage: StageId) -> Option<&StageDef> {
        self.data().stage_def(project, stage)
    }
}

/// What the footer shows: the input or question that is open, a message, or the keys.
fn footer_props(app: &App) -> FooterProps<'_> {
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
        marked: app.marked().len(),
        theme: app.chrome().theme(),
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
