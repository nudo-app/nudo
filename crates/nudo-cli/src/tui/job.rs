//! The server work of the TUI, in three steps so that the middle one needs no [`App`]:
//! [`prepare`] reads the app into a [`Job`], [`Job::run`] calls the server, and [`finish`]
//! writes the [`Outcome`] back to the app. A reload works the same way, with [`Load`].

use chrono::{DateTime, Local, NaiveDate, Utc};
use nudo_core::api::{Anchor, RenameProjectRequest, ReorderRequest};
use nudo_core::model::{
    NewTask, ProjectPath, ProjectSummary, StatusFilter, Task, TaskCount, TaskFilter, TaskPatch,
};
use uuid::Uuid;

use super::app::{App, Command, CompletedFilter, Input, Mode, View, Viewpoint};
use super::undo::Undo;
use crate::client::Client;
use crate::error::{Error, Result};

/// Everything a command needs from the server, with no ties to the app.
#[derive(Debug)]
pub enum Job {
    /// Nothing to send, only this message.
    Nothing(Option<String>),
    SetDone {
        id: Uuid,
        done: bool,
        /// The completion time before; `None` when the task is not loaded.
        before: Option<Option<DateTime<Utc>>>,
    },
    Add {
        /// `None` for the inbox, when the server has not told which one it is yet.
        project: Option<Uuid>,
        parent: Option<Uuid>,
        title: String,
        due: Option<NaiveDate>,
    },
    SetTitle(Uuid, String),
    SetDue {
        id: Uuid,
        due: Option<NaiveDate>,
        /// The date before; `None` when the task is not loaded.
        before: Option<Option<NaiveDate>>,
    },
    SetNotes(Uuid, String),
    Move {
        id: Uuid,
        project: Uuid,
        /// The name of `project`, for the message.
        name: String,
        /// The project before; `None` when the task is not loaded.
        before: Option<Uuid>,
    },
    AskDeleteTask {
        id: Uuid,
        title: String,
    },
    Delete(Uuid),
    Reorder(Uuid, Anchor),
    Undo {
        entry: Undo,
        /// Whether no more changes are left to revert after this one.
        last: bool,
    },
    RenameProject(Uuid, String),
    AskDeleteProject {
        id: Uuid,
        name: String,
    },
    DeleteProject {
        id: Uuid,
        name: String,
    },
}

/// A task to select once the data is reloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Select {
    Added(Uuid),
    Moved(Uuid),
}

/// What is left to do once the data is reloaded.
#[derive(Debug)]
#[must_use]
pub struct AfterLoad {
    select: Option<Select>,
    /// Where the user was; the selection is theirs if they have moved on.
    viewpoint: Viewpoint,
}

impl AfterLoad {
    pub fn apply(self, app: &mut App) {
        if !app.still_at(&self.viewpoint) {
            return;
        }
        match self.select {
            Some(Select::Added(id)) => app.select_added(id),
            Some(Select::Moved(id)) => app.select_moved(id),
            None => {}
        }
    }
}

/// What the app remembers of a command while it is on its way.
#[derive(Debug)]
pub struct PendingWrite {
    /// The task whose events are not news, when the command tells; see [`Outcome::written`].
    written: Option<Uuid>,
    /// The add input, closed or emptied as its task goes out, to bring back if adding
    /// fails.
    added: Option<Input>,
    viewpoint: Viewpoint,
    /// The entry an undo took, to put back if it fails, and how many older entries lie
    /// under it.
    undo: Option<(Undo, usize)>,
    /// The task a reorder moves, and where it was before, to put it back if it fails.
    reorder: Option<(Uuid, Option<Anchor>)>,
}

impl PendingWrite {
    /// Whether it moves a task with `J`/`K`.
    pub fn reorders(&self) -> bool {
        self.reorder.is_some()
    }
}

