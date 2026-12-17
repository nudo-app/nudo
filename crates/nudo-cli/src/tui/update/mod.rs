//! What each message does to the app: [`update`] takes a [`Msg`], changes the state, and
//! returns the [`Effect`] it asks of the outside world, if any. A key goes first to what is
//! open over the panels ([`modal`]), then to the project dashboard if it is open
//! ([`dashboard`]), and with neither to the panel with the focus: the
//! list ([`list`]), the sidebar ([`sidebar`]) or the open task ([`detail`]), which turn it
//! into an [`Action`] of the `keymap` table.
//!
//! A click, a drag or the wheel goes to [`mouse`], against the panels of the last frame.
//!
//! The handlers are free functions over `&mut App`. They see none of its fields, only the
//! operations it offers, so the state keeps its invariants whatever a handler does, and
//! the state depends on nothing here.

use std::time::Instant;

use nudo_core::model::Task;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent, MouseEventKind};
use ratatui::layout::Position;

use super::app::frame_map::PopupScroll;
use super::app::{App, Focus, Modal, Row, is_interrupt};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::keymap::Action;
use crate::tui::shared::msg::Msg;

mod answer;
mod dashboard;
pub(in crate::tui) mod delete_question;
mod detail;
mod edit_row;
mod list;
mod modal;
mod mouse;
mod mouse_list;
mod sidebar;

/// Hands a message to the app, as the input queue does once it can go through.
pub(super) fn update(app: &mut App, msg: Msg) -> Option<Effect> {
    let effect = apply(app, msg);
    app.resolve_local_paths();
    effect
}

fn apply(app: &mut App, msg: Msg) -> Option<Effect> {
    match msg {
        Msg::Key(key) if is_paste_image(app, key) => {
            if let Some(task) = app.open_task().map(|t| t.id) {
                crate::tui::spike_attachments::paste(task);
            }
            None
        }
        Msg::Key(key) => on_key(app, key),
        Msg::Mouse(event, now) => on_mouse(app, event, now),
        Msg::Paste(text) => {
            // Spike: a pasted path to an image, with a task open and nothing over the panels.
            if matches!(app.modal(), crate::tui::app::Modal::None)
                && let Some(task) = app.open_task().map(|t| t.id)
                && crate::tui::spike_attachments::paste_path(task, &text)
            {
                return None;
            }
            modal::paste(app, &text);
            None
        }
    }
}

/// Spike: Ctrl+V with a task open and nothing over the panels pastes an image into it.
fn is_paste_image(app: &App, key: KeyEvent) -> bool {
    use crossterm::event::{KeyCode, KeyModifiers};
    key.code == KeyCode::Char('v')
        && key.modifiers == KeyModifiers::CONTROL
        && matches!(app.modal(), crate::tui::app::Modal::None)
        && app.open_task().is_some()
}

/// A key ends the text selected with the mouse, and the detail follows the selection after
/// it.
fn on_key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    app.clear_text_selection();
    let effect = dispatch_key(app, key);
    app.sync_detail();
    effect
}

