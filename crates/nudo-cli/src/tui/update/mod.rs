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
use ratatui::crossterm::event::{KeyEvent, MouseEvent};

use super::app::{App, Focus, Modal, Row, is_interrupt};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::keymap::{self, Action};
use crate::tui::shared::msg::Msg;

mod dashboard;
pub(in crate::tui) mod delete_question;
mod detail;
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
        Msg::Key(key) => on_key(app, key),
        Msg::Mouse(event, now) => on_mouse(app, event, now),
        Msg::Paste(text) => {
            modal::paste(app, &text);
            None
        }
    }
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
/// the panels, which also lets go of a scrollbar held; the exceptions are the new-task
/// input, whose buttons can be clicked (ADR 0042), and the dashboard, whose « and tabs can
/// (ADR 0085). `now` is when the event arrived, to tell a
/// double click.
fn on_mouse(app: &mut App, event: MouseEvent, now: Instant) -> Option<Effect> {
    if app.modal().is_add_input() {
        // A scrollbar held when the input opened is let go of, as with any other modal.
        app.end_drag();
        mouse::add_row(app, event);
        return None;
    }
    if *app.modal() != Modal::None || app.dashboard().is_open() {
        app.end_drag();
        mouse::dashboard(app, event);
        return None;
    }
    let effect = mouse::mouse(app, event, now);
    app.sync_detail();
    effect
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
    let action = keymap::action(key);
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