/// Takes note of what `command` is about to do. The add input closes (or, for a subtask,
/// empties) now, so that what is typed next is not mixed with a task on its way.
pub fn begin(app: &mut App, command: &Command) -> PendingWrite {
    PendingWrite {
        written: written_by(command),
        viewpoint: app.viewpoint(),
        added: matches!(command, Command::Add { .. })
            .then(|| app.take_added())
            .flatten(),
        // `prepare` pops this very entry, and nothing runs between the two.
        undo: matches!(command, Command::Undo)
            .then(|| app.undo.last().cloned().map(|e| (e, app.undo.len() - 1)))
            .flatten(),
        // `App::reorder_due` made this very command.
        reorder: matches!(command, Command::Reorder(..))
            .then(|| app.take_reorder_sent())
            .flatten(),
    }
}

/// What a [`Job`] that worked leaves for the app.
#[derive(Debug, Default)]
pub struct Outcome {
    message: Option<String>,
    /// What `u` will revert.
    undo: Option<Undo>,
    /// The task written, when only the server could tell which one.
    written: Option<Uuid>,
    select: Option<Select>,
    /// Ask before deleting a project with tasks, or a task.
    confirm_delete: Option<ConfirmDelete>,
    /// The project is gone.
    left_project: Option<Uuid>,
}

/// A question to ask before deleting, with the tasks counted on the server.
#[derive(Debug)]
struct ConfirmDelete {
    /// The question, as [`Mode::ConfirmDeleteProject`] or [`Mode::ConfirmDeleteTask`].
    ask: Mode,
    /// What to say if the question can no longer be asked.
    dropped: String,
}

// These cross to another thread.
const _: () = {
    const fn sendable<T: Send>() {}
    sendable::<Job>();
    sendable::<Result<Outcome>>();
    sendable::<Load>();
    sendable::<Result<Loaded>>();
};

/// Reads from the app what `command` needs. `edit_notes` opens the editor and returns the
/// notes if they changed.
pub fn prepare(
    app: &mut App,
    command: Command,
    edit_notes: impl FnOnce(&App, Uuid) -> Result<Option<String>>,
) -> Result<Job> {
    Ok(match command {
        Command::Reload => Job::Nothing(None),
        Command::SetDone(id, done) => Job::SetDone {
            id,
            done,
            before: app.task(id).map(|t| t.completed_at),
        },
        Command::Add {
            project,
            parent,
            title,
            due_today,
            due,
        } => Job::Add {
            project: project.or(app.inbox()),
            parent,
            title,
            due: due.or(due_today.then_some(app.today)),
        },
        Command::SetTitle(id, title) => Job::SetTitle(id, title),
        Command::SetDue(id, raw) => {
            let due = parse_due(&raw, app)?;
            set_due(app, id, due)
        }
        Command::SetDueDate(id, date) => set_due(app, id, Some(date)),
        Command::EditNotes(id) => match edit_notes(app, id)? {
            Some(notes) => Job::SetNotes(id, notes),
            None => Job::Nothing(None),
        },
        Command::SetNotes(id, notes) => {
            let task = app
                .task(id)
                .ok_or_else(|| Error::Invalid(fl!("tui-error-task-not-found")))?;
            if notes == task.notes_md {
                Job::Nothing(None)
            } else {
                Job::SetNotes(id, notes)
            }
        }
        Command::Move(id, project) => Job::Move {
            id,
            project,
            name: app.project_name(project).into_owned(),
            before: app.task(id).map(|t| t.project_id),
        },
        Command::AskDeleteTask(id) => Job::AskDeleteTask {
            id,
            title: app
                .task(id)
                .ok_or_else(|| Error::Invalid(fl!("tui-error-task-not-found")))?
                .title
                .clone(),
        },
        Command::Delete(id) => Job::Delete(id),
        Command::Reorder(id, anchor) => Job::Reorder(id, anchor),
        Command::Undo => match app.undo.pop() {
            None => Job::Nothing(Some(fl!("tui-nothing-to-undo"))),
            Some(entry) => Job::Undo {
                entry,
                last: app.undo.is_empty(),
            },
        },
        Command::RenameProject(id, name) => Job::RenameProject(id, name),
        Command::AskDeleteProject(id) => Job::AskDeleteProject {
            id,
            name: app.project_name(id).into_owned(),
        },
        Command::DeleteProject(id) => Job::DeleteProject {
            id,
            name: app.project_name(id).into_owned(),
        },
    })
}

