//! Clicks, drags and the wheel, against the panels as the last frame drew them
//! ([`App::frame_map`]). [`mouse`] sends each kind of event to a function of its own: the
//! wheel scrolls the panel under the pointer and never moves the selection, the highlight
//! or the focus, a press of the left button acts on the panel under it (a row of
//! the list or a subtask of the open task: one click selects it, a double click opens it; a
//! comment or a subtask of the open task: it highlights it, and a press anywhere else but a
//! scrollbar takes the highlight off it, except a press on a link to a task, which keeps a
//! subtask's until the release; the button of its comments: it opens the input of a new one;
//! the `⏶`/`⏷` marker of a task with subtasks: one click folds or unfolds them; a section's
//! header: one click folds or unfolds the section; a label's
//! pill in the open task: it takes the label off; a button of the header: it opens the
//! label filter or clears it), and dragging over the
//! open task selects its text, or a double click a word of it, which letting go copies.
//! Letting go of the button where it was pressed, without dragging, on the short id of
//! another task in the open task's text follows that link; on a web, mail or file link,
//! with no modifier held, it opens it with the system's opener (ADR 0033).
//!
//! A press on a scrollbar's track holds it, and dragging scrolls its panel to where the
//! thumb is, as the wheel does: it moves neither the selection nor the highlight, but the
//! focus goes to its panel. On the thumb, it holds it where it was pressed; off it, the thumb
//! jumps there first, centred under the pointer. Letting go, a pointer move without the
//! button, another press, something opening over the panels or the scrollbar going away
//! lets go of it.
//!
//! With the new-task input open the mouse is captured only for the rows of date and label
//! buttons below it ([`add_row`]): a left click on one writes its date or
//! toggles its label, and nothing else acts.

use std::time::Instant;

use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

use super::{Selected, list, modal, mouse_list};
use crate::tui::app::frame_map::{FrameMap, HeaderButton, Nav, PanelMap, PanelScroll, ScrollPanel};
use crate::tui::app::select::{DetailLines, LinkTo, ListText, Point, Selection, TextPanel};
use crate::tui::app::{
    App, ClickTarget, DashboardTab, DetailItem, Focus, Modal, Row, Subtasks, View,
};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::keymap::Action;

/// A left press: where it landed on screen, when, and the click before it, which a second
/// one may be the double of.
#[derive(Clone, Copy)]
struct Click {
    at: Position,
    now: Instant,
    last: Option<(Instant, ClickTarget)>,
}

/// What a click on a header button does: the buttons with a key do what the key does.
fn header_action(button: HeaderButton) -> Option<Action> {
    match button {
        HeaderButton::Dashboard => Some(Action::Dashboard),
        HeaderButton::FilterLabels => Some(Action::FilterLabels),
        HeaderButton::Search => Some(Action::Search),
        HeaderButton::Factory => Some(Action::ToggleFactory),
        HeaderButton::CycleDone => Some(Action::CycleDone),
        HeaderButton::Versions => Some(Action::Versions),
        HeaderButton::ClearLabels
        | HeaderButton::ClearSearch
        | HeaderButton::ResetDone
        | HeaderButton::RemoveLabel(_) => None,
    }
}

/// A click on a header button. None of the keys' actions needs the selection.
fn header_click(app: &mut App, button: HeaderButton) -> Option<Effect> {
    if let Some(action) = header_action(button) {
        let nothing = Selected {
            row: None,
            task: None,
        };
        return list::key(app, action, nothing);
    }
    match button {
        HeaderButton::ClearLabels => {
            app.clear_label_filter();
        }
        HeaderButton::ClearSearch => app.set_filter(String::new()),
        HeaderButton::ResetDone => app.reset_done(),
        HeaderButton::RemoveLabel(i) => app.remove_from_label_filter(i),
        _ => {}
    }
    None
}