/// A click or the wheel, against the panels of the last frame. Only with nothing open over
/// the panels; anything open also lets go of a scrollbar held. The exceptions are the
/// new-task input, whose buttons can be clicked; the dashboard, whose « and tabs
/// can; a popup, which a press outside closes, a press on a row of labels
/// checks, and the wheel moves through; and the search input, in the header or the sidebar, which a press
/// leaves before it acts and the wheel scrolls under. `now` is when the event arrived, to
/// tell a double click.
fn on_mouse(app: &mut App, event: MouseEvent, now: Instant) -> Option<Effect> {
    // A press on the text of the input in the footer moves its cursor there.
    if mouse::input_text(app, event) {
        app.end_drag();
        return None;
    }
    if app.modal().is_footer_input() {
        // A scrollbar held when the input opened is let go of, as with any other modal.
        app.end_drag();
        // The wheel moves the cursor a row, as the arrows do.
        let key = match event.kind {
            MouseEventKind::ScrollDown => KeyCode::Down,
            MouseEventKind::ScrollUp => KeyCode::Up,
            _ => {
                mouse::add_row(app, event);
                return None;
            }
        };
        return dispatch_key(app, KeyEvent::from(key));
    }
    if app.modal().is_popup() {
        return popup_mouse(app, event);
    }
    // The search is typed in the header or at the top of the sidebar, and leaves the panels
    // to the mouse: a press leaves the input, keeping what is searched for in the header, and
    // then acts; the wheel scrolls under it. A press on the sidebar's field is typing in it.
    if app.modal().typed_in_place() && !app.dashboard().is_open() {
        match event.kind {
            MouseEventKind::Down(_) if mouse::on_sidebar_field(app, event) => return None,
            MouseEventKind::Down(_) => {
                app.take_modal();
                app.reveal_sidebar_again();
            }
            MouseEventKind::ScrollDown | MouseEventKind::ScrollUp => {
                return mouse::mouse(app, event, now);
            }
            _ => return None,
        }
    }
    if *app.modal() != Modal::None || app.dashboard().is_open() {
        app.end_drag();
        return mouse::dashboard(app, event, now);
    }
    let effect = mouse::mouse(app, event, now);
    app.sync_detail();
    effect
}

/// The mouse with a popup open: a press outside it closes it, as `esc` does, and the wheel
/// moves through it, as the arrows do.
fn popup_mouse(app: &mut App, event: MouseEvent) -> Option<Effect> {
    if mouse::help_bar(app, event) {
        return None;
    }
    app.end_drag();
    if versions_mouse(app, event) {
        return None;
    }
    let at = Position::new(event.column, event.row);
    let key = match event.kind {
        MouseEventKind::Down(_)
            if app
                .frame_map()
                .popup
                .as_ref()
                .is_some_and(|p| p.area.contains(at)) =>
        {
            click_popup(app, at);
            return None;
        }
        MouseEventKind::Down(_) => KeyCode::Esc,
        MouseEventKind::ScrollDown => KeyCode::Down,
        MouseEventKind::ScrollUp => KeyCode::Up,
        _ => return None,
    };
    dispatch_key(app, KeyEvent::from(key))
}

/// The mouse over the command of the versions dialog: a press on it starts a selection, a
/// drag extends it and letting go copies what it went over, or the whole command after a
/// click. Whether the event was one of those.
fn versions_mouse(app: &mut App, event: MouseEvent) -> bool {
    let Modal::Versions(_) = app.modal() else {
        return false;
    };
    let Some(popup) = app.frame_map().popup.as_ref() else {
        return false;
    };
    let hidden = match popup.scroll {
        Some(PopupScroll::Versions(_, hidden)) => hidden,
        _ => 0,
    };
    let Some(rows) = popup.rows else {
        return false;
    };
    // Where in the command's rows the pointer is, kept inside them while dragging.
    let y = event.row.clamp(rows.y, rows.bottom().saturating_sub(1));
    let (row, column) = (
        usize::from(y - rows.y) + hidden,
        usize::from(event.column.saturating_sub(rows.x)),
    );
    let on_it = rows.contains(Position::new(event.column, event.row));
    let Modal::Versions(mut versions) = app.take_modal() else {
        return false;
    };
    let mut copied = None;
    let handled = match event.kind {
        MouseEventKind::Down(_) if on_it => {
            versions.press(row, column);
            true
        }
        MouseEventKind::Drag(_) if versions.is_picking() => {
            versions.drag(row, column);
            true
        }
        MouseEventKind::Up(_) if versions.is_picking() => {
            copied = versions.release(usize::from(rows.width));
            true
        }
        _ => false,
    };
    if let Some(copied) = copied {
        modal::copy_picked(app, copied);
    }
    app.open(Modal::Versions(versions));
    handled
}

