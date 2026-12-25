//! Which panels a frame draws and where: the sidebar's column, and the list and the open
//! tasks as the columns of a row or one of them over the whole width, and the buttons on
//! their edges.

use nudo_core::model::TaskId;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use unicode_width::UnicodeWidthStr;

use super::panel::{PanelProps, fold_button, list_buttons, maximize_button, nav_button, top_line};
use super::{SIDEBAR_WIDTH, draw_detail, draw_list, draw_sidebar};
use crate::tui::app::frame_map::{FrameMap, Maximize, Nav};
use crate::tui::app::{App, Columns, Focus};
use crate::tui::shared::layout::{
    DETAIL_SIDE_MIN_WIDTH, LIST_MIN_WIDTH, SIDEBAR_MIN_WIDTH, detail_fit, detail_widths,
    even_widths, first_column,
};

/// The least width a panel is drawn at; a narrower terminal cuts it at the right edge.
const PANEL_MIN_WIDTH: u16 = SIDEBAR_WIDTH;

/// Draws the panels in `body`. Narrower than a panel, they are drawn at its least width and
/// cut at the right edge, rather than squeezed.
pub(super) fn draw_body(
    app: &App,
    panels: &Panels,
    map: &mut FrameMap,
    body: Rect,
    buf: &mut Buffer,
) {
    map.columns = Columns {
        width: body.width,
        peeked: panels.sidebar == SidebarAt::Column
            && !app.chrome().sidebar()
            && !app.any_maximized(),
        first: (panels.first.checked_sub(1)).and_then(|at| open_panels(app).get(at).copied()),
    };
    if body.width >= PANEL_MIN_WIDTH {
        draw_panels(app, panels, map, body, buf);
        return;
    }
    let wide = Rect {
        width: PANEL_MIN_WIDTH,
        ..body
    };
    let mut off = Buffer::empty(wide);
    draw_panels(app, panels, map, wide, &mut off);
    for y in body.top()..body.bottom() {
        for x in body.left()..body.right() {
            buf[(x, y)] = off[(x, y)].clone();
        }
        // A wide glyph in the last column would spill past the edge.
        if let Some(last) = body.right().checked_sub(1) {
            let cell = &mut buf[(last, y)];
            // An OSC 8 hyperlink's cell holds the escape sequence and its address too, which
            // are no wider on screen than the text they wrap.
            if !cell.symbol().starts_with('\x1b') && cell.symbol().width() > 1 {
                cell.set_symbol(" ");
            }
        }
    }
}

