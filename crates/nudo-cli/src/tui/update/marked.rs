//! The range of tasks marked in the list: growing it with `shift+↑`/`shift+↓`, and moving or
//! deleting the whole range with `m` and `del`, choosing its labels with `l` and handing it to
//! agents with `o`. The state is in `app::list::marked`; `update/list.rs` only sends the
//! keys here when there is a range.

use nudo_core::model::{LinkKind, LinkState, StageId, Task, TaskId};
use nudo_core::remote::item_reference;

use super::delete_question;
use super::list::picker_targets;
use crate::i18n::stage_label;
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

/// `l` with a range: asks for the labels of the project the tasks are in, to choose theirs
/// together. The range stays until the labels are saved.
pub(super) fn edit_labels(app: &mut App) -> Option<Effect> {
    let tasks: Vec<&Task> = app.marked().iter().filter_map(|id| app.task(*id)).collect();
    // They are siblings, so in one project.
    let project = tasks.first()?.project_id;
    let ids = tasks.iter().map(|task| task.id).collect();
    Some(Effect::AskLabels { ids, project })
}

/// Where `o` sends `task`: its stage afterwards (`None` for no stage), and, for a `ready` task
/// that goes back to `open`, the reference of its linked issue that is still open on the
/// forge. Or why it stays as it is: it is completed, or in another stage.
pub(super) fn open_target(
    app: &App,
    task: &Task,
) -> Result<(Option<StageId>, Option<String>), String> {
    let still_open = |kind, state| {
        kind == LinkKind::Issue && matches!(state, LinkState::Open | LinkState::Unknown)
    };
    match task.stage {
        _ if task.is_completed() => Err(fl!("tui-error-open-completed")),
        None if !task.open_questions().is_empty() => Ok((Some(StageId::NEEDS_INPUT), None)),
        None => Ok((Some(StageId::OPEN), None)),
        Some(StageId::OPEN | StageId::NEEDS_INPUT) => Ok((None, None)),
        Some(StageId::READY) => {
            let issue = (task.links.iter())
                .find(|l| still_open(l.kind, l.state))
                .map(|l| item_reference(l).unwrap_or_else(|| l.url.clone()));
            Ok((Some(StageId::OPEN), issue))
        }
        Some(other) => Err(fl!(
            "tui-error-open-in-stage",
            stage = stage_label(other, app.data().stage_def(task.project_id, other))
        )),
    }
}

/// `o` with a range. When some of the tasks have no stage, only those move, to `open` (or
/// `needs-input` with open questions) and the rest stay as they are. When none lacks one,
/// each does what `o` does alone. The tasks that cannot (completed, in another stage) are
/// skipped and counted; when none can, the footer says why the first cannot.
pub(super) fn toggle_open(app: &mut App) -> Option<Effect> {
    let tasks: Vec<Task> = (app.marked().iter())
        .filter_map(|id| app.task(*id).cloned())
        .collect();
    let any_without = tasks.iter().any(|task| task.stage.is_none());
    let mut targets = Vec::new();
    let mut why = None;
    for task in &tasks {
        match open_target(app, task) {
            Ok((stage, _)) if !any_without || task.stage.is_none() => {
                targets.push((task, stage));
            }
            Ok(_) => {}
            Err(error) => {
                why.get_or_insert(error);
            }
        }
    }
    if targets.is_empty() {
        // Only an error can leave nothing to do: a task with no stage always has a target.
        app.set_status(why.unwrap_or_default(), true);
        return None;
    }
    if let Some((first, _)) = targets
        .iter()
        .find(|(task, stage)| task.stage.is_none() && *stage == Some(StageId::OPEN))
    {
        app.offer_factory(first.project_id);
    }
    let skipped = tasks.len() - targets.len();
    let tasks = targets
        .iter()
        .map(|(task, stage)| (task.id, *stage))
        .collect();
    app.clear_marked();
    Some(Effect::SetStageMany { tasks, skipped })
}
