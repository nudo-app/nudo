//! What calls the server for the work the TUI asks of the outside world: one [`Effect`]
//! (in `shared/effect.rs`) that a key handler makes with everything it needs already read
//! from the app (`app/effects.rs`). The worker runs it through
//! `client.rs` with [`Effect::run`], which needs no [`App`](crate::tui::app::App), and brings back a typed
//! [`EffectResult`] with no text in it; [`super::write`] takes note of the effect before
//! it goes, and applies the result and puts it into words on the main thread. A reload
//! works the same way, with [`Load`](super::load::Load).

use chrono::{NaiveDate, NaiveTime};
use nudo_core::api::{Anchor, RenameProjectRequest, ReorderRequest, SetStages};
use nudo_core::model::{
    CommentId, Completion, Label, NewTask, ProjectId, Rgb, StageId, Task, TaskId, TaskPatch,
    short_id,
};

use super::comments::{delete_comment, edit_comment};
use super::dependencies::{add_dependency, remove_dependency};
use super::label_choices::{ask_labels, ask_project_labels};
use super::{label_edits, many};
use crate::client::Client;
use crate::error::{Error, Result};
use crate::tui::shared::effect::{DueChange, DueTime, Effect};
use crate::tui::shared::undo::{Field, Undo};

/// A task to select once the data is reloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Select {
    Added(TaskId),
    Moved(TaskId),
    /// A task just put under another or taken out of its parent: as `Moved`, and the
    /// parent unfolds to show it.
    Reparented(TaskId),
    /// Not a task to select: the comment just added to this one, which the detail
    /// highlights if it is still open.
    Commented(TaskId, CommentId),
}

/// What an [`Effect`] that worked leaves for the app. It holds no text: the main thread
/// puts it into words when it shows it ([`super::write::finish`]).
#[derive(Debug, Default)]
pub struct EffectResult {
    /// What to tell in the footer.
    pub feedback: Option<Feedback>,
    /// What `u` will revert.
    pub undo: Option<Undo>,
    pub select: Option<Select>,
    /// Why the effect stopped after changing some of what it was asked to: what it did is
    /// in the rest of the result, and this is told as an error on top of it.
    pub failed: Option<Error>,
    /// Ask before deleting a project with tasks, or a task.
    pub confirm_delete: Option<ConfirmDelete>,
    /// Choose the labels of a task among these.
    pub pick_labels: Option<LabelChoices>,
    /// The labels of the project a new task goes to, for the new-task input.
    pub project_labels: Option<ProjectLabels>,
    /// A label was renamed, recoloured or deleted: the filter of the list follows it.
    pub label_edit: Option<LabelEdit>,
    /// The project is gone.
    pub left_project: Option<ProjectId>,
    /// A setting that `nudod` reads was saved: the local one restarts soon to read it.
    pub server_saved: bool,
}

/// What happened to a label, for the filter of the list that has it.
#[derive(Debug, Clone, PartialEq)]
pub enum LabelEdit {
    /// The label that was called `from` is now this one.
    Updated { from: String, label: Label },
    /// The label of this name is gone.
    Deleted(String),
}