/// A click, a drag or the wheel. `now` is when it came, to tell a double click.
pub(super) fn mouse(app: &mut App, event: MouseEvent, now: Instant) -> Option<Effect> {
    let at = Position::new(event.column, event.row);
    // A copy: the handlers change the app while they read it. The text in it is shared.
    let map = app.frame_map().clone();
    match event.kind {
        MouseEventKind::ScrollDown => wheel(app, &map, at, true),
        MouseEventKind::ScrollUp => wheel(app, &map, at, false),
        MouseEventKind::Down(MouseButton::Left) => press(app, &map, at, now, event.modifiers),
        MouseEventKind::Drag(MouseButton::Left) => drag(app, &map, at),
        MouseEventKind::Up(MouseButton::Left) if app.dragging().is_some() => {
            app.end_drag();
            None
        }
        MouseEventKind::Up(MouseButton::Left) => release(app, &map, at, event.modifiers),
        MouseEventKind::Moved => {
            app.end_drag();
            None
        }
        _ => None,
    }
}

/// With the dashboard open and nothing over it, a press of the left button on the « before
/// its title closes it, as `esc` does, and one on a tab, or on the `‹` or `›` beside them,
/// shows that tab, which reloads when it is Stats with nothing to show yet. A press on a row
/// of the Factory tab selects its stage, and a double one renames it. Anything else is
/// ignored.
pub(super) fn dashboard(app: &mut App, event: MouseEvent, now: Instant) -> Option<Effect> {
    if *app.modal() != Modal::None || event.kind != MouseEventKind::Down(MouseButton::Left) {
        return None;
    }
    let at = Position::new(event.column, event.row);
    if (app.frame_map().dashboard_close).is_some_and(|area| area.contains(at)) {
        app.close_dashboard();
        return None;
    }
    let tab = (app.frame_map().dashboard_tabs.iter())
        .find(|(area, _)| area.contains(at))
        .and_then(|&(_, tab)| app.dashboard().tabs().get(tab).copied());
    let Some(tab) = tab else {
        if app.dashboard().tab() == DashboardTab::Factory {
            super::dashboard::factory::press(app, at, now);
        }
        return None;
    };
    app.set_dashboard_tab(tab);
    app.dashboard_needs_reload().then_some(Effect::Reload)
}

/// A press of the left button on a button of the row below the new-task input applies it, as
/// `space` does, and leaves the focus where it was. Anything else is ignored: a click
/// outside the buttons, a drag, a scrollbar or the wheel neither selects what is behind the
/// input nor closes it.
pub(super) fn add_row(app: &mut App, event: MouseEvent) {
    if event.kind != MouseEventKind::Down(MouseButton::Left) {
        return;
    }
    let at = Position::new(event.column, event.row);
    let chip = (app.frame_map().add_chips.iter())
        .find(|(area, _)| area.contains(at))
        .map(|(_, chip)| chip.clone());
    if let Some(chip) = chip {
        modal::click_chip(app, &chip);
    }
}

/// A press on the text of the input in the footer moves its cursor there, and the focus
/// back to the text from a button. Whether it was on the text. Not under the labels popup,
/// which a press outside closes.
pub(super) fn input_text(app: &mut App, event: MouseEvent) -> bool {
    if event.kind != MouseEventKind::Down(MouseButton::Left) {
        return false;
    }
    let at = Position::new(event.column, event.row);
    let Some(area) = app.frame_map().input_area.filter(|a| a.contains(at)) else {
        return false;
    };
    let (row, column) = (at.y - area.y, (at.x - area.x).saturating_sub(1));
    let mut modal = app.take_modal();
    let clicked = match &mut modal {
        Modal::Input(input) => {
            input.field.click(usize::from(row), usize::from(column));
            input.focus_chip(None);
            true
        }
        _ => false,
    };
    app.open(modal);
    clicked
}

/// Whether the event is on the row of the sidebar's search, which is typing in it: the row
/// above the lines of the last frame.
pub(super) fn on_sidebar_field(app: &App, event: MouseEvent) -> bool {
    let at = Position::new(event.column, event.row);
    matches!(app.modal(), Modal::SidebarSearch(_))
        && app.frame_map().sidebar.as_ref().is_some_and(|sidebar| {
            let inner = sidebar.inner;
            inner.y > 0 && Rect::new(inner.x, inner.y - 1, inner.width, 1).contains(at)
        })
}

