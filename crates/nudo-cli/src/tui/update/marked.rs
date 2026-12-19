//! The range of tasks marked in the list: growing it with `shift+↑`/`shift+↓`, and moving or
//! deleting the whole range with `m` and `del`. The state is in `app::list::marked`; `update/list.rs` only sends the
//! keys here when there is a range.

use nudo_core::model::{Task, TaskId};

use super::delete_question;
use super::list::picker_targets;
use crate::tui::app::{App, Modal};
use crate::tui::components::picker::{Destination, Picker, Purpose};
use crate::tui::shared::effect::{Effect, MoveTo};

/// `m` with a range: opens the popup that chooses where the tasks go together, which lists
/// only the places all of them can go: out of their parent (subtasks), the tasks they can go
/// under (none when any has subtasks itself, as only one level is supported) and the other
/// projects (top-level tasks only: the server does not move a subtask to another project).
pub(super) fn start_move(app: &mut App) {
    let tasks: Vec<Task> = (app.marked().iter())
        .filter_map(|id| app.task(*id).cloned())
        .collect();
    let Some(first) = tasks.first() else {
        return;
    };
    let ids: Vec<TaskId> = tasks.iter().map(|task| task.id).collect();
    let mut targets = Vec::new();
    if first.parent_id.is_some() {
        targets.push((Destination::TopLevel, fl!("tui-picker-no-parent")));
    }
    let has_subtasks = tasks.iter().any(|task| !app.subtasks(task.id).is_empty());
    if !has_subtasks {
        // They are siblings: the candidates of one are those of all, but for the range.
        targets.extend(
            app.parent_candidates(first)
                .into_iter()
                .filter(|parent| !ids.contains(&parent.id))
                .map(|t| (Destination::Parent(t.id), t.title.clone())),
        );
    }
    if first.parent_id.is_none() {
        targets.extend(
            picker_targets(app, |id| id != first.project_id)
                .into_iter()
                .map(|(id, name)| (Destination::Project(id), name)),
        );
    }
    if targets.is_empty() {
        let why = if has_subtasks {
            fl!("tui-picker-has-subtasks")
        } else {
            fl!("tui-error-no-move-target")
        };
        app.set_status(why, true);
        return;
    }
    let mut picker = Picker::new(Purpose::MoveMany { ids }, targets);
    if has_subtasks {
        picker = picker.with_note(fl!("tui-picker-has-subtasks"));
    }
    app.open(Modal::Pick(picker));
}

/// The destination chosen for the range: moves its tasks there, in list order, and forgets
/// the range.
pub(super) fn move_many(app: &mut App, ids: &[TaskId], target: Destination) -> Option<Effect> {
    let to = match target {
        Destination::Project(id) => MoveTo::Project {
            name: app.project_name(id).into_owned(),
            id,
        },
        Destination::Parent(parent) => MoveTo::Parent {
            id: Some(parent),
            name: app.task(parent).map(|task| task.title.clone()),
        },
        Destination::TopLevel => MoveTo::Parent {
            id: None,
            name: None,
        },
        // Moving only offers places.
        Destination::Task(_) | Destination::Stage(_) | Destination::Theme(_) => return None,
    };
    let tasks = ids.iter().map(|id| (*id, app.task(*id).cloned())).collect();
    app.clear_marked();
    Some(Effect::MoveMany { tasks, to })
}

/// `del` with a range: one question for all of them. Subtasks have none of their own, so it
/// is asked at once; top-level tasks are counted on the server first, for what goes with
/// them. Once deleted, `u` brings them all back.
pub(super) fn delete(app: &mut App) -> Option<Effect> {
    let tasks: Vec<&Task> = app.marked().iter().filter_map(|id| app.task(*id)).collect();
    let ids: Vec<TaskId> = tasks.iter().map(|task| task.id).collect();
    // They are siblings: all subtasks or all top-level.
    if tasks.first()?.parent_id.is_some() {
        app.ask(delete_question::tasks(ids, 0, 0));
        return None;
    }
    Some(Effect::AskDeleteTasks { ids })
}