fn set_due(app: &App, id: Uuid, due: Option<NaiveDate>) -> Job {
    Job::SetDue {
        id,
        due,
        before: app.task(id).map(|t| t.due_date),
    }
}

/// Empty clears the date.
fn parse_due(raw: &str, app: &App) -> Result<Option<NaiveDate>> {
    if raw.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(nudo_core::due::parse_due(raw, app.today)?))
}

/// The task whose events are not news: the one the command writes, whatever the route.
/// Only the server can tell the id of a task being added or restored; see
/// [`Outcome::written`]. Every command is listed, so a new one has to say which task it
/// writes.
fn written_by(command: &Command) -> Option<Uuid> {
    match command {
        Command::SetDone(id, _)
        | Command::SetTitle(id, _)
        | Command::SetDue(id, _)
        | Command::SetDueDate(id, _)
        | Command::EditNotes(id)
        | Command::SetNotes(id, _)
        | Command::Move(id, _)
        | Command::Delete(id)
        | Command::Reorder(id, _) => Some(*id),
        // A reload writes nothing, asking only reads, projects are not tasks, and an
        // added or restored task has no id until the server answers.
        Command::Reload
        | Command::AskDeleteTask(_)
        | Command::AskDeleteProject(_)
        | Command::RenameProject(..)
        | Command::DeleteProject(_)
        | Command::Add { .. }
        | Command::Undo => None,
    }
}

impl Job {
    /// Whether the job changes anything on the server. Only then is "Saving" shown for a
    /// slow one and a reload due after it. Asking to delete a project only counts its
    /// tasks, though with none the project goes at once; see [`Outcome::left_project`].
    /// Asking to delete a task only counts its subtasks. Every job is listed, so a new
    /// one has to say whether it writes.
    pub fn writes(&self) -> bool {
        match self {
            Job::Nothing(_) | Job::AskDeleteProject { .. } | Job::AskDeleteTask { .. } => false,
            Job::SetDone { .. }
            | Job::Add { .. }
            | Job::SetTitle(..)
            | Job::SetDue { .. }
            | Job::SetNotes(..)
            | Job::Move { .. }
            | Job::Delete(_)
            | Job::Reorder(..)
            | Job::Undo { .. }
            | Job::RenameProject(..)
            | Job::DeleteProject { .. } => true,
        }
    }