/// The panel under the pointer.
enum Under<'a> {
    Sidebar(&'a PanelMap<View>),
    List(&'a PanelMap<usize>),
    Detail,
}

/// The panel at `at` in the last frame, if any.
fn under(map: &FrameMap, at: Position) -> Option<Under<'_>> {
    if let Some(sidebar) = map.sidebar.as_ref().filter(|s| s.area.contains(at)) {
        Some(Under::Sidebar(sidebar))
    } else if let Some(list) = map.list.as_ref().filter(|l| l.rows.area.contains(at)) {
        Some(Under::List(&list.rows))
    } else {
        map.detail
            .as_ref()
            .is_some_and(|d| d.area.contains(at))
            .then_some(Under::Detail)
    }
}

/// Lines one notch of the wheel scrolls, in every panel.
const WHEEL_LINES: isize = 3;

/// The wheel scrolls the panel under the pointer by [`WHEEL_LINES`]: the sidebar, leaving
/// the view as it is; the list, leaving the selection where it is, which may ask for the
/// next page of completed tasks; or the open task, leaving its highlight where it is.
fn wheel(app: &mut App, map: &FrameMap, at: Position, down: bool) -> Option<Effect> {
    let delta = if down { WHEEL_LINES } else { -WHEEL_LINES };
    match under(map, at)? {
        Under::Sidebar(_) => app.scroll_sidebar(delta),
        Under::List(_) => {
            app.scroll_list(delta);
            return super::load_more_near_the_end(app);
        }
        Under::Detail => {
            let line = app.detail_scroll()?;
            app.set_detail_scroll(line.saturating_add_signed(delta));
        }
    }
    None
}

/// A press of the left button ends the text selected in the detail, the footer message and
/// the drag of a scrollbar, and acts on the scrollbar, the button or the panel under it.
/// Off a scrollbar, it takes the highlight off a comment or subtask it is not on.
fn press(
    app: &mut App,
    map: &FrameMap,
    at: Position,
    now: Instant,
    modifiers: KeyModifiers,
) -> Option<Effect> {
    app.end_drag();
    app.clear_text_selection();
    // Only a click on a row of the list, a subtask or the open task's text keeps it
    // (`press_list`, `press_detail`).
    let click = Click {
        at,
        now,
        last: app.take_click(),
    };
    app.dismiss();
    if let Some(bar) = map.scrollbar_at(at) {
        return press_track(app, bar, at.y);
    }
    let_go_of_the_highlight(app, map, at);
    if let Some(&(_, panel)) = map.maximize.iter().find(|(area, _)| area.contains(at)) {
        app.maximize(panel);
        return None;
    }
    if map.fold.is_some_and(|area| area.contains(at)) {
        app.toggle_sidebar();
        return None;
    }
    if let Some((_, nav)) = map.nav.filter(|(area, _)| area.contains(at)) {
        press_nav(app, nav);
        return None;
    }
    if let Some((_, button)) = map.header.iter().find(|(area, _)| area.contains(at)) {
        return header_click(app, *button);
    }
    match under(map, at)? {
        Under::Sidebar(sidebar) => press_sidebar(app, sidebar, at),
        Under::List(list) => {
            if !modifiers.is_empty() && mouse_list::extend_range(app, list, at) {
                return None;
            }
            press_list(app, map, list, click);
            mouse_list::anchor_in_list(app, map, at);
            None
        }
        Under::Detail => remove_label(app, map, at).or_else(|| press_detail(app, map, click)),
    }
}

/// A press anywhere but on the highlighted comment, dependency or subtask of the open task
/// takes the highlight off it; one on another comment or subtask then highlights that.
fn let_go_of_the_highlight(app: &mut App, map: &FrameMap, at: Position) {
    let under = (map.detail_items()).and_then(|items| items.line_at(at));
    match app.detail().item() {
        Some(
            item @ (DetailItem::Comment(_)
            | DetailItem::Dependency { .. }
            | DetailItem::CommentButton),
        ) if under != Some(item) => {
            app.highlight_item(None);
        }
        // A press on a task link keeps the subtask until the release: if it follows the
        // link, going back highlights the subtask again; if not, `release` lets go of it.
        Some(item @ DetailItem::Subtask(_))
            if under != Some(item) && !on_task_link(app, map, at) =>
        {
            app.highlight_subtask(None);
        }
        _ => {}
    }
}

