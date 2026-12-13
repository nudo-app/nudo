//! What `enter` does with a task edited in its own row (ADR 0151): the text is split into
//! title and date as when adding, and what differs from the task goes out in one write.

use chrono::NaiveDate;
use nudo_core::model::{Task, TaskId};

use crate::error::Error;
use crate::tui::app::{AddDraft, App};
use crate::tui::shared::at_date::{due_suffix_start, split_due};
use crate::tui::shared::effect::{DueChange, Effect};

/// The write for the edit of task `id` typed as `text`, with the labels of `draft`; `None`
/// when nothing changed, and `Err` after saying in the footer why it cannot be saved: the
/// input then stays open.
pub(super) fn submit(
    app: &mut App,
    id: TaskId,
    draft: &AddDraft,
    text: &str,
) -> Result<Option<Effect>, ()> {
    let Some(task) = app.task(id).cloned() else {
        app.set_status(fl!("tui-error-task-not-found"), true);
        return Err(());
    };
    let (title, due) = match split(text, &task, app.today()) {
        Ok(split) => split,
        Err(error) => {
            app.set_status(error.localized(), true);
            return Err(());
        }
    };
    if title.is_empty() {
        app.set_status(fl!("tui-error-title-empty"), true);
        return Err(());
    }
    let title = (title != task.title).then_some(title);
    let due = (due != task.due_date).then_some(due.map_or(DueChange::Clear, DueChange::Set));
    let labels = label_changes(&task, &draft.chosen);
    if title.is_none() && due.is_none() && labels.0.is_empty() && labels.1.is_empty() {
        return Ok(None);
    }
    Ok(Some(Effect::edit_task(app, id, title, due, labels)))
}

/// The title and the date of the typed `text`. A trailing `@word` is part of the title when
/// the task has no date and its title already ended in that same word (`ping @john`);
/// otherwise it is the date, as when adding.
fn split(text: &str, task: &Task, today: NaiveDate) -> Result<(String, Option<NaiveDate>), Error> {
    let text = text.trim();
    let last = |s: &str| due_suffix_start(s).map(|start| s[start..].trim_end().to_owned());
    if task.due_date.is_none() && last(text).is_some() && last(text) == last(task.title.trim()) {
        return Ok((text.to_owned(), None));
    }
    Ok(split_due(text, today)?)
}

/// The names to add to the task and to take off it so that it has those `chosen`, compared
/// without regard to case.
fn label_changes(task: &Task, chosen: &[String]) -> (Vec<String>, Vec<String>) {
    let add = (chosen.iter())
        .filter(|name| {
            !task
                .labels
                .iter()
                .any(|l| l.name.eq_ignore_ascii_case(name))
        })
        .cloned()
        .collect();
    let remove = (task.labels.iter())
        .filter(|l| !chosen.iter().any(|n| n.eq_ignore_ascii_case(&l.name)))
        .map(|l| l.name.clone())
        .collect();
    (add, remove)
}
