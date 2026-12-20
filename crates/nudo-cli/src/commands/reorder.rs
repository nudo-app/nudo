//! `nudo reorder`: places a task right before or after one of its siblings, like J/K in
//! the TUI. `--json` prints the task with its new `position`.

use nudo_core::api::ReorderRequest;
use nudo_core::model::Task;

use super::Ctx;
use crate::cli::ReorderArgs;
use crate::error::{Error, Result};
use crate::output::deps::named;

impl Ctx<'_> {
    pub(crate) fn reorder(&self, args: &ReorderArgs) -> Result<()> {
        let task = self.client.task(&args.task)?;
        let (reference, before) = match (&args.before, &args.after) {
            (Some(id), _) => (id, true),
            (None, Some(id)) => (id, false),
            // clap requires exactly one of the two.
            (None, None) => unreachable!("clap requires --before or --after"),
        };
        let anchor = self.client.task(reference)?;
        check_siblings(&task, &anchor)?;
        let request = if before {
            ReorderRequest::before(anchor.id)
        } else {
            ReorderRequest::after(anchor.id)
        };
        let updated = self.client.reorder(task.id, &request)?;
        self.confirmed(&updated, || reordered(&updated, &anchor, before, self))
    }
}

/// Refuses the task itself and a task that is not a sibling, in the user's language; the
/// server's text is English and names full IDs.
fn check_siblings(task: &Task, anchor: &Task) -> Result<()> {
    if task.id == anchor.id {
        return Err(Error::Refused {
            code: "invalid",
            message: fl!("error-reorder-self", task = task.short_id()),
        });
    }
    if task.project_id != anchor.project_id || task.parent_id != anchor.parent_id {
        return Err(Error::Refused {
            code: "invalid",
            message: fl!(
                "error-reorder-not-sibling",
                task = task.short_id(),
                other = anchor.short_id()
            ),
        });
    }
    Ok(())
}

fn reordered(task: &Task, anchor: &Task, before: bool, ctx: &Ctx<'_>) -> String {
    let ((id, title), (other, other_title)) = (named(task, &ctx.style), named(anchor, &ctx.style));
    if before {
        fl!(
            "cli-reordered-before",
            task = id,
            title = title,
            other = other,
            other_title = other_title
        )
    } else {
        fl!(
            "cli-reordered-after",
            task = id,
            title = title,
            other = other,
            other_title = other_title
        )
    }
}