/// Whether `at` is on a link to a task in the open task's text.
fn on_task_link(app: &App, map: &FrameMap, at: Position) -> bool {
    map.detail_text()
        .and_then(|text| Some((text, text_point(app, text, at)?)))
        .is_some_and(|(text, point)| matches!(text.link_at(point), Some(LinkTo::Task(_))))
}

/// Takes the highlight off a subtask of the open task, if one has it.
fn let_go_of_the_subtask(app: &mut App) {
    if matches!(app.detail().item(), Some(DetailItem::Subtask(_))) {
        app.highlight_subtask(None);
    }
}

/// A click on a label's pill in the open task takes that label off it, which `u` puts
/// back. As any click on the open task, it moves the focus there.
fn remove_label(app: &mut App, map: &FrameMap, at: Position) -> Option<Effect> {
    let (_, name) = (map.detail.as_ref()?.labels)
        .iter()
        .find(|(area, _)| area.contains(at))?;
    let id = app.detail().task()?;
    app.enter_open_detail();
    Some(Effect::set_labels(app, id, Vec::new(), vec![name.clone()]))
}

/// The button at the top shows the sidebar, as `b` does, or goes back to the list.
fn press_nav(app: &mut App, nav: Nav) {
    match nav {
        Nav::Sidebar => app.toggle_sidebar(),
        // Over the whole screen, back goes where ← would, and stays over the whole screen:
        // to the parent the open task was reached from, or to the list.
        // From the sidebar's drawer, the keys go back to the task first, keeping where it
        // was reached from, so they land where the button leads.
        Nav::List if app.detail_maximized() => {
            app.set_focus(Focus::Detail);
            match app.detail().task() {
                Some(open) => super::detail::back(app, open),
                None => app.maximize(Focus::List),
            }
        }
        Nav::List => app.set_focus(Focus::List),
    }
}

/// A click in the sidebar moves the focus there, and on a view switches to it.
fn press_sidebar(app: &mut App, sidebar: &PanelMap<View>, at: Position) -> Option<Effect> {
    app.set_focus(Focus::Sidebar);
    let view = sidebar.line_at(at)?;
    // Over the whole width, choosing a view goes back to its tasks; the current one too,
    // so that a click always leads out.
    if !app.chrome().sidebar_fits() {
        app.set_focus(Focus::List);
    }
    if view == app.list().view() {
        return None;
    }
    let changed = app.set_view(view);
    app.view_changed(changed)
}

/// A click on a row of the list at `now`, `last` being the click before it, selects the
/// row and leaves the list where it is: the row is in sight already, and a double click
/// must find it under the pointer again. A task also opens beside the list, when there is room for both. A click on the
/// marker of a task with subtasks selects it and folds or unfolds them instead, and is
/// not remembered, so that a second one folds them back rather than opening the task.
fn press_list(app: &mut App, map: &FrameMap, list: &PanelMap<usize>, click: Click) {
    let Click { at, now, last } = click;
    let beside = map.beside;
    app.set_focus(Focus::List);
    let Some(i) = list.line_at(at).filter(|i| *i < app.rows().len()) else {
        return;
    };
    app.select_row(i);
    app.leave_list_scrolled();
    if let Some(id) = marker_at(app, map, at, i) {
        app.toggle_subtasks(id);
        return;
    }
    let target = ClickTarget::Row(app.rows()[i].id());
    let double = App::is_double_click(target, now, last);
    match app.rows()[i] {
        // A click on a header folds or unfolds its section, as `space` does.
        Row::Section { key, .. } => {
            app.toggle_section(key);
            return;
        }
        // Over the whole screen, a double click opens the task over the whole screen too.
        Row::Task { .. } if double && app.list_maximized() => {
            app.open_detail();
            app.maximize(Focus::Detail);
            return;
        }
        Row::Task { .. } if beside => app.open_detail(),
        // Without room for both, the detail takes the list's place, so one click only
        // selects and a double click opens. A third click starts over.
        Row::Task { .. } if double => {
            app.focus_detail();
            return;
        }
        Row::Task { .. } => {}
    }
    app.remember_click(target, now);
}