/// A press inside a popup: on a row of the popup of labels it checks or unchecks it, and on a
/// swatch of the colour popup it chooses it. Where they are comes from the last frame.
fn click_popup(app: &mut App, at: Position) {
    if let Modal::Color { .. } = app.modal() {
        let cells = app.frame_map().popup.as_ref().map(|p| &p.cells[..]);
        let swatch = cells.and_then(|cells| cells.iter().position(|cell| cell.contains(at)));
        if let Some(index) = swatch
            && let Modal::Color { target, mut picker } = app.take_modal()
        {
            picker.click(index);
            app.open(Modal::Color { target, picker });
        }
        return;
    }
    if let Modal::Versions(_) = app.modal() {
        return;
    }
    let Some(popup) = app.frame_map().popup.as_ref() else {
        return;
    };
    let Some(rows) = popup.rows.filter(|r| r.contains(at)) else {
        return;
    };
    let first = match popup.scroll {
        Some(PopupScroll::Picker(first)) => first,
        _ => 0,
    };
    let index = usize::from(at.y - rows.y) + first;
    match app.take_modal() {
        Modal::Labels(mut picker) => {
            picker.click(index);
            app.open(Modal::Labels(picker));
        }
        Modal::AddLabels { input, mut picker } => {
            picker.click(index);
            app.open(Modal::AddLabels { input, picker });
        }
        other => app.open(other),
    }
}

/// `ctrl+c` ends the session whatever is open; otherwise what is open over the panels takes
/// the key, and with nothing open the panel with the focus.
fn dispatch_key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    if is_interrupt(key) {
        app.quit();
        return None;
    }
    match app.modal() {
        Modal::None if app.dashboard().is_open() => dashboard::key(app, key),
        Modal::None => normal_key(app, key),
        _ => modal::key(app, key),
    }
}

/// A key with nothing open over the panels. One that moves the selection near the end of
/// the list may also ask for the next page of completed tasks.
fn normal_key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    if answer::digit(app, key) {
        return None;
    }
    if let Some(effect) = answer::enter(app, key) {
        return Some(effect);
    }
    let action = app.key_action(key);
    match by_focus(app, action) {
        None if action.is_some_and(Action::moves) => load_more_near_the_end(app),
        effect => effect,
    }
}

/// Asks for the next page of completed tasks when the selection or the rows on screen get
/// close to the end of the list and the server has more.
pub(super) fn load_more_near_the_end(app: &mut App) -> Option<Effect> {
    (app.near_the_end() && app.ask_older_page()).then_some(Effect::Reload)
}

/// What the key's action does in the panel with the focus. Any key, bound or not, takes
/// the footer message away.
fn by_focus(app: &mut App, action: Option<Action>) -> Option<Effect> {
    app.dismiss();
    let action = action?;
    let selected = Selected::of(app);
    match app.focus() {
        Focus::Sidebar => sidebar::key(app, action, selected),
        Focus::Detail => match app.open_task().cloned() {
            Some(open) => detail::key(app, action, open),
            None => list::key(app, action, selected),
        },
        Focus::List => list::key(app, action, selected),
    }
}

/// What a key for a task acts on: the selected row of the list and its task, or a task of
/// the open one.
struct Selected {
    row: Option<Row>,
    task: Option<Task>,
}

impl Selected {
    /// The selected row of the list, and its task if it is one.
    fn of(app: &App) -> Self {
        // Rows are cached: keys held down come by the hundred.
        let row = app.list().selected_row().cloned();
        let task = match &row {
            Some(Row::Task { id, .. }) => app.task(*id).cloned(),
            _ => None,
        };
        Self { row, task }
    }

    /// A task of the open one, which no row stands for.
    fn task(task: Task) -> Self {
        Self {
            row: None,
            task: Some(task),
        }
    }
}