fn draw_panels(app: &App, panels: &Panels, map: &mut FrameMap, area: Rect, buf: &mut Buffer) {
    if panels.sidebar == SidebarAt::Alone {
        // Without room for a column, the sidebar takes the whole width while it has the
        // focus, as the detail does.
        draw_sidebar(app, false, map, area, buf);
    } else {
        draw_main(app, panels, map, area, buf);
    }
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
pub(super) struct Panels {
    sidebar: SidebarAt,
    /// There is room for the detail beside the list.
    pub(super) room_beside: bool,
    detail: DetailAt,
    /// The first column on screen of the row of the list and the details beside it: the
    /// list is 0, so from 1 on it is off screen.
    first: usize,
}

impl Panels {
    pub(super) fn new(app: &App, width: u16) -> Self {
        let maximized = app.detail_maximized();
        let list_maximized = app.list_maximized();
        // With the button down, the columns stay as they were when it was pressed.
        let held = app.held_columns().filter(|held| held.width == width);
        let wanted = app.sidebar_wanted() || held.is_some_and(|held| held.peeked);
        let sidebar = match () {
            () if (list_maximized || maximized) && app.focus() == Focus::Sidebar => {
                if width >= SIDEBAR_MIN_WIDTH {
                    SidebarAt::Column
                } else {
                    SidebarAt::Alone
                }
            }
            () if list_maximized => SidebarAt::Hidden,
            () if maximized => SidebarAt::Hidden,
            () if width < SIDEBAR_MIN_WIDTH && app.focus() == Focus::Sidebar => SidebarAt::Alone,
            () if wanted && width >= SIDEBAR_MIN_WIDTH => SidebarAt::Column,
            () => SidebarAt::Hidden,
        };
        let main = match sidebar {
            SidebarAt::Column => width.saturating_sub(SIDEBAR_WIDTH),
            _ => width,
        };
        // Over the whole screen, the list leaves no room: opening a task goes to it.
        let room_beside = main >= DETAIL_SIDE_MIN_WIDTH && !list_maximized;
        let detail = match () {
            () if !app.detail_open() || list_maximized => DetailAt::Hidden,
            () if maximized => DetailAt::Alone,
            () if room_beside => DetailAt::Beside,
            () if app.focus() == Focus::Detail => DetailAt::Alone,
            () => DetailAt::Hidden,
        };
        let first = match detail {
            DetailAt::Beside => held
                .and_then(|held| held_column(app, held.first))
                .unwrap_or_else(|| first_on_screen(app, main)),
            _ => 0,
        };
        Self {
            sidebar,
            room_beside,
            detail,
            first,
        }
    }

    /// Whether the list is on screen.
    pub(super) fn list(&self) -> bool {
        self.sidebar != SidebarAt::Alone && self.detail != DetailAt::Alone && self.first == 0
    }
}

/// Where the column a press keeps first is now: the list, or the panel of `task` while
/// there is one.
fn held_column(app: &App, task: Option<TaskId>) -> Option<usize> {
    let Some(task) = task else {
        return Some(0);
    };
    let at = open_panels(app).iter().position(|id| *id == task)?;
    Some(at + 1)
}

/// The first column of the row on screen, with `main` columns for it. The sidebar's keys
/// count as the list's.
fn first_on_screen(app: &App, main: u16) -> usize {
    let ids = open_panels(app);
    let focused = match app.focus() {
        Focus::Detail => (ids.iter())
            .position(|id| app.detail().task() == Some(*id))
            .map_or(0, |at| at + 1),
        _ => 0,
    };
    first_column(focused, ids.len() + 1, detail_fit(main) + 1)
}

/// The sidebar's column when it shows, and the list and the detail.
fn draw_main(app: &App, panels: &Panels, map: &mut FrameMap, body: Rect, buf: &mut Buffer) {
    let with_sidebar = panels.sidebar == SidebarAt::Column;
    let room_beside = panels.room_beside;
    let beside = panels.detail == DetailAt::Beside;
    let detail_alone = panels.detail == DetailAt::Alone;
    // Frames tell panels apart, and a lone panel keeps their two columns.
    let framed = with_sidebar || beside;
    // The panels leave a row under the header, so the buttons on their top edge do not
    // touch it.
    let body = Rect {
        y: body.y.saturating_add(1).min(body.bottom()),
        height: body.height.saturating_sub(1),
        ..body
    };
    let main = if with_sidebar {
        let [side, main] =
            Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Min(1)]).areas(body);
        draw_sidebar(app, true, map, side, buf);
        // The button that hides it, or keeps it while the keys alone show it, crosses its
        // top edge, as the ones on the list's. Over a full screen it closes the drawer.
        map.fold = Some(fold_button(
            app.chrome().sidebar() || app.any_maximized(),
            app.chrome().icons(),
            side,
            buf,
            app.chrome().theme(),
        ));
        main
    } else {
        body
    };
    map.beside = room_beside;
    // There is a button back to the list when it is off screen, over a lone detail or on
    // the first of several, or one that shows the sidebar when it is hidden.
    let nav = match () {
        () if detail_alone || panels.first > 0 => Some(Nav::List),
        () if !with_sidebar => Some(Nav::Sidebar),
        () => None,
    };
    let (top, main) = if framed {
        (None, main)
    } else {
        // A row between the header and the list, like the one above the views, which
        // holds the button.
        let [top, main] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(main);
        top_line(top, buf, app.chrome().theme());
        if let Some(nav) = nav {
            map.nav = Some((
                nav_button(nav, app.chrome().icons(), top, buf, app.chrome().theme()),
                nav,
            ));
        }
        (Some(top), main)
    };
    let row = top.unwrap_or(main);
    draw_list_and_detail(app, panels, map, main, row, (framed, nav), buf);
    if panels.list() {
        let edge = Rect {
            width: match panels.detail {
                DetailAt::Beside => {
                    let (shown, width) = detail_widths(main.width, open_panels(app).len());
                    let details = u16::try_from(shown).unwrap_or(0).saturating_mul(width);
                    main.width.saturating_sub(details)
                }
                _ => main.width,
            },
            ..row
        };
        let buttons = list_buttons(
            app.chrome().icons(),
            app.chrome().key_hints(),
            app.list().factory_available().then(|| app.list().factory()),
            edge,
            buf,
            app.chrome().theme(),
        );
        map.header.extend(buttons);
    }
}