    /// Calls the server.
    #[expect(
        clippy::too_many_lines,
        reason = "one match arm per job kind, each building its outcome inline; Command and Job become one Effect in #420"
    )]
    pub fn run(self, client: &Client) -> Result<Outcome> {
        let message = |text| Outcome {
            message: text,
            ..Default::default()
        };
        match self {
            Job::Nothing(text) => Ok(message(text)),
            Job::SetDone { id, done, before } => {
                let task = if done {
                    client.complete(id, None)?
                } else {
                    client.uncomplete(id)?
                };
                Ok(Outcome {
                    undo: before.map(|completed_at| Undo::Done { id, completed_at }),
                    ..message(Some(undoable(if done {
                        fl!("tui-task-done", title = task.title)
                    } else {
                        fl!("tui-task-reopened", title = task.title)
                    })))
                })
            }
            Job::Add {
                project,
                parent,
                title,
                due,
            } => {
                let project_id = match project {
                    Some(id) => id,
                    None => client.inbox()?.id,
                };
                let task = client.add_task(&NewTask {
                    project_id,
                    parent_id: parent,
                    title,
                    notes_md: String::new(),
                    due_date: due,
                })?;
                Ok(Outcome {
                    written: Some(task.id),
                    select: Some(Select::Added(task.id)),
                    ..message(Some(fl!("tui-task-added", id = task.short_id())))
                })
            }
            Job::SetTitle(id, title) => {
                patch(
                    client,
                    id,
                    TaskPatch {
                        title: Some(title),
                        ..Default::default()
                    },
                )?;
                Ok(Outcome::default())
            }
            Job::SetDue { id, due, before } => {
                patch(
                    client,
                    id,
                    TaskPatch {
                        due_date: Some(due),
                        ..Default::default()
                    },
                )?;
                let Some(before) = before.filter(|before| *before != due) else {
                    return Ok(Outcome::default());
                };
                Ok(Outcome {
                    undo: Some(Undo::Due { id, due: before }),
                    ..message(Some(undoable(match due {
                        Some(date) => fl!("tui-due-set", date = date.to_string()),
                        None => fl!("tui-due-cleared"),
                    })))
                })
            }
            Job::SetNotes(id, notes) => {
                patch(
                    client,
                    id,
                    TaskPatch {
                        notes_md: Some(notes),
                        ..Default::default()
                    },
                )?;
                Ok(message(Some(fl!("tui-notes-saved"))))
            }
            Job::Move {
                id,
                project,
                name,
                before,
            } => {
                patch(
                    client,
                    id,
                    TaskPatch {
                        project_id: Some(project),
                        ..Default::default()
                    },
                )?;
                Ok(Outcome {
                    undo: before
                        .filter(|before| *before != project)
                        .map(|project| Undo::Moved { id, project }),
                    ..message(Some(undoable(fl!("tui-task-moved", project = name))))
                })
            }
            Job::AskDeleteTask { id, title } => ask_delete_task(client, id, title),
            Job::Delete(id) => {
                client.delete_task(id)?;
                Ok(Outcome {
                    undo: Some(Undo::Deleted { id }),
                    ..message(Some(undoable(fl!("tui-task-deleted"))))
                })
            }
            Job::Reorder(id, anchor) => {
                let request = match anchor {
                    Anchor::After(id) => ReorderRequest::after(id),
                    Anchor::Before(id) => ReorderRequest::before(id),
                };
                client.reorder(id, &request)?;
                Ok(Outcome {
                    select: Some(Select::Moved(id)),
                    ..Default::default()
                })
            }
            Job::Undo { entry, last } => {
                let task = entry.revert(client)?;
                Ok(Outcome {
                    written: Some(task.id),
                    select: matches!(entry, Undo::Deleted { .. }).then_some(Select::Added(task.id)),
                    ..message(Some(if last {
                        fl!("tui-undone", what = entry.label())
                    } else {
                        fl!("tui-undone-more", what = entry.label())
                    }))
                })
            }
            Job::RenameProject(id, name) => {
                let project = client.rename_project(id, &RenameProjectRequest { name })?;
                Ok(message(Some(fl!(
                    "tui-project-renamed",
                    name = project.name
                ))))
            }
            Job::AskDeleteProject { id, name } => ask_delete_project(client, id, name),
            Job::DeleteProject { id, name } => delete_project(client, id, &name),
        }
    }
}

/// A job that worked and left nothing in particular.
#[cfg(test)]
pub fn tests_outcome() -> Result<Outcome> {
    Ok(Outcome::default())
}

/// Tells that the change can be taken back.
fn undoable(message: String) -> String {
    fl!("tui-undoable", message = message)
}

fn patch(client: &Client, id: Uuid, patch: TaskPatch) -> Result<Task> {
    client.edit_task(&id.to_string(), &patch)
}

/// Asks before deleting a project with tasks, counted on the server because only part of
/// the completed ones are loaded here. With none there is nothing to lose, so it just goes.
fn ask_delete_project(client: &Client, id: Uuid, name: String) -> Result<Outcome> {
    let count = |status| {
        let filter = TaskFilter {
            project_id: Some(id),
            status,
            ..Default::default()
        };
        client.count_tasks(&filter).map(|count| count.total)
    };
    let (open, completed) = (count(StatusFilter::Open)?, count(StatusFilter::Completed)?);
    if open + completed == 0 {
        return delete_project(client, id, &name);
    }
    Ok(Outcome {
        confirm_delete: Some(ConfirmDelete {
            dropped: fl!("tui-delete-dropped", name = name.as_str()),
            ask: Mode::ConfirmDeleteProject {
                id,
                name,
                open,
                completed,
            },
        }),
        ..Default::default()
    })
}