/// What an effect that worked tells the user.
#[derive(Debug, Clone, PartialEq)]
pub enum Feedback {
    /// The task of this title is done.
    Done(String),
    /// The task of this title is open again.
    Reopened(String),
    /// A task was added, with this short id.
    Added(String),
    /// The task is due on this date, and at this time of the day when it has one.
    DueSet {
        date: NaiveDate,
        time: Option<NaiveTime>,
    },
    DueCleared,
    /// The task is `open`: handed to agents.
    /// With the reference of its linked issue when that is still open on the forge.
    StageOpen {
        issue: Option<String>,
    },
    /// The task is back in `needs-input`, because it has open questions.
    StageHeld,
    /// The task has no stage any more.
    StageCleared,
    NotesSaved,
    /// A comment was added; `ready` when the task is `ready`, `released` when it closed
    /// the last open question and the task went back to `open`.
    Commented {
        ready: bool,
        released: bool,
    },
    CommentEdited,
    CommentDeleted,
    DependencyAdded,
    DependencyRemoved,
    LabelsSaved,
    /// Labels were put on or taken off this many tasks, in one go.
    LabelsSavedMany(usize),
    /// A range was given a stage, in one go: this many to `open`, this many back to
    /// `needs-input`, and this many with no stage any more, leaving `skipped` as they were.
    StageSetMany {
        opened: usize,
        held: usize,
        cleared: usize,
        skipped: usize,
    },
    /// The label of this name was taken off the task, and nothing else changed.
    LabelRemoved(String),
    /// Moved to the project of this name.
    Moved(String),
    /// This many tasks were moved, in one go.
    MovedMany(usize),
    /// This many tasks were deleted, in one go.
    DeletedMany(usize),
    /// Made a subtask of the task of this title.
    Nested(String),
    /// Taken out of its parent, to the top level.
    Unnested,
    Deleted,
    /// This change was reverted; `more` when older ones are left to revert.
    Undone {
        what: Undo,
        more: bool,
    },
    /// Renamed to this name, as the server stored it.
    ProjectRenamed(String),
    /// The project of this name is gone.
    ProjectDeleted(String),
    /// The label, with the name it has now, was changed.
    LabelUpdated(String),
    /// The label of this name is gone.
    LabelDeleted(String),
    /// The invitation to the project of this name was accepted.
    InvitationAccepted(String),
    /// The invitation to the project of this name was declined.
    InvitationDeclined(String),
    /// The server URL was saved; the TUI keeps using the one it started with.
    ServerSaved,
    /// A remote server was added without a token, as it asks for pairing: the command that
    /// pairs it.
    ServerAddedUnpaired(String),
    /// The remote server was removed from the config file.
    RemoteRemoved(String),
    /// The local nudod was restarted to read the settings saved, or why it was not.
    ServerRestarted(crate::autostart::Applied),
}

/// What is about to be deleted, and what goes with it, counted on the server: the
/// question to ask before deleting it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmDelete {
    pub what: Deleting,
    /// The title of the task, or the name of the project.
    pub name: String,
    /// The subtasks of the task, or the tasks of the project, still open.
    pub open: u64,
    /// The same, completed.
    pub completed: u64,
}

/// The labels of a task's project, to choose the task's among them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelChoices {
    /// The tasks the labels are for: one, or those of a range, in list order.
    pub tasks: Vec<TaskId>,
    /// Every label of the project, in the server's order (by name), with its color.
    pub labels: Vec<(String, Rgb)>,
}

/// The labels of the project the new-task input was opened for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectLabels {
    /// The project asked for, as asked: `None` for the inbox.
    pub project: Option<ProjectId>,
    /// Every label of the project, with its color and its open tasks.
    pub labels: Vec<(String, Rgb, u64)>,
}

/// What a [`ConfirmDelete`] is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deleting {
    Task(TaskId),
    /// The tasks of a marked range, which `name` counts.
    Tasks(Vec<TaskId>),
    Project(ProjectId),
}

// These cross to another thread.
const _: () = {
    const fn sendable<T: Send>() {}
    sendable::<Effect>();
    sendable::<Result<EffectResult>>();
};