/// Columns of the list, from its right edge, that a click on a task's fold marker may land
/// on: the marker, with one on each side of it.
const MARKER_COLUMNS: u16 = 3;

/// The task whose fold marker is at `at`, on row `i` of the list: one with subtasks in the
/// list, clicked within [`MARKER_COLUMNS`] of the first line of its row.
fn marker_at(
    app: &App,
    map: &FrameMap,
    at: Position,
    i: usize,
) -> Option<nudo_core::model::TaskId> {
    let Row::Task {
        id,
        subtasks: Subtasks::Shown | Subtasks::Folded,
        ..
    } = app.rows()[i]
    else {
        return None;
    };
    // The gap above a task belongs to it, so the first line is where its title starts.
    let on_marker = |t: &&ListText| {
        let inner = t.text.inner;
        t.text.task == id
            && t.top == 0
            && inner.y == at.y
            && inner.right().saturating_sub(at.x) <= MARKER_COLUMNS
    };
    map.list_text().iter().any(|t| on_marker(&t)).then_some(id)
}

/// A click on the open task at `now`, `last` being the click before it, moves the focus
/// there. On a subtask it highlights it, as `↑`/`↓` do, and a double click opens it, as
/// `→` does; a third click starts over. On a comment it highlights it, and on a button of
/// the comments it does what the button says (`press_button`), without starting a text
/// selection. On its text, a click that opens nothing marks where a drag would start
/// selecting, and a double click selects the word under it.
fn press_detail(app: &mut App, map: &FrameMap, click: Click) -> Option<Effect> {
    let Click { at, now, last } = click;
    let task = app.detail().task()?;
    app.enter_open_detail();
    let buttons = map.detail.as_ref().map_or(&[][..], |d| &d.buttons);
    if let Some((_, button)) = buttons.iter().find(|(area, _)| area.contains(at)) {
        return super::detail::press_button(app, task, *button);
    }
    let item = map.detail_items().and_then(|s| s.line_at(at));
    if let Some(item @ (DetailItem::Comment(_) | DetailItem::Dependency { .. })) = item {
        app.highlight_clicked(item);
    }
    let subtask = match item {
        Some(DetailItem::Subtask(id)) => Some(id),
        _ => None,
    };
    if let Some(id) = subtask {
        app.highlight_subtask(Some(id));
        let target = ClickTarget::Subtask(id);
        if App::is_double_click(target, now, last) {
            super::detail::open_highlighted_subtask(app);
            return None;
        }
        app.remember_click(target, now);
    }
    let text = map.detail_text();
    let text = text.filter(|text| text.inner.contains(at))?;
    let point = detail_point(app, text, at)?;
    if subtask.is_some() {
        // The subtask's click stays the one remembered.
        select_from(app, text, (point, point), false);
    } else {
        press_text(app, text, point, click);
    }
    None
}

/// A press at `point` of the open task's text (`at` on screen), at `now` with `last` the
/// click before it, marks where a drag would start selecting. A double click selects the
/// word there instead, as a drag over it would, so that letting go copies it; a third
/// click starts over.
fn press_text(app: &mut App, text: &DetailLines, point: Point, click: Click) {
    let Click { at, now, last } = click;
    let target = ClickTarget::Text {
        task: text.task,
        at: point,
    };
    // Below the last row, `point` stands for it, but the click is on no text.
    let on_text = app
        .detail_scroll()
        .is_some_and(|scroll| scroll + usize::from(at.y - text.inner.y) == point.row);
    let word = (on_text && App::is_double_click(target, now, last))
        .then(|| text.text().word_at(point))
        .flatten();
    match word {
        Some(range) => select_from(app, text, range, true),
        None => {
            select_from(app, text, (point, point), false);
            app.remember_click(target, now);
        }
    }
}