/// Always asks before deleting a task, saying how many subtasks go with it. They are
/// counted on the server, as only part of the completed ones are loaded here.
fn ask_delete_task(client: &Client, id: Uuid, title: String) -> Result<Outcome> {
    let count = |status| {
        let filter = TaskFilter {
            parent_id: Some(id),
            status,
            ..Default::default()
        };
        client.count_tasks(&filter).map(|count| count.total)
    };
    let (open, completed) = (count(StatusFilter::Open)?, count(StatusFilter::Completed)?);
    Ok(Outcome {
        confirm_delete: Some(ConfirmDelete {
            dropped: fl!("tui-delete-dropped", name = title.as_str()),
            ask: Mode::ConfirmDeleteTask {
                id,
                title,
                open,
                completed,
            },
        }),
        ..Default::default()
    })
}

fn delete_project(client: &Client, id: Uuid, name: &str) -> Result<Outcome> {
    client.delete_project(id)?;
    Ok(Outcome {
        message: Some(fl!("tui-project-deleted", name = name)),
        left_project: Some(id),
        ..Default::default()
    })
}

/// Whether a failed job may have gone through all the same: it wrote, and the server was
/// reached but its answer never came or made no sense.
pub fn outcome_unknown(why: &Error, writes: bool) -> bool {
    writes && matches!(why, Error::Transport(_))
}

/// The reason to show for a failed job.
fn reason(why: &Error, writes: bool) -> String {
    if outcome_unknown(why, writes) {
        fl!("tui-write-no-answer")
    } else {
        why.localized()
    }
}

/// Why a write failed, for someone who no longer has the input it came from: the text of
/// a task that could not be added goes with it.
pub fn failure(pending: &PendingWrite, why: &Error, writes: bool) -> String {
    let reason = reason(why, writes);
    match &pending.added {
        Some(added) => fl!(
            "tui-error-add-failed",
            title = added.text.as_str(),
            error = reason
        ),
        None => reason,
    }
}