impl Effect {
    /// Calls the server. Every effect is listed, so a new one has to say what it does.
    /// What `u` reverts is the field the effect asked to change, from the task before to
    /// the task the server answers with ([`Undo::between`]). The effects that the app and
    /// the input queue carry out on the main thread are never sent, and answer nothing.
    pub fn run(self, client: &Client) -> Result<EffectResult> {
        match self {
            Self::Reload
            | Self::EditInEditor(_)
            | Self::OpenLink(_)
            | Self::Upgrade
            | Self::Relaunch => Ok(EffectResult::default()),
            Self::AnswerInvitation(answer) => super::invitations::answer(client, answer),
            Self::SetDone { id, done, before } => set_done(client, id, done, before),
            Self::Add {
                project,
                parent,
                title,
                due,
                labels,
            } => add(client, project, parent, title, due, labels),
            Self::SetTitle(id, title) => set_title(client, id, title),
            Self::SetStage { id, stage, issue } => set_stage(client, id, stage, issue),
            Self::SetDue {
                id,
                due,
                time,
                before,
            } => set_due(client, id, due, time, before),
            Self::SetNotes {
                id,
                notes,
                base,
                author,
            } => super::notes::save(client, id, notes, base, author),
            Self::Move {
                id,
                project,
                name,
                before,
            } => move_to(client, id, project, name, before),
            Self::Reparent {
                id,
                parent,
                name,
                before,
            } => reparent(client, id, parent, name, before),
            Self::MoveMany { tasks, to } => many::move_many(client, tasks, &to),
            Self::AskLabels { ids, project } => ask_labels(client, ids, project),
            Self::AskProjectLabels { project } => ask_project_labels(client, project),
            Self::SetLabels {
                id,
                add,
                remove,
                before,
            } => set_labels(client, id, add, remove, before),
            Self::SetLabelsMany { tasks, add, remove } => {
                many::set_labels_many(client, tasks, &add, &remove)
            }
            Self::SetStageMany { tasks, skipped } => many::set_stage_many(client, tasks, skipped),
            Self::EditTask {
                id,
                title,
                due,
                add_labels,
                remove_labels,
                before,
            } => {
                let labels = (add_labels, remove_labels);
                edit_task(client, id, (title, due), labels, before)
            }
            Self::AskDeleteTask { id, title } => ask_delete(client, Deleting::Task(id), title),
            Self::AskDeleteTasks { ids } => ask_delete_tasks(client, ids),
            Self::Delete(id) => delete(client, id),
            Self::DeleteMany(ids) => many::delete_many(client, ids),
            Self::AddComment {
                id,
                author,
                body,
                reply_to,
                ready,
                released,
            } => super::comments::add(client, id, &author, &body, reply_to, (ready, released)),
            Self::EditComment { id, body } => edit_comment(client, id, &body),
            Self::DeleteComment(id) => delete_comment(client, id),
            Self::AddDependency { task, depends_on } => add_dependency(client, task, depends_on),
            Self::RemoveDependency { task, depends_on } => {
                remove_dependency(client, task, depends_on)
            }
            Self::Reorder(id, anchor) => reorder(client, id, anchor),
            Self::Undo { entry, last } => revert(client, entry, last),
            Self::RenameProject(id, name) => rename_project(client, id, name),
            Self::SetStages { project, set } => set_stages(client, project, &set),
            Self::UpdateLabel { id, name, patch } => label_edits::update(client, id, name, &patch),
            Self::DeleteLabel { id, name } => label_edits::delete(client, id, name),
            Self::AskDeleteProject { id, name } => ask_delete(client, Deleting::Project(id), name),
            Self::DeleteProject { id, name } => delete_project(client, id, name),
            Self::SaveSetting { key, value } => super::settings::save_setting(key, &value),
            Self::SaveServer { url } => super::server_url::save(&url),
            Self::SwitchServer { url } => super::server_url::switch(&url),
            Self::UseLocalServer => super::server_url::use_local(),
            Self::RemoveRemote { url } => super::server_url::remove(&url),
            Self::SaveBackupDir { dir } => super::backup_dir::save(&dir),
            Self::RestartLocalServer => super::server_keys::restart(client),
        }
    }
}

fn set_title(client: &Client, id: TaskId, title: String) -> Result<EffectResult> {
    edit(client, id, |patch| patch.title = Some(title))?;
    Ok(EffectResult::default())
}

