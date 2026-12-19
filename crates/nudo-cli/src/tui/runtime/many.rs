//! What runs on several tasks at once: moving a range, and taking back a change made to
//! several ([`Undo::Many`]). The server has no route for a batch, so each task is one call,
//! in list order; the one that fails stops the rest, and what was done stays done.

use nudo_core::model::{Task, TaskId};

use super::effect::{EffectResult, Feedback, Select, move_to, reparent, reverted};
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

/// Reverts `entries` in the order they were made, which keeps the relative order of tasks
/// that went to the end of a list. Returns the last task reverted; the first that fails
/// stops it, and trying again reverts the ones done again, which changes nothing.
pub(in crate::tui) fn reverted_many(client: &Client, entries: &[Undo]) -> Result<Task> {
    let mut last = None;
    for entry in entries {
        last = Some(reverted(client, entry)?);
    }
    // A `Many` always holds some.
    last.ok_or_else(|| Error::Invalid(fl!("tui-nothing-to-undo")))
}
