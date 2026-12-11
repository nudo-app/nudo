//! What calls the server for the work the TUI asks of the outside world: one [`Effect`]
//! (in `shared/effect.rs`) that a key handler makes with everything it needs already read
//! from the app (`app/effects.rs`). The worker runs it through
//! `client.rs` with [`Effect::run`], which needs no [`App`], and brings back a typed
//! [`EffectResult`] with no text in it; [`super::write`] takes note of the effect before
//! it goes, and applies the result and puts it into words on the main thread. A reload
//! works the same way, with [`Load`].

use chrono::{DateTime, Local, NaiveDate, NaiveTime, Utc};
use nudo_core::api::{Anchor, RenameProjectRequest, ReorderRequest, SetStages};
use nudo_core::model::{
    CommentId, Completion, NewTask, ProjectId, ProjectPath, ProjectSummary, Rgb, StatusFilter,
    Task, TaskCount, TaskFilter, TaskId, TaskPatch, short_id,
};

use super::stats::StatsQuery;
use crate::client::Client;
use crate::error::{Error, Result};
use crate::tui::app::{App, CompletedFilter, ServerBackup, StatsState, View};
use crate::tui::shared::effect::{DueTime, Effect, Search};
use crate::tui::shared::settings::BackupValues;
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
#[derive(Debug, Default, PartialEq)]
pub struct EffectResult {
    /// What to tell in the footer.
    pub feedback: Option<Feedback>,
    /// What `u` will revert.
    pub undo: Option<Undo>,
    pub select: Option<Select>,
    /// Ask before deleting a project with tasks, or a task.
    pub confirm_delete: Option<ConfirmDelete>,
    /// Choose the labels of a task among these.
    pub pick_labels: Option<LabelChoices>,
    /// The labels of the project a new task goes to, for the new-task input.
    pub project_labels: Option<ProjectLabels>,
    /// The project is gone.
    pub left_project: Option<ProjectId>,
    /// A setting that `nudod` reads was saved: the local one restarts soon to read it.
    pub server_saved: bool,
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
    /// The task has no stage any more.
    StageCleared,
    NotesSaved,
    /// A comment was added; `ready` when the task is `ready`.
    Commented {
        ready: bool,
    },
    CommentEdited,
    CommentDeleted,
    DependencyAdded,
    DependencyRemoved,
    LabelsSaved,
    /// The label of this name was taken off the task, and nothing else changed.
    LabelRemoved(String),
    /// Moved to the project of this name.
    Moved(String),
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
    /// The server URL was saved; the TUI keeps using the one it started with.
    ServerSaved,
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
    pub task: TaskId,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deleting {
    Task(TaskId),
    Project(ProjectId),
}

// These cross to another thread.
const _: () = {
    const fn sendable<T: Send>() {}
    sendable::<Effect>();
    sendable::<Result<EffectResult>>();
    sendable::<Load>();
    sendable::<Result<Loaded>>();
};

impl Effect {
    /// Calls the server. Every effect is listed, so a new one has to say what it does.
    /// What `u` reverts is the field the effect asked to change, from the task before to
    /// the task the server answers with ([`Undo::between`]).
    pub fn run(self, client: &Client) -> Result<EffectResult> {
        match self {
            // Never sent: the input queue carries them out on the main thread.
            Self::Reload | Self::EditInEditor(_) => Ok(EffectResult::default()),
            Self::SetDone { id, done, before } => set_done(client, id, done, before),
            Self::Add {
                project,
                parent,
                title,
                due,
                labels,
            } => add(client, project, parent, title, due, labels),
            Self::SetTitle(id, title) => {
                edit(client, id, |patch| patch.title = Some(title))?;
                Ok(EffectResult::default())
            }
            Self::SetStage { id, stage, issue } => {
                edit(client, id, |patch| patch.stage = Some(stage))
                    .map_err(|err| super::comments::questions_error(client, err, id))?;
                Ok(feedback(match stage {
                    Some(_) => Feedback::StageOpen { issue },
                    None => Feedback::StageCleared,
                }))
            }
            Self::SetDue {
                id,
                due,
                time,
                before,
            } => set_due(client, id, due, time, before),
            Self::SetNotes(id, notes) => {
                edit(client, id, |patch| patch.notes_md = Some(notes))?;
                Ok(feedback(Feedback::NotesSaved))
            }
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
            Self::AskLabels { id, project } => {
                super::label_choices::ask_labels(client, id, project)
            }
            Self::AskProjectLabels { project } => {
                super::label_choices::ask_project_labels(client, project)
            }
            Self::SetLabels {
                id,
                add,
                remove,
                before,
            } => set_labels(client, id, add, remove, before),
            Self::AskDeleteTask { id, title } => ask_delete(client, Deleting::Task(id), title),
            Self::Delete(id) => delete(client, id),
            Self::AddComment {
                id,
                author,
                body,
                reply_to,
                ready,
            } => super::comments::add(client, id, &author, &body, reply_to, ready),
            Self::EditComment { id, body } => {
                client.edit_comment(&id.to_string(), &body)?;
                Ok(feedback(Feedback::CommentEdited))
            }
            Self::DeleteComment(id) => {
                client.delete_comment(&id.to_string())?;
                Ok(feedback(Feedback::CommentDeleted))
            }
            Self::AddDependency { task, depends_on } => {
                client
                    .add_dependency(&task.to_string(), &depends_on.to_string())
                    .map_err(|err| cycle_error(err, task, depends_on))?;
                Ok(feedback(Feedback::DependencyAdded))
            }
            Self::RemoveDependency { task, depends_on } => {
                client.remove_dependency(&task.to_string(), &depends_on.to_string())?;
                Ok(feedback(Feedback::DependencyRemoved))
            }
            Self::Reorder(id, anchor) => reorder(client, id, anchor),
            Self::Undo { entry, last } => revert(client, entry, last),
            Self::RenameProject(id, name) => rename_project(client, id, name),
            Self::SetStages { project, set } => set_stages(client, project, &set),
            Self::AskDeleteProject { id, name } => ask_delete(client, Deleting::Project(id), name),
            Self::DeleteProject { id, name } => delete_project(client, id, name),
            Self::SaveSetting { key, value } => super::settings::save_setting(key, &value),
            Self::SaveServer { url } => super::server_url::save(client, &url),
            Self::SaveBackupDir { dir } => super::backup_dir::save(&dir),
            Self::RestartLocalServer => super::server_keys::restart(client),
        }
    }
}

/// `err`, in the user's language when it is a cycle: the server's text is English.
fn cycle_error(err: Error, task: TaskId, depends_on: TaskId) -> Error {
    if err.code() != "dependency_cycle" {
        return err;
    }
    Error::Refused {
        code: "dependency_cycle",
        message: fl!(
            "error-dependency-cycle",
            task = short_id(&task),
            on = short_id(&depends_on)
        ),
    }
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

fn move_to(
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

fn reparent(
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

/// The store refuses a task that has subtasks of its own, loaded or not, as a subtask; the
/// popup only knows the loaded ones, so the refusal gets a message in the user's language.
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

fn set_labels(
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
        select: matches!(entry, Undo::Deleted { .. }).then_some(Select::Added(task.id)),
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
fn feedback(feedback: Feedback) -> EffectResult {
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
fn ask_delete(client: &Client, what: Deleting, name: String) -> Result<EffectResult> {
    let total = |status| {
        let filter = match what {
            Deleting::Task(id) => TaskFilter {
                parent_id: Some(id),
                status,
                ..Default::default()
            },
            Deleting::Project(id) => TaskFilter {
                project_id: Some(id),
                status,
                ..Default::default()
            },
        };
        client.count_tasks(&filter).map(|count| count.total)
    };
    let (open, completed) = (total(StatusFilter::Open)?, total(StatusFilter::Completed)?);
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

/// What a reload asks for: the open tasks, those completed since yesterday and, while the
/// Completed section shows, a page of the older ones for the current view. Two equal
/// loads bring the same, so what differs between views is only here if it matters.
#[derive(Debug, Clone, PartialEq)]
pub struct Load {
    /// The inbox is created on first use; asking for it makes it show in the sidebar from
    /// the start.
    ensure_inbox: bool,
    today: NaiveDate,
    /// The first moment of yesterday in the client's time zone: the tasks completed
    /// since then are the ones of the day.
    since: DateTime<Utc>,
    /// The page of older completed tasks, if they are showing.
    older_limit: Option<u64>,
    /// The project of the view, which that page is limited to, if there is a page.
    project: Option<ProjectId>,
    /// The completions of the project the dashboard shows, while it is open on the Stats tab.
    stats: Option<StatsQuery>,
    /// Whether to ask a remote server for its backups folder, for the settings tab.
    server_backup: bool,
}

impl Search {
    pub fn run(&self, client: &Client) -> Result<Vec<Task>> {
        let filter = TaskFilter {
            project_id: self.project,
            status: StatusFilter::All,
            ..Default::default()
        };
        let hits = client.search(&self.query, &filter)?;
        Ok(hits.into_iter().map(|hit| hit.task).collect())
    }
}

/// The subtasks of a task, done or not.
pub fn subtasks(client: &Client, id: TaskId) -> Result<Vec<Task>> {
    client.tasks(&TaskFilter {
        parent_id: Some(id),
        status: StatusFilter::All,
        ..Default::default()
    })
}

/// What a [`Load`] brought.
#[derive(Debug)]
pub struct Loaded {
    projects: Vec<ProjectSummary>,
    tasks: Vec<Task>,
    older: TaskCount,
    /// Only the header needs them, so a server that can't answer costs just the path.
    paths: Option<Vec<ProjectPath>>,
    /// The answer to [`Load::stats`], when it asked.
    stats: Option<StatsState>,
    /// The answer to [`Load::server_backup`], when it asked and the server answered.
    server_backup: Option<ServerBackup>,
}

impl Load {
    /// The reload the app needs now.
    pub fn of(app: &App) -> Self {
        let older_limit =
            (app.list().done() == CompletedFilter::All).then_some(app.data().older_limit());
        Self {
            ensure_inbox: app.inbox().is_none(),
            today: app.today(),
            since: nudo_core::due::start_of_day(app.yesterday(), &Local),
            older_limit,
            project: match app.list().view() {
                View::Project(id) if older_limit.is_some() => Some(id),
                _ => None,
            },
            stats: StatsQuery::of(app),
            server_backup: app.wants_server_backup(),
        }
    }

    pub fn run(&self, client: &Client) -> Result<Loaded> {
        if self.ensure_inbox {
            client.inbox()?;
        }
        let projects = client.projects(Some(self.today))?;
        let mut tasks = client.tasks(&TaskFilter {
            status: StatusFilter::All,
            completed_since: Some(self.since),
            ..Default::default()
        })?;
        let mut older = TaskFilter {
            status: StatusFilter::Completed,
            completed_before: Some(self.since),
            ..Default::default()
        };
        let older_count = client.count_tasks(&older)?;
        if let Some(limit) = self.older_limit {
            older.project_id = self.project;
            older.limit = Some(limit);
            tasks.extend(client.tasks(&older)?);
        }
        let stats = StatsQuery::answer(self.stats.as_ref(), client, &projects)?;
        Ok(Loaded {
            projects,
            tasks,
            older: older_count,
            stats,
            // The folder is a nicety too: a server that cannot say leaves the row asking.
            server_backup: if self.server_backup {
                client.backup_status().ok().map(|status| {
                    ServerBackup::Known(BackupValues {
                        enabled: status.enabled,
                        dir: status.dir.map(|d| d.display().to_string()),
                        keep: status.keep,
                        days: status.days,
                        delay_secs: status.delay_secs,
                    })
                })
            } else {
                None
            },
            // The paths are a nicety: a server that cannot answer them leaves the app
            // with the paths it already had, and the reload goes on.
            paths: client.project_paths(&nudo_core::machine_name()).ok(),
        })
    }
}

impl Loaded {
    #[cfg(test)]
    pub fn of(projects: Vec<ProjectSummary>, tasks: Vec<Task>) -> Self {
        Self {
            projects,
            tasks,
            older: TaskCount::default(),
            paths: None,
            stats: None,
            server_backup: None,
        }
    }

    /// With this count of older completed tasks, as the server answers it.
    #[cfg(test)]
    pub fn with_older(self, older: TaskCount) -> Self {
        Self { older, ..self }
    }

    pub fn apply(self, app: &mut App) {
        app.older_page_ended();
        if let Some(paths) = self.paths {
            app.set_paths(paths);
        }
        app.set_data(self.projects, self.tasks, self.older);
        if let Some(stats) = self.stats {
            app.set_stats(stats);
        }
        if let Some(dir) = self.server_backup {
            app.set_server_backup(dir);
        }
    }
}