/// The list and the open tasks in `main`, the columns of a row or one of them alone,
/// `framed` with `nav` on the edge of the first one, and the buttons that put them over the
/// whole screen; `row` holds the one that brings a lone panel back.
fn draw_list_and_detail(
    app: &App,
    panels: &Panels,
    map: &mut FrameMap,
    main: Rect,
    row: Rect,
    (framed, nav): (bool, Option<Nav>),
    buf: &mut Buffer,
) {
    // Framed, the button crosses the panel's top edge.
    let panel = |focus, nav: Option<Nav>| PanelProps {
        focused: app.focus() == focus,
        framed,
        nav: nav.filter(|_| framed),
    };
    match panels.detail {
        DetailAt::Beside => {
            let ids = open_panels(app);
            let constraints: Vec<Constraint> = if panels.list() {
                let (shown, width) = detail_widths(main.width, ids.len());
                std::iter::once(Constraint::Min(LIST_MIN_WIDTH))
                    .chain(std::iter::repeat_n(Constraint::Length(width), shown))
                    .collect()
            } else {
                let count = u16::try_from(detail_fit(main.width) + 1).unwrap_or(u16::MAX);
                even_widths(main.width, count)
                    .map(Constraint::Length)
                    .collect()
            };
            let areas = Layout::horizontal(constraints).split(main);
            let mut areas = areas.iter().copied();
            // The button on the edge is the first column's.
            let mut nav = nav;
            if panels.list()
                && let Some(area) = areas.next()
            {
                draw_list(app, map, area, panel(Focus::List, nav.take()), buf);
                maximize(app, map, buf, (false, area, Maximize::List));
            }
            let first = panels.first.saturating_sub(1);
            for (&id, area) in ids.iter().skip(first).zip(areas) {
                let mut props = panel(Focus::Detail, nav.take());
                props.focused &= app.detail().task() == Some(id);
                draw_detail(app, map, area, props, id, buf);
                maximize(app, map, buf, (false, area, Maximize::Detail(id)));
            }
        }
        DetailAt::Alone => {
            draw_open(app, map, main, panel(Focus::Detail, nav), buf);
            // Only one asked for with `z` goes back: a narrow terminal has no room beside.
            if app.detail_maximized()
                && let Some(task) = app.detail().task()
            {
                maximize(app, map, buf, (true, row, Maximize::Detail(task)));
            }
        }
        DetailAt::Hidden => {
            draw_list(app, map, main, panel(Focus::List, None), buf);
            if app.list_maximized() {
                maximize(app, map, buf, (true, row, Maximize::List));
            }
        }
    }
}

/// The open task in `area`, if there is one.
fn draw_open(app: &App, map: &mut FrameMap, area: Rect, panel: PanelProps, buf: &mut Buffer) {
    if let Some(task) = app.detail().task() {
        draw_detail(app, map, area, panel, task, buf);
    }
}

/// The tasks of the panels that are there, left to right.
fn open_panels(app: &App) -> Vec<TaskId> {
    app.detail()
        .path()
        .filter(|id| app.task(*id).is_some())
        .collect()
}

/// Draws the button of the panel `target` at the right of `area`'s top row: it puts the
/// panel over the whole screen, or back when `maximized`.
fn maximize(
    app: &App,
    map: &mut FrameMap,
    buf: &mut Buffer,
    (maximized, area, target): (bool, Rect, Maximize),
) {
    let (icons, theme) = (app.chrome().icons(), app.chrome().theme());
    map.maximize
        .push((maximize_button(maximized, icons, area, buf, theme), target));
}
