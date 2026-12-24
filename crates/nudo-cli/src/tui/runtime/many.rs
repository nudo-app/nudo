//! What runs on several tasks at once: moving or deleting a range, counting what goes with
//! it, and taking back a change made to several ([`Undo::Many`]). The server has no route for a batch, so each task is one call,
//! in list order; the one that fails stops the rest, and what was done stays done.

use nudo_core::model::{StageId, StatusFilter, Task, TaskFilter, TaskId};

use super::effect::{
    Deleting, EffectResult, Feedback, Select, move_to, reparent, reverted, set_labels, set_stage,
};
use crate::client::Client;
use crate::error::{Error, Result};
use crate::tui::shared::effect::MoveTo;
use crate::tui::shared::undo::Undo;

/// Moves `tasks`, in order, to `to`. Appended to the end of the destination one after the
/// other, they keep their relative order. When one fails after others were moved, the result
/// holds the error with the undo of the ones done, which are still told and reloaded.
pub(super) fn move_many(
    client: &Client,
    tasks: Vec<(TaskId, Option<Task>)>,
    to: &MoveTo,
) -> Result<EffectResult> {
    let (mut undos, mut moved, mut first) = (Vec::new(), 0, None);
    for (id, before) in tasks {
        let one = match to {
            MoveTo::Project { id: project, name } => {
                move_to(client, id, *project, name.clone(), before)
            }
            MoveTo::Parent { id: parent, name } => {
                reparent(client, id, *parent, name.clone(), before)
            }
        };
        match one {
            Ok(done) => {
                undos.extend(done.undo);
                moved += 1;
                first.get_or_insert(id);
            }
            // Nothing was moved: it fails as a single move would.
            Err(error) if moved == 0 => return Err(error),
            Err(error) => {
                return Ok(EffectResult {
                    undo: Undo::many(undos),
                    failed: Some(error),
                    ..EffectResult::default()
                });
            }
        }
    }
    let select = match (to, first) {
        (MoveTo::Parent { id: Some(_), .. }, Some(first)) => Some(Select::Reparented(first)),
        _ => None,
    };
    Ok(EffectResult {
        undo: Undo::many(undos),
        select,
        ..super::effect::feedback(Feedback::MovedMany(moved))
    })
}

/// Puts the labels `add` on each of `tasks` and takes `remove` off, in order, leaving their
/// other labels as they are. A task the change would not touch (as the app had it) is
/// skipped. When one fails after others were saved, the result holds the error with the undo
/// of the ones done, which are still told and reloaded.
pub(super) fn set_labels_many(
    client: &Client,
    tasks: Vec<(TaskId, Option<Task>)>,
    add: &[String],
    remove: &[String],
) -> Result<EffectResult> {
    let (mut undos, mut saved) = (Vec::new(), 0);
    for (id, before) in tasks {
        let has = |name: &String, task: &Task| {
            task.labels
                .iter()
                .any(|l| l.name.eq_ignore_ascii_case(name))
        };
        let (add, remove): (Vec<String>, Vec<String>) = match &before {
            Some(task) => (
                add.iter().filter(|n| !has(n, task)).cloned().collect(),
                remove.iter().filter(|n| has(n, task)).cloned().collect(),
            ),
            None => (add.to_vec(), remove.to_vec()),
        };
        if add.is_empty() && remove.is_empty() {
            continue;
        }
        match set_labels(client, id, add, remove, before) {
            Ok(done) => {
                undos.extend(done.undo);
                saved += 1;
            }
            // Nothing was saved: it fails as a single change would.
            Err(error) if saved == 0 => return Err(error),
            Err(error) => {
                return Ok(EffectResult {
                    undo: Undo::many(undos),
                    failed: Some(error),
                    ..EffectResult::default()
                });
            }
        }
    }
    let feedback = (saved > 0).then_some(Feedback::LabelsSavedMany(saved));
    Ok(EffectResult {
        undo: Undo::many(undos),
        feedback,
        ..EffectResult::default()
    })
}

/// Gives each of `tasks` its stage, in order, `skipped` more having been left out. The
/// stage has no undo. When one fails after others were set, the result holds the error, and
/// the ones done are still reloaded.
pub(super) fn set_stage_many(
    client: &Client,
    tasks: Vec<(TaskId, Option<StageId>)>,
    skipped: usize,
) -> Result<EffectResult> {
    let (mut opened, mut held, mut cleared) = (0, 0, 0);
    for (id, stage) in tasks {
        match set_stage(client, id, stage, None) {
            Ok(_) => match stage {
                Some(StageId::NEEDS_INPUT) => held += 1,
                Some(_) => opened += 1,
                None => cleared += 1,
            },
            // Nothing was set: it fails as a single change would.
            Err(error) if opened + held + cleared == 0 => return Err(error),
            Err(error) => {
                return Ok(EffectResult {
                    failed: Some(error),
                    ..EffectResult::default()
                });
            }
        }
    }
    Ok(super::effect::feedback(Feedback::StageSetMany {
        opened,
        held,
        cleared,
        skipped,
    }))
}

/// Deletes `ids`, in order; the server takes the subtasks of each along. When one fails
/// after others were deleted, the result holds the error with the undo of the ones done,
/// which are still told and reloaded. A task already deleted elsewhere fails like any other.
pub(super) fn delete_many(client: &Client, ids: Vec<TaskId>) -> Result<EffectResult> {
    let mut undos = Vec::new();
    for id in ids {
        match client.delete_task(id) {
            Ok(()) => undos.push(Undo::Deleted { id }),
            // Nothing was deleted: it fails as a single delete would.
            Err(error) if undos.is_empty() => return Err(error),
            Err(error) => {
                return Ok(EffectResult {
                    undo: Undo::many(undos),
                    failed: Some(error),
                    ..EffectResult::default()
                });
            }
        }
    }
    let deleted = undos.len();
    Ok(EffectResult {
        undo: Undo::many(undos),
        ..super::effect::feedback(Feedback::DeletedMany(deleted))
    })
}

/// How many tasks, open and completed, go with what is about to be deleted, counted on the
/// server as only part of the completed ones are loaded here: the tree under the task or
/// under each task of a range, or the tasks of the project.
pub(super) fn counted(client: &Client, what: &Deleting) -> Result<(u64, u64)> {
    let total = |status| -> Result<u64> {
        let filters = match what {
            Deleting::Task(id) => vec![TaskFilter {
                parent_id: Some(*id),
                descendants: true,
                status,
                ..Default::default()
            }],
            Deleting::Tasks(ids) => (ids.iter())
                .map(|id| TaskFilter {
                    parent_id: Some(*id),
                    descendants: true,
                    status,
                    ..Default::default()
                })
                .collect(),
            Deleting::Project(id) => vec![TaskFilter {
                project_id: Some(*id),
                status,
                ..Default::default()
            }],
        };
        let mut sum = 0;
        for filter in &filters {
            sum += client.count_tasks(filter)?.total;
        }
        Ok(sum)
    };
    Ok((total(StatusFilter::Open)?, total(StatusFilter::Completed)?))
}

/// Reverts `entries` in the order they were made, which keeps the relative order of tasks
/// that went to the end of a list. Returns the first task reverted; the first that fails
/// stops it, and trying again reverts the ones done again, which changes nothing.
pub(in crate::tui) fn reverted_many(client: &Client, entries: &[Undo]) -> Result<Task> {
    let mut first = None;
    for entry in entries {
        let task = reverted(client, entry)?;
        first.get_or_insert(task);
    }
    // A `Many` always holds some.
    first.ok_or_else(|| Error::Invalid(fl!("tui-nothing-to-undo")))
}
