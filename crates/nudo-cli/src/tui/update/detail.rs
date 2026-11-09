//! Keys in the open task: the arrows go through its subtasks and scroll it, and the keys
//! for a task act on the highlighted subtask, or else on the open task.

use nudo_core::model::{Task, TaskId};

use super::Selected;
use crate::tui::app::{App, Focus};
use crate::tui::runtime::effect::Effect;
use crate::tui::shared::keymap::Action;

/// A key in the open task: the arrows go through its subtasks, then scroll it (a
/// mouse wheel arrives as arrow keys).
pub(super) fn key(app: &mut App, action: Action, open: Task) -> Option<Effect> {
    let line = app.detail_scroll()?;
    let cursor = app.detail().subtask();
    let subtasks: Vec<TaskId> = app.subtasks(open.id).iter().map(|t| t.id).collect();
    let at = cursor.and_then(|c| subtasks.iter().position(|s| *s == c));
    match action {
        Action::MoveDown => match at {
            None if !subtasks.is_empty() => app.highlight_subtask(Some(subtasks[0])),
            Some(i) if i + 1 < subtasks.len() => app.highlight_subtask(Some(subtasks[i + 1])),
            _ => app.set_detail_scroll(line.saturating_add(1)),
        },
        Action::MoveUp => match at {
            _ if line > 0 => app.set_detail_scroll(line - 1),
            Some(0) => app.highlight_subtask(None),
            Some(i) => app.highlight_subtask(Some(subtasks[i - 1])),
            None => {}
        },
        Action::PageDown => app.set_detail_scroll(line.saturating_add(10)),
        Action::PageUp => app.set_detail_scroll(line.saturating_sub(10)),
        Action::Top => {
            app.set_detail_scroll(0);
            app.highlight_subtask(None);
        }
        Action::Bottom => app.set_detail_scroll(usize::MAX / 2),
        Action::FocusLeft => match app.parent_in_view() {
            Some(parent) => {
                app.select_task(parent);
                app.open_detail();
                app.highlight_subtask(Some(open.id));
            }
            None => app.set_focus(Focus::List),
        },
        Action::FocusRight => open_highlighted_subtask(app),
        _ => return task_key(app, action, open),
    }
    None
}

/// A key for a task in the open task, which acts as in the list: on the highlighted
/// subtask if there is one and the key acts on subtasks, or else on the open task.
fn task_key(app: &mut App, action: Action, open: Task) -> Option<Effect> {
    let target = match app.detail_subtask() {
        Some(sub) if action.on_subtask() => sub.clone(),
        _ => open,
    };
    super::list::key(app, action, Selected::task(target))
}

/// Opens the highlighted subtask, as `→` and a double click on it do: it is selected in
/// the list and opened, or the footer says the view does not list it.
pub(super) fn open_highlighted_subtask(app: &mut App) {
    let Some(id) = app.detail_subtask().map(|t| t.id) else {
        return;
    };
    app.select_task(id);
    if app.selected_task().is_none_or(|t| t.id != id) {
        app.set_status(fl!("tui-error-subtask-not-in-view"), true);
    } else {
        app.open_detail();
    }
}
