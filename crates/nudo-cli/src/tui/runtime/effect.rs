//! The work the TUI asks of the outside world, as one [`Effect`] that a key handler makes
//! with everything it needs already read from the app. The worker runs it through
//! `client.rs` with [`Effect::run`], which needs no [`App`], and brings back a typed
//! [`EffectResult`] with no text in it; [`super::write`] takes note of the effect before
//! it goes, and applies the result and puts it into words on the main thread. A reload
//! works the same way, with [`Load`].

use chrono::{DateTime, Local, NaiveDate, Utc};
use nudo_core::api::{Anchor, RenameProjectRequest, ReorderRequest};
use nudo_core::model::{
    CommentId, NewTask, ProjectId, ProjectPath, ProjectSummary, Rgb, StatusFilter, Task, TaskCount,
    TaskFilter, TaskId, TaskPatch,
};

use crate::client::Client;
use crate::error::Result;
use crate::tui::app::undo::{Field, Undo};
use crate::tui::app::{App, CompletedFilter, View};

/// Work the TUI asks of the outside world, with everything it needs read from the app
/// when it was made. The input queue carries out `Reload` and `EditNotesInEditor` itself;
/// every other variant goes to the worker, which runs it through `client.rs`.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Reload,
    /// Opens the notes in `$VISUAL`/`$EDITOR`, which needs the terminal: a `SetNotes`
    /// follows if they changed.
    EditNotesInEditor(TaskId),
    SetDone {
        id: TaskId,
        done: bool,
        /// The task as the app had it; `None` when it is not loaded, and then there is
        /// nothing for `u` to revert.
        before: Option<Task>,
    },
    Add {
        /// `None` for the inbox, when the server has not told which one it is yet.
        project: Option<ProjectId>,
        parent: Option<TaskId>,
        title: String,
        due: Option<NaiveDate>,
    },
    SetTitle(TaskId, String),
    /// `None` clears the date.
    SetDue {
        id: TaskId,
        due: Option<NaiveDate>,
        /// The task as the app had it, as for `SetDone`.
        before: Option<Task>,
    },
    /// The notes, saved as they are.
    SetNotes(TaskId, String),
    Move {
        id: TaskId,
        project: ProjectId,
        /// The name of `project`, for the message.
        name: String,
        /// The task as the app had it, as for `SetDone`.
        before: Option<Task>,
    },
    /// Lists the labels of the task's project, to choose the task's.
    AskLabels {
        id: TaskId,
        project: ProjectId,
    },
    /// Puts the labels `add` on the task and takes `remove` off it, by name. A name that
    /// has no label in its project yet gets one.
    SetLabels {
        id: TaskId,
        add: Vec<String>,
        remove: Vec<String>,
        /// The task as the app had it, as for `SetDone`.
        before: Option<Task>,
    },
    /// Counts the subtasks of a task, to ask before deleting it.
    AskDeleteTask {
        id: TaskId,
        title: String,
    },
    Delete(TaskId),
    /// Adds a comment to the task. `u` does not take it back.
    AddComment {
        id: TaskId,
        body: String,
    },
    /// Deletes a comment for good, after asking.
    DeleteComment(CommentId),
    /// Places the task right next to a sibling.
    Reorder(TaskId, Anchor),
    /// Reverts `entry`, already taken off what `u` can revert ([`crate::tui::app::Session::undo`]).
    Undo {
        entry: Undo,
        /// Whether no more changes are left to revert after this one.
        last: bool,
    },
    RenameProject(ProjectId, String),
    /// Counts the tasks of a project, to ask before deleting them with it.
    AskDeleteProject {
        id: ProjectId,
        name: String,
    },
    DeleteProject {
        id: ProjectId,
        name: String,
    },
}