/// Starts a selection of the open task's text from `anchor` to `head` with the button
/// down; `dragged` when it already covers them.
fn select_from(app: &mut App, text: &DetailLines, (anchor, head): (Point, Point), dragged: bool) {
    app.select_text(Selection {
        panel: TextPanel::Detail,
        task: text.task,
        width: text.inner.width,
        anchor,
        head,
        dragged,
        held: true,
    });
}

/// With the help open, a press on the track of its scrollbar holds it, a drag moves it and
/// letting go releases it. Says whether the event was one of those; anything else
/// is the popup's, which lets go of a scrollbar held.
pub(super) fn popup_bar(app: &mut App, event: MouseEvent) -> bool {
    let at = Position::new(event.column, event.row);
    let held = app.dragging().filter(|h| h.panel == ScrollPanel::Popup);
    match (event.kind, held) {
        (MouseEventKind::Down(MouseButton::Left), _) => {
            let Some(bar) = app.frame_map().scrollbar(ScrollPanel::Popup) else {
                return false;
            };
            if !bar.track.contains(at) {
                return false;
            }
            press_track(app, bar, at.y);
            true
        }
        (MouseEventKind::Drag(MouseButton::Left), Some(held)) => {
            if let Some(bar) = app.frame_map().scrollbar(ScrollPanel::Popup) {
                scroll_by_thumb(app, bar, at.y, held.grab);
            }
            true
        }
        (MouseEventKind::Up(MouseButton::Left), Some(_)) => {
            app.end_drag();
            true
        }
        _ => false,
    }
}

/// A press on row `row` of the screen, on the track of `bar`, holds the scrollbar there and
/// moves the focus to its panel. On the thumb, by the row pressed, so that it does
/// not jump; off it, by its middle row, and it jumps there.
fn press_track(app: &mut App, bar: PanelScroll, row: u16) -> Option<Effect> {
    match bar.panel {
        ScrollPanel::Sidebar => app.set_focus(Focus::Sidebar),
        ScrollPanel::List => app.set_focus(Focus::List),
        // As a click on the open task: arriving from another panel forgets where it was
        // reached from, so ← goes to the list.
        ScrollPanel::Detail => app.enter_open_detail(),
        ScrollPanel::Popup => {}
    }
    let pressed = usize::from(row - bar.track.y);
    let (start, len) = (bar.thumb_start(), bar.thumb_len());
    let on_thumb = (start..start + len).contains(&pressed);
    let grab = if on_thumb { pressed - start } else { len / 2 };
    let grab = u16::try_from(grab).unwrap_or(u16::MAX);
    app.begin_drag(bar.panel, grab);
    if on_thumb {
        return None;
    }
    scroll_by_thumb(app, bar, row, grab)
}

/// With the button down, a scrollbar held scrolls its panel to the pointer, as the map of
/// the last frame has it; if the panel no longer has one, it lets go. Otherwise, after a
/// press on the open task's text, it selects up to the pointer.
fn drag(app: &mut App, map: &FrameMap, at: Position) -> Option<Effect> {
    let Some(held) = app.dragging() else {
        match app.text_selection().map(|s| s.panel) {
            Some(TextPanel::List) => mouse_list::select_in_list(app, map, at),
            _ => select_to(app, map.detail_text(), at),
        }
        return None;
    };
    let Some(bar) = map.scrollbar(held.panel) else {
        app.end_drag();
        return None;
    };
    scroll_by_thumb(app, bar, at.y, held.grab)
}

/// Scrolls the panel of `bar` to where its thumb is with the pointer on screen row `row`,
/// holding it `grab` rows below its start. The list may ask for the next page of completed
/// tasks, as with the wheel.
fn scroll_by_thumb(app: &mut App, bar: PanelScroll, row: u16, grab: u16) -> Option<Effect> {
    app.scroll_to(bar.panel, bar.top_at(row, grab));
    match bar.panel {
        ScrollPanel::List => super::load_more_near_the_end(app),
        ScrollPanel::Sidebar | ScrollPanel::Detail | ScrollPanel::Popup => None,
    }
}