pub(super) fn set_stage(
    client: &Client,
    id: TaskId,
    stage: Option<StageId>,
    issue: Option<String>,
) -> Result<EffectResult> {
    edit(client, id, |patch| patch.stage = Some(stage))
        .map_err(|err| super::comments::questions_error(client, err, id))?;
    Ok(feedback(Feedback::stage_set(stage, issue)))
}

fn set_done(client: &Client, id: TaskId, done: bool, before: Option<Task>) -> Result<EffectResult> {
    let (said, task): (fn(String) -> Feedback, _) = if done {
        (Feedback::Done, client.complete(id, None)?)
    } else {
        (Feedback::Reopened, client.uncomplete(id)?)
    };
    // Told with "u to undo" even when there is nothing to undo, as it always was.
    Ok(EffectResult {
        undo: undo(Field::Completion, before, &task),
        ..feedback(said(task.title))
    })
}

fn add(
    client: &Client,
    project: Option<ProjectId>,
    parent: Option<TaskId>,
    title: String,
    due: Option<NaiveDate>,
    labels: Vec<String>,
) -> Result<EffectResult> {
    // The inbox, if the app did not know it yet.
    let project_id = project.map_or_else(|| client.inbox().map(|p| p.id), Ok)?;
    let task = client.add_task(&NewTask {
        stage: None,
        id: None,
        project_id,
        parent_id: parent,
        title,
        notes_md: String::new(),
        due_date: due,
        due_time: None,
        labels,
    })?;
    Ok(EffectResult {
        select: Some(Select::Added(task.id)),
        ..feedback(Feedback::Added(task.short_id()))
    })
}

fn set_due(
    client: &Client,
    id: TaskId,
    due: Option<NaiveDate>,
    time: DueTime,
    before: Option<Task>,
) -> Result<EffectResult> {
    let task = edit(client, id, |patch| {
        patch.due_date = Some(due);
        if let DueTime::Set(time) = time {
            patch.due_time = Some(time);
        }
    })?;
    // What the task has now, as the server says it: a date kept or a time written is
    // told as it is, not as it was asked for.
    let said = task
        .due_date
        .map_or(Feedback::DueCleared, |date| Feedback::DueSet {
            date,
            time: task.due_time,
        });
    let undo = undo(Field::Due, before, &task);
    // Only a change of the date or the time is told.
    Ok(EffectResult {
        feedback: undo.is_some().then_some(said),
        undo,
        ..Default::default()
    })
}

pub(super) fn move_to(
    client: &Client,
    id: TaskId,
    project: ProjectId,
    name: String,
    before: Option<Task>,
) -> Result<EffectResult> {
    let task = edit(client, id, |patch| patch.project_id = Some(project))?;
    // As for `SetDone`, "u to undo" is told even when there is nothing to undo.
    Ok(EffectResult {
        undo: undo(Field::Project, before, &task),
        ..feedback(Feedback::Moved(name))
    })
}

pub(super) fn reparent(
    client: &Client,
    id: TaskId,
    parent: Option<TaskId>,
    name: Option<String>,
    before: Option<Task>,
) -> Result<EffectResult> {
    let task = edit(client, id, |patch| patch.parent_id = Some(parent))
        .map_err(|error| translated_reparent_error(error, parent))?;
    ensure_reparented(parent, &task)?;
    let said = match parent {
        Some(parent) => Feedback::Nested(name.unwrap_or_else(|| short_id(&parent))),
        None => Feedback::Unnested,
    };
    Ok(EffectResult {
        undo: undo(Field::Parent, before, &task),
        select: Some(Select::Reparented(id)),
        ..feedback(said)
    })
}

/// A server older than nesting refuses a task that has subtasks of its own, loaded or not,
/// as a subtask; the popup only knows the loaded ones, so the refusal gets a message in the
/// user's language.
pub(in crate::tui) fn translated_reparent_error(error: Error, parent: Option<TaskId>) -> Error {
    match &error {
        Error::Api { code, message, .. }
            if parent.is_some()
                && code == "invalid"
                && message.contains("cannot become a subtask") =>
        {
            Error::Invalid(fl!("tui-error-has-subtasks"))
        }
        _ => error,
    }
}

