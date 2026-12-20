//! The constructors of an [`Effect`] that read the app: the task as the app has it, for
//! `u` to revert, and a project's name, for the message.

use chrono::{NaiveDate, NaiveTime};
use nudo_core::model::{CommentId, ProjectId, TaskId, short_id};

use super::App;
use crate::tui::shared::effect::{DueChange, DueTime, Effect};

impl App {
    /// The edit of the comment `id` of the open task to `body`; none when the body is blank
    /// or is the one it already has, which ignores trailing whitespace as the input does.
    pub fn comment_edit(&self, id: CommentId, body: String) -> Option<Effect> {
        let unchanged = self
            .comment(id)
            .is_some_and(|c| c.body_md.trim_end() == body);
        (!body.trim().is_empty() && !unchanged).then_some(Effect::EditComment { id, body })
    }
}

impl Effect {
    /// Marks the task `id` done or not done.
    pub fn set_done(app: &App, id: TaskId, done: bool) -> Self {
        Self::SetDone {
            id,
            done,
            before: app.task(id).cloned(),
        }
    }

    /// Sets the due date of the task `id`, or clears it with `None`, which clears the time
    /// too. With a date, the task keeps its time of the day.
    pub fn set_due(app: &App, id: TaskId, due: Option<NaiveDate>) -> Self {
        Self::SetDue {
            id,
            due,
            time: DueTime::Keep,
            before: app.task(id).cloned(),
        }
    }

    /// Saves `notes` as the notes of the task `id`, checked against the notes its editing
    /// opened over and written by the app's author.
    pub fn set_notes(app: &App, id: TaskId, notes: String) -> Self {
        Self::SetNotes {
            id,
            notes,
            base: app.notes_base(id),
            author: app.author().to_string(),
        }
    }

    /// Writes the whole due value of the task `id`: the date and the time, or neither
    /// with `None` as the date.
    pub fn set_due_at(
        app: &App,
        id: TaskId,
        due: Option<NaiveDate>,
        time: Option<NaiveTime>,
    ) -> Self {
        Self::SetDue {
            id,
            due,
            time: DueTime::Set(time),
            before: app.task(id).cloned(),
        }
    }

    /// Puts the labels `add` on the task `id` and takes `remove` off it.
    pub fn set_labels(app: &App, id: TaskId, add: Vec<String>, remove: Vec<String>) -> Self {
        Self::SetLabels {
            id,
            add,
            remove,
            before: app.task(id).cloned(),
        }
    }

    /// Puts the labels `add` on the tasks `ids` of a range and takes `remove` off them.
    pub fn set_labels_many(
        app: &App,
        ids: &[TaskId],
        add: Vec<String>,
        remove: Vec<String>,
    ) -> Self {
        Self::SetLabelsMany {
            tasks: ids.iter().map(|id| (*id, app.task(*id).cloned())).collect(),
            add,
            remove,
        }
    }

    /// Writes what the row of the task `id` changed when it was edited in place.
    pub fn edit_task(
        app: &App,
        id: TaskId,
        title: Option<String>,
        due: Option<DueChange>,
        (add_labels, remove_labels): (Vec<String>, Vec<String>),
    ) -> Self {
        Self::EditTask {
            id,
            title,
            due,
            add_labels,
            remove_labels,
            before: app.task(id).cloned(),
        }
    }

    /// Moves the task `id` under `parent`, or out to the top level with `None`.
    pub fn reparent(app: &App, id: TaskId, parent: Option<TaskId>) -> Self {
        Self::Reparent {
            id,
            parent,
            name: parent.map(|p| {
                app.task(p)
                    .map_or_else(|| short_id(&p), |t| t.title.clone())
            }),
            before: app.task(id).cloned(),
        }
    }

    /// Moves the task `id` to `project`.
    pub fn move_to(app: &App, id: TaskId, project: ProjectId) -> Self {
        Self::Move {
            id,
            project,
            name: app.project_name(project).into_owned(),
            before: app.task(id).cloned(),
        }
    }
}