/// Dragging with the button down after a press on the open task's text selects up to the
/// pointer.
fn select_to(app: &mut App, text: Option<&DetailLines>, at: Position) {
    let Some(text) = text else {
        return;
    };
    let selected = app.text_selection();
    let Some(selection) =
        selected.filter(|s| s.held && s.panel == TextPanel::Detail && s.task == text.task)
    else {
        return;
    };
    if let Some(head) = detail_point(app, text, at) {
        app.select_text(Selection {
            head,
            dragged: true,
            ..selection
        });
    }
}

/// Letting go of the button at `at`, with `modifiers` held, ends the selection. Text
/// dragged over stays on screen and is copied, with a notice in the footer; a click alone
/// selects nothing, and follows the link under it, if any. A web, mail or file link only
/// opens with no modifier held: with one, the click is the terminal's, which opens the
/// link itself. A subtask kept highlighted by a press on a task link is let go of unless
/// the release follows that link.
fn release(app: &mut App, map: &FrameMap, at: Position, modifiers: KeyModifiers) -> Option<Effect> {
    let selection = app.text_selection().filter(|s| s.held);
    app.clear_text_selection();
    let selection = selection?;
    if selection.panel == TextPanel::List {
        mouse_list::release_in_list(app, map, selection);
        return None;
    }
    let text = map.detail_text().filter(|t| t.task == selection.task)?;
    // The press kept the highlighted subtask only because it was on a task link; unless
    // the release follows that link, the subtask lets go now.
    let anchored_on_task = matches!(text.link_at(selection.anchor), Some(LinkTo::Task(_)));
    if !selection.dragged {
        let link = link_under(app, text, at, selection.anchor);
        if anchored_on_task && !matches!(link, Some(LinkTo::Task(_))) {
            let_go_of_the_subtask(app);
        }
        return match link? {
            LinkTo::Task(id) => app.follow_link(id),
            LinkTo::Url(url) => {
                if modifiers.is_empty() {
                    app.open_link(url);
                }
                None
            }
        };
    }
    if anchored_on_task {
        let_go_of_the_subtask(app);
    }
    let (start, end) = selection.range();
    let copied = text.text().copy(start, end);
    if copied.is_empty() {
        return None;
    }
    app.select_text(Selection {
        held: false,
        ..selection
    });
    app.copy_to_clipboard(copied);
    app.set_status(fl!("tui-copied"), false);
    None
}

/// Where the link at `at` in the open task's text leads, if `at` is the cell the button
/// went down on (`anchor`). Off the text, below its last row, there is none.
fn link_under(app: &App, text: &DetailLines, at: Position, anchor: Point) -> Option<LinkTo> {
    let point = text_point(app, text, at).filter(|point| *point == anchor)?;
    text.link_at(point).cloned()
}

/// The cell of the open task's text at `at`, if that is on the text.
fn text_point(app: &App, text: &DetailLines, at: Position) -> Option<Point> {
    if !text.inner.contains(at) {
        return None;
    }
    Some(Point {
        row: app.detail_scroll()? + usize::from(at.y - text.inner.y),
        col: usize::from(at.x - text.inner.x),
    })
}

/// The cell of the detail's text under the pointer. Past the top or the bottom of
/// the detail it scrolls a row that way, and stands for the start or the end of the
/// row that comes into view, so that dragging out of the detail keeps selecting.
fn detail_point(app: &mut App, text: &DetailLines, at: Position) -> Option<Point> {
    let mut scroll = app.detail_scroll()?;
    let inner = text.inner;
    if inner.is_empty() {
        return None;
    }
    let bottom = inner.bottom() - 1;
    let (y, col) = if at.y < inner.y {
        scroll = scroll.saturating_sub(1);
        (inner.y, 0)
    } else if at.y > bottom {
        scroll = (scroll + 1).min(text.last);
        (bottom, usize::MAX)
    } else {
        let x = at.x.clamp(inner.x, inner.right() - 1);
        (at.y, usize::from(x - inner.x))
    };
    app.set_detail_scroll(scroll);
    let row = (scroll + usize::from(y - inner.y)).min(text.lines.len().saturating_sub(1));
    Some(Point { row, col })
}