/// Fails when the server that answered an edit of the parent with `task` is an older
/// nudod, which ignores `parent_id` and still answers with success.
pub(in crate::tui) fn ensure_reparented(asked: Option<TaskId>, task: &Task) -> Result<()> {
    if task.parent_id == asked {
        Ok(())
    } else {
        Err(Error::Invalid(fl!("tui-error-parent-unsupported")))
    }
}

pub(super) fn set_labels(
    client: &Client,
    id: TaskId,
    add: Vec<String>,
    remove: Vec<String>,
    before: Option<Task>,
) -> Result<EffectResult> {
    let asked: Vec<String> = add.iter().chain(&remove).cloned().collect();
    let removed_one = match (add.as_slice(), remove.as_slice()) {
        ([], [name]) => Some(name.clone()),
        _ => None,
    };
    let task = edit(client, id, |patch| {
        patch.add_labels = add;
        patch.remove_labels = remove;
    })?;
    let undo = before.and_then(|before| Undo::labels(&before, &task, &asked));
    // Only labels that changed are told, as for `SetDue`.
    let said = removed_one.map_or(Feedback::LabelsSaved, Feedback::LabelRemoved);
    Ok(EffectResult {
        feedback: undo.is_some().then_some(said),
        undo,
        ..Default::default()
    })
}

/// What a task edited in its row changed, in one `PATCH`. A change of the date alone is
/// told and undone as `SetDue` does, and one of the labels alone as `SetLabels` does; a
/// title has no undo, and `u` reverts one field.
fn edit_task(
    client: &Client,
    id: TaskId,
    (title, due): (Option<String>, Option<DueChange>),
    (add, remove): (Vec<String>, Vec<String>),
    before: Option<Task>,
) -> Result<EffectResult> {
    let labels_changed = !add.is_empty() || !remove.is_empty();
    let asked: Vec<String> = add.iter().chain(&remove).cloned().collect();
    let removed_one = match (add.as_slice(), remove.as_slice()) {
        ([], [name]) => Some(name.clone()),
        _ => None,
    };
    let task = edit(client, id, |patch| {
        patch.title = title;
        patch.due_date = due.map(DueChange::date);
        patch.add_labels = add;
        patch.remove_labels = remove;
    })?;
    let (undo, said) = match (due.is_some(), labels_changed) {
        (true, false) => (
            undo(Field::Due, before, &task),
            Some(
                task.due_date
                    .map_or(Feedback::DueCleared, |date| Feedback::DueSet {
                        date,
                        time: task.due_time,
                    }),
            ),
        ),
        (false, true) => (
            before.and_then(|before| Undo::labels(&before, &task, &asked)),
            Some(removed_one.map_or(Feedback::LabelsSaved, Feedback::LabelRemoved)),
        ),
        _ => (None, None),
    };
    Ok(EffectResult {
        feedback: undo.is_some().then_some(said).flatten(),
        undo,
        ..Default::default()
    })
}

fn delete(client: &Client, id: TaskId) -> Result<EffectResult> {
    client.delete_task(id)?;
    Ok(EffectResult {
        undo: Some(Undo::Deleted { id }),
        ..feedback(Feedback::Deleted)
    })
}

fn reorder(client: &Client, id: TaskId, anchor: Anchor) -> Result<EffectResult> {
    client.reorder(id, &placed(anchor))?;
    Ok(EffectResult {
        select: Some(Select::Moved(id)),
        ..Default::default()
    })
}

/// Reverting is not itself a change that `u` takes back.
fn revert(client: &Client, entry: Undo, last: bool) -> Result<EffectResult> {
    let task = reverted(client, &entry)?;
    Ok(EffectResult {
        select: entry.deletes().then_some(Select::Added(task.id)),
        ..feedback(Feedback::Undone {
            what: entry,
            more: !last,
        })
    })
}