/// A task to select once the data is reloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Select {
    Added(TaskId),
    Moved(TaskId),
    /// Not a task to select: the end of this one, where its new comment is, comes in sight
    /// if it is still open.
    Commented(TaskId),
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
    /// The project is gone.
    pub left_project: Option<ProjectId>,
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
    DueSet(NaiveDate),
    DueCleared,
    NotesSaved,
    Commented,
    CommentDeleted,
    LabelsSaved,
    /// The label of this name was taken off the task, and nothing else changed.
    LabelRemoved(String),
    /// Moved to the project of this name.
    Moved(String),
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
    /// Marks the task `id` done or not done.
    pub fn set_done(app: &App, id: TaskId, done: bool) -> Self {
        Self::SetDone {
            id,
            done,
            before: app.task(id).cloned(),
        }
    }

    /// Sets the due date of the task `id`, or clears it with `None`.
    pub fn set_due(app: &App, id: TaskId, due: Option<NaiveDate>) -> Self {
        Self::SetDue {
            id,
            due,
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

    /// Moves the task `id` to `project`.
    pub fn move_to(app: &App, id: TaskId, project: ProjectId) -> Self {
        Self::Move {
            id,
            project,
            name: app.project_name(project).into_owned(),
            before: app.task(id).cloned(),
        }
    }

    /// Whether the effect changes anything on the server. Only then is "Saving" shown for
    /// a slow one and a reload due after it. Asking to delete a project only counts its
    /// tasks, though with none the project goes at once; see
    /// [`EffectResult::left_project`]. Asking to delete a task only counts its subtasks.
    /// The input queue carries out a reload and the editor itself. Every effect is listed,
    /// so a new one has to say whether it writes.
    pub fn writes(&self) -> bool {
        match self {
            Self::Reload
            | Self::EditNotesInEditor(_)
            | Self::AskDeleteProject { .. }
            | Self::AskDeleteTask { .. }
            | Self::AskLabels { .. } => false,
            Self::SetDone { .. }
            | Self::SetLabels { .. }
            | Self::Add { .. }
            | Self::SetTitle(..)
            | Self::SetDue { .. }
            | Self::SetNotes(..)
            | Self::Move { .. }
            | Self::Delete(_)
            | Self::AddComment { .. }
            | Self::DeleteComment(_)
            | Self::Reorder(..)
            | Self::Undo { .. }
            | Self::RenameProject(..)
            | Self::DeleteProject { .. } => true,
        }
    }

    /// Calls the server. Every effect is listed, so a new one has to say what it does.
    /// What `u` reverts is the field the effect asked to change, from the task before to
    /// the task the server answers with ([`Undo::between`]).
    pub fn run(self, client: &Client) -> Result<EffectResult> {
        match self {
            // Never sent: the input queue carries them out on the main thread.
            Self::Reload | Self::EditNotesInEditor(_) => Ok(EffectResult::default()),
            Self::SetDone { id, done, before } => set_done(client, id, done, before),
            Self::Add {
                project,
                parent,
                title,
                due,
            } => add(client, project, parent, title, due),
            Self::SetTitle(id, title) => {
                edit(client, id, |patch| patch.title = Some(title))?;
                Ok(EffectResult::default())
            }
            Self::SetDue { id, due, before } => set_due(client, id, due, before),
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
            Self::AskLabels { id, project } => ask_labels(client, id, project),
            Self::SetLabels {
                id,
                add,
                remove,
                before,
            } => set_labels(client, id, add, remove, before),
            Self::AskDeleteTask { id, title } => ask_delete(client, Deleting::Task(id), title),
            Self::Delete(id) => delete(client, id),
            Self::AddComment { id, body } => {
                client.add_comment(&id.to_string(), &body)?;
                Ok(EffectResult {
                    select: Some(Select::Commented(id)),
                    ..feedback(Feedback::Commented)
                })
            }
            Self::DeleteComment(id) => {
                client.delete_comment(&id.to_string())?;
                Ok(feedback(Feedback::CommentDeleted))
            }
            Self::Reorder(id, anchor) => reorder(client, id, anchor),
            Self::Undo { entry, last } => revert(client, entry, last),
            Self::RenameProject(id, name) => rename_project(client, id, name),
            Self::AskDeleteProject { id, name } => ask_delete(client, Deleting::Project(id), name),
            Self::DeleteProject { id, name } => delete_project(client, id, name),
        }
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
) -> Result<EffectResult> {
    // The inbox, if the app did not know it yet.
    let project_id = project.map_or_else(|| client.inbox().map(|p| p.id), Ok)?;
    let task = client.add_task(&NewTask {
        project_id,
        parent_id: parent,
        title,
        notes_md: String::new(),
        due_date: due,
        labels: Vec::new(),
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
    before: Option<Task>,
) -> Result<EffectResult> {
    let task = edit(client, id, |patch| patch.due_date = Some(due))?;
    let said = due.map_or(Feedback::DueCleared, Feedback::DueSet);
    let undo = undo(Field::Due, before, &task);
    // Only a date that changed is told.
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

fn ask_labels(client: &Client, task: TaskId, project: ProjectId) -> Result<EffectResult> {
    let labels = client.labels(project)?;
    Ok(EffectResult {
        pick_labels: Some(LabelChoices {
            task,
            labels: labels
                .into_iter()
                .map(|summary| (summary.label.name, summary.label.color))
                .collect(),
        }),
        ..Default::default()
    })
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
    let task = entry.revert(client)?;
    Ok(EffectResult {
        select: matches!(entry, Undo::Deleted { .. }).then_some(Select::Added(task.id)),
        ..feedback(Feedback::Undone {
            what: entry,
            more: !last,
        })
    })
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
}

/// What a search asks for: every task on the server, whatever `c` shows, of the project
/// of the view or of all of them. `/search` can't express the Today view, so the app
/// applies the rule of the view to the results, and no `limit` fits here for the same
/// reason. Two equal searches bring the same.
#[derive(Debug, Clone, PartialEq)]
pub struct Search {
    query: String,
    project: Option<ProjectId>,
}

impl Search {
    /// The search the app needs now, if any.
    pub fn of(app: &App) -> Option<Self> {
        let query = app.search().filter().trim();
        (!query.is_empty()).then(|| Self {
            query: query.to_string(),
            project: Self::project_of(app.list().view()),
        })
    }

    /// A search for `query` in `view`, as [`Self::of`] makes it.
    #[cfg(test)]
    pub fn new(query: &str, view: View) -> Self {
        Self {
            query: query.into(),
            project: Self::project_of(view),
        }
    }

    fn project_of(view: View) -> Option<ProjectId> {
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
        Ok(Loaded {
            projects,
            tasks,
            older: older_count,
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
    }
}