/// Writes to the app what a job left. A job that failed may have gone through, so what
/// [`PendingWrite`] says it wrote counts anyway. Returns what follows the reload, or `None` when
/// the job failed or changed nothing (`writes` is [`Job::writes`]) and no reload is due.
pub fn finish(
    app: &mut App,
    pending: PendingWrite,
    result: Result<Outcome>,
    writes: bool,
) -> Option<AfterLoad> {
    // Noted before the reload, and the events of this write are read after it.
    let written = pending
        .written
        .or(result.as_ref().ok().and_then(|outcome| outcome.written));
    if let Some(id) = written {
        let now = std::time::Instant::now();
        app.note_own_write(id, now);
        if result.is_ok() {
            app.note_confirmed_write(id, now);
        }
    }
    let outcome = match result {
        Ok(outcome) => outcome,
        Err(e) => {
            // The task goes back on screen, unless the move may have gone through: the
            // reload that follows shows where it is.
            if let Some((id, saved)) = pending.reorder
                && !outcome_unknown(&e, writes)
            {
                app.revert_reorder(id, saved);
            }
            // The failed undo can be tried again.
            if let Some((entry, depth)) = pending.undo.clone() {
                app.restore_undo(entry, depth);
            }
            let restored = pending
                .added
                .as_ref()
                .is_some_and(|added| app.restore_added(added, &pending.viewpoint));
            let why = if restored {
                reason(&e, writes)
            } else {
                failure(&pending, &e, writes)
            };
            app.set_status(why, true);
            return None;
        }
    };
    if let Some(ConfirmDelete { ask, dropped }) = outcome.confirm_delete {
        if app.mode == Mode::Normal && app.still_at(&pending.viewpoint) {
            app.mode = ask;
        } else {
            // Help, search or another view took the place of the dialog: say so, or the
            // deletion that was asked for vanishes without a word.
            app.set_status(dropped, false);
        }
    }
    let left_project = outcome.left_project;
    if let Some(id) = left_project {
        app.leave_project(id);
    }
    if let Some(entry) = outcome.undo {
        app.push_undo(entry);
    }
    // A plain reload keeps the message set by the key that asked for it.
    if let Some(message) = outcome.message {
        app.set_status(message, false);
    }
    // A job that only read leaves the data as it was, unless it found nothing to ask
    // about and deleted the project.
    if !writes && left_project.is_none() {
        return None;
    }
    Some(AfterLoad {
        select: outcome.select,
        viewpoint: pending.viewpoint,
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
    since: Option<DateTime<Utc>>,
    /// The page of older completed tasks, if they are showing.
    older_limit: Option<u64>,
    /// The project of the view, which that page is limited to, if there is a page.
    project: Option<Uuid>,
}

/// What a search asks for: every task on the server, whatever `c` shows, of the project
/// of the view or of all of them. `/search` can't express the Today view, so the app
/// applies the rule of the view to the results, and no `limit` fits here for the same
/// reason. Two equal searches bring the same.
#[derive(Debug, Clone, PartialEq)]
pub struct Search {
    query: String,
    project: Option<Uuid>,
}

impl Search {
    /// The search the app needs now, if any.
    pub fn of(app: &App) -> Option<Self> {
        let query = app.filter.trim();
        (!query.is_empty()).then(|| Search {
            query: query.to_string(),
            project: Self::project_of(app.view),
        })
    }

    fn project_of(view: View) -> Option<Uuid> {
        match view {
            View::Project(id) => Some(id),
            _ => None,
        }
    }

    /// Whether its results are the ones of `view`. The global views share them.
    pub fn covers_view(&self, view: View) -> bool {
        self.project == Self::project_of(view)
    }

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
pub fn subtasks(client: &Client, id: Uuid) -> Result<Vec<Task>> {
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
}

impl Load {
    /// The reload the app needs now.
    pub fn of(app: &App) -> Self {
        let older_limit = (app.done == CompletedFilter::All).then_some(app.older_limit);
        Load {
            ensure_inbox: app.inbox().is_none(),
            today: app.today,
            since: app
                .yesterday()
                .and_hms_opt(0, 0, 0)
                .and_then(|t| t.and_local_timezone(Local).earliest())
                .map(|t| t.to_utc()),
            older_limit,
            project: match app.view {
                View::Project(id) if older_limit.is_some() => Some(id),
                _ => None,
            },
        }
    }

    pub fn run(&self, client: &Client) -> Result<Loaded> {
        if self.ensure_inbox {
            client.inbox()?;
        }
        let projects = client.projects(Some(self.today))?;
        let mut tasks = client.tasks(&TaskFilter {
            status: StatusFilter::All,
            completed_since: self.since,
            ..Default::default()
        })?;
        let mut older_count = TaskCount::default();
        if let Some(since) = self.since {
            let mut older = TaskFilter {
                status: StatusFilter::Completed,
                completed_before: Some(since),
                ..Default::default()
            };
            older_count = client.count_tasks(&older)?;
            if let Some(limit) = self.older_limit {
                older.project_id = self.project;
                older.limit = Some(limit);
                tasks.extend(client.tasks(&older)?);
            }
        }
        Ok(Loaded {
            projects,
            tasks,
            older: older_count,
            paths: client.project_paths(&nudo_core::machine_name()).ok(),
        })
    }
}

impl Loaded {
    #[cfg(test)]
    pub fn of(projects: Vec<ProjectSummary>, tasks: Vec<Task>) -> Self {
        Loaded {
            projects,
            tasks,
            older: TaskCount::default(),
            paths: None,
        }
    }

    /// With this count of older completed tasks, as the server answers it.
    #[cfg(test)]
    pub fn with_older(self, older: TaskCount) -> Self {
        Loaded { older, ..self }
    }

    pub fn apply(self, app: &mut App) {
        app.older = self.older;
        app.older_page_ended();
        if let Some(paths) = self.paths {
            app.set_paths(paths);
        }
        app.set_data(self.projects, self.tasks);
    }
}