/// Reverts the change `entry` on the server, returning the task as it is now.
pub(in crate::tui) fn reverted(client: &Client, entry: &Undo) -> Result<Task> {
    match *entry {
        Undo::Done {
            id,
            completed_at: Some(at),
        } => client.complete(
            id,
            Some(&Completion {
                completed_at: Some(at),
            }),
        ),
        Undo::Done {
            id,
            completed_at: None,
        } => client.uncomplete(id),
        Undo::Deleted { id } => client.restore_task(id),
        Undo::Moved { id, project } => edit(client, id, |patch| patch.project_id = Some(project)),
        Undo::Reparented { id, parent } => edit(client, id, |patch| patch.parent_id = Some(parent)),
        Undo::Due { id, due, time } => edit(client, id, |patch| {
            patch.due_date = Some(due);
            patch.due_time = Some(time);
        }),
        Undo::Labels {
            id,
            ref add,
            ref remove,
        } => edit(client, id, |patch| {
            patch.add_labels.clone_from(add);
            patch.remove_labels.clone_from(remove);
        }),
        Undo::Many(ref entries) => super::many::reverted_many(client, entries),
    }
}

/// Sends the stages of a project; the reload that follows brings them back.
fn set_stages(client: &Client, project: ProjectId, set: &SetStages) -> Result<EffectResult> {
    client.set_stages(project, set)?;
    Ok(EffectResult::default())
}

fn rename_project(client: &Client, id: ProjectId, name: String) -> Result<EffectResult> {
    let project = client.rename_project(id, &RenameProjectRequest { name })?;
    Ok(feedback(Feedback::ProjectRenamed(project.name)))
}

/// What asks the server to put a task at `anchor`.
fn placed(anchor: Anchor) -> ReorderRequest {
    match anchor {
        Anchor::After(id) => ReorderRequest::after(id),
        Anchor::Before(id) => ReorderRequest::before(id),
    }
}

/// A result that only tells `feedback`.
pub(super) fn feedback(feedback: Feedback) -> EffectResult {
    EffectResult {
        feedback: Some(feedback),
        ..Default::default()
    }
}

/// What `u` reverts of an effect that changed `field`, from the task as the app had it
/// (`None` when it was not loaded) to the task as the server answered.
fn undo(field: Field, before: Option<Task>, after: &Task) -> Option<Undo> {
    before.and_then(|before| Undo::between(field, &before, after))
}

/// Edits the fields of the task `id` that `set` puts in the patch, and returns the task as
/// it is now.
fn edit(client: &Client, id: TaskId, set: impl FnOnce(&mut TaskPatch)) -> Result<Task> {
    let mut patch = TaskPatch::default();
    set(&mut patch);
    client.edit_task(&id.to_string(), &patch)
}

/// The question to ask before deleting the task or the project, with the subtasks or the
/// tasks that go with it. They are counted on the server, as only part of the completed
/// ones are loaded here. A task is always asked about; a project with no task just goes, as
/// there is nothing to lose.
fn ask_delete_tasks(client: &Client, ids: Vec<TaskId>) -> Result<EffectResult> {
    let name = ids.len().to_string();
    ask_delete(client, Deleting::Tasks(ids), name)
}

fn ask_delete(client: &Client, what: Deleting, name: String) -> Result<EffectResult> {
    let (open, completed) = super::many::counted(client, &what)?;
    if let Deleting::Project(id) = what
        && open + completed == 0
    {
        return delete_project(client, id, name);
    }
    let confirm = ConfirmDelete {
        what,
        name,
        open,
        completed,
    };
    Ok(EffectResult {
        confirm_delete: Some(confirm),
        ..Default::default()
    })
}

fn delete_project(client: &Client, id: ProjectId, name: String) -> Result<EffectResult> {
    client.delete_project(id)?;
    Ok(EffectResult {
        feedback: Some(Feedback::ProjectDeleted(name)),
        left_project: Some(id),
        ..Default::default()
    })
}
