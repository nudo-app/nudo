//! What the TUI asks of the outside world, as one [`Effect`] that a key handler makes with
//! everything it needs already read from the app, and what a search asks for
//! ([`Search`]). Only the data lives here, with what can be told from it alone: the
//! constructors that read the app are in `app/effects.rs` and `app/search.rs`, and what
//! calls the server is in `runtime/effect.rs` (ADR 0035).

use chrono::{NaiveDate, NaiveTime};
use nudo_core::api::{Anchor, SetStages, UpdateLabel};
use nudo_core::model::{CommentId, LabelId, ProjectId, StageId, Task, TaskId};

use super::links::OpenUrl;
use super::undo::Undo;

/// What the user answers to an invitation, with what the popup showed of it: accepting
/// sends these `keys` and no others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub accept: bool,
    pub project: ProjectId,
    pub name: String,
    pub keys: Vec<String>,
}

/// What `$VISUAL`/`$EDITOR` opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InEditor {
    /// The notes of a task.
    Notes(TaskId),
    /// The body of a comment of the open task.
    Comment(CommentId),
}

/// What a change of the due date does to the time of the day (ADR 0054).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueTime {
    /// Only the date changes (postponing, "today"): the task keeps its time.
    Keep,
    /// The date field writes the whole value: this time, or none.
    Set(Option<NaiveTime>),
}

/// A change of the due date of a task edited in its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueChange {
    Set(NaiveDate),
    /// Clears the date, and the time with it.
    Clear,
}

impl DueChange {
    /// The date to write: `None` clears it.
    pub fn date(self) -> Option<NaiveDate> {
        match self {
            Self::Set(date) => Some(date),
            Self::Clear => None,
        }
    }
}

/// Where a range of tasks goes, with the name to tell it by.
#[derive(Debug, Clone, PartialEq)]
pub enum MoveTo {
    /// To another project.
    Project { id: ProjectId, name: String },
    /// Under a task, or out to the top level of their project with `None`.
    Parent {
        id: Option<TaskId>,
        /// The title of the parent, for the message.
        name: Option<String>,
    },
}

/// Work the TUI asks of the outside world, with everything it needs read from the app
/// when it was made. The input queue carries out `Reload` and `EditInEditor` itself, and
/// the event loop `Upgrade` and `Relaunch`; every other variant goes to the worker, which runs it through
/// `client.rs`.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Reload,
    /// The yes to the question before opening a file link: the app leaves the address for
    /// the opener itself, so the question's answer never goes further.
    OpenLink(OpenUrl),
    /// Opens the notes or the comment in `$VISUAL`/`$EDITOR`, which needs the terminal: a
    /// `SetNotes` or an `EditComment` follows if the text changed.
    EditInEditor(InEditor),
    /// Updates nudo and nudod with `nudo upgrade` and starts nudo again (ADR 0167). It needs
    /// the terminal, so the event loop carries it out, once every write before it is safe.
    Upgrade,
    /// Starts nudo again, without updating it, for the binary on disk is already the new one
    /// (ADR 0167). Carried out like [`Effect::Upgrade`].
    Relaunch,
    /// Accepts or declines an invitation to a project.
    AnswerInvitation(Answer),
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
        /// The names of the labels the task is created with.
        labels: Vec<String>,
    },
    SetTitle(TaskId, String),
    /// Sets the stage of the task, or clears it with `None`. `u` does not undo it: `o` does.
    SetStage {
        id: TaskId,
        stage: Option<StageId>,
        /// The reference of a linked issue still open on the forge, when a `ready` task
        /// goes back to `open`: the footer names it, and the write goes ahead.
        issue: Option<String>,
    },
    /// Sets the stage of each task of a range, in list order, which stops at the first that
    /// fails. `u` does not undo it: `o` does. `skipped` tasks were left as they were, and the
    /// footer says so.
    SetStageMany {
        tasks: Vec<(TaskId, Option<StageId>)>,
        skipped: usize,
    },
    /// `None` clears the date, and the time with it.
    SetDue {
        id: TaskId,
        due: Option<NaiveDate>,
        /// What happens to the time of the day.
        time: DueTime,
        /// The task as the app had it, as for `SetDone`.
        before: Option<Task>,
    },
    /// The notes, saved as they are, if they are still the ones the editing started from.
    SetNotes {
        id: TaskId,
        notes: String,
        /// The [`nudo_core::model::notes_hash`] of the notes the editing opened over: the
        /// server refuses the write if they are not those any more. `None` when it is not
        /// known, which writes without checking.
        base: Option<String>,
        /// Who writes them, as resolved on the client, for their history; blank sends none.
        author: String,
    },
    Move {
        id: TaskId,
        project: ProjectId,
        /// The name of `project`, for the message.
        name: String,
        /// The task as the app had it, as for `SetDone`.
        before: Option<Task>,
    },
    /// Moves the task under `parent`, or out to the top level of its project with `None`.
    Reparent {
        id: TaskId,
        parent: Option<TaskId>,
        /// The title of `parent`, for the message.
        name: Option<String>,
        /// The task as the app had it, as for `SetDone`.
        before: Option<Task>,
    },
    /// Moves the tasks of a range, in the order given, which they keep at the destination.
    /// It stops at the first that fails. `u` takes all back at once ([`Undo::Many`]).
    MoveMany {
        /// Each task with the task as the app had it, as for `SetDone`.
        tasks: Vec<(TaskId, Option<Task>)>,
        to: MoveTo,
    },
    /// Lists the labels of the project of the tasks, to choose theirs: one task, or the
    /// tasks of a range, in list order.
    AskLabels {
        ids: Vec<TaskId>,
        project: ProjectId,
    },
    /// Lists the labels of a project, with how many open tasks carry each, for the buttons
    /// below the new-task input; `None` is the inbox. It changes nothing.
    AskProjectLabels {
        project: Option<ProjectId>,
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
    /// Puts the labels `add` on each task of a range and takes `remove` off, by name, in
    /// list order, leaving their other labels as they are. It stops at the first that fails.
    /// `u` takes back what was done at once ([`Undo::Many`]).
    SetLabelsMany {
        /// Each task with the task as the app had it, as for `SetDone`.
        tasks: Vec<(TaskId, Option<Task>)>,
        add: Vec<String>,
        remove: Vec<String>,
    },
    /// What a task edited in its own row of the list changed, in one write:
    /// only what differs from the task is set.
    EditTask {
        id: TaskId,
        title: Option<String>,
        /// The new date, or `None` for the date to stay as it is. The time is kept when
        /// the date changes, and cleared with the date.
        due: Option<DueChange>,
        add_labels: Vec<String>,
        remove_labels: Vec<String>,
        /// The task as the app had it, as for `SetDone`.
        before: Option<Task>,
    },
    /// Counts the subtasks of a task, to ask before deleting it.
    AskDeleteTask {
        id: TaskId,
        title: String,
    },
    Delete(TaskId),
    /// Counts the subtasks of the tasks of a marked range, to ask once before deleting them
    /// together. They are top-level tasks, in list order.
    AskDeleteTasks {
        ids: Vec<TaskId>,
    },
    /// Deletes the tasks of a marked range, one call each, in list order. One `u` brings
    /// them all back.
    DeleteMany(Vec<TaskId>),
    /// Adds a comment to the task. `u` does not take it back.
    AddComment {
        id: TaskId,
        /// Who writes it, as resolved on the client (ADR 0040).
        author: String,
        body: String,
        /// The comment of the task it replies to, when it does (ADR 0103).
        reply_to: Option<CommentId>,
        /// The task is `ready`: the footer suggests `o` to send it back to `open`.
        ready: bool,
        /// Answering it closes the last open question of a `needs-input` task, which the
        /// server sends to `open`: the footer says so.
        released: bool,
    },
    /// Replaces the body of a comment. `u` does not take it back.
    EditComment {
        id: CommentId,
        body: String,
    },
    /// Deletes a comment for good, after asking.
    DeleteComment(CommentId),
    /// Makes `task` depend on `depends_on`. `u` does not take it back.
    AddDependency {
        task: TaskId,
        depends_on: TaskId,
    },
    /// Stops `task` depending on `depends_on`, after asking. `u` does not take it back.
    RemoveDependency {
        task: TaskId,
        depends_on: TaskId,
    },
    /// Places the task right next to a sibling.
    Reorder(TaskId, Anchor),
    /// Reverts `entry`, already taken off what `u` can revert ([`crate::tui::app::Session::undo`]).
    Undo {
        entry: Undo,
        /// Whether no more changes are left to revert after this one.
        last: bool,
    },
    RenameProject(ProjectId, String),
    /// Replaces the stages of a project with the list of the request, moving the tasks of
    /// the stages that go where it says (ADR 0112), from the Factory tab. `u` does not take it
    /// back.
    SetStages {
        project: ProjectId,
        set: SetStages,
    },
    /// Renames or recolours the label `id`, called `name` now, from the Labels tab (ADR 0144).
    /// `u` does not take it back.
    UpdateLabel {
        id: LabelId,
        name: String,
        patch: UpdateLabel,
    },
    /// Deletes the label `id`, called `name`, taking it off its tasks, after asking. `u` does
    /// not take it back.
    DeleteLabel {
        id: LabelId,
        name: String,
    },
    /// Counts the tasks of a project, to ask before deleting them with it.
    AskDeleteProject {
        id: ProjectId,
        name: String,
    },
    DeleteProject {
        id: ProjectId,
        name: String,
    },
    /// Writes one setting of the dashboard's settings tab to the config file. It touches
    /// no server: the TUI takes the new value in when the watcher reloads the file.
    SaveSetting {
        key: &'static str,
        value: String,
    },
    /// Saves the server URL typed in the settings tab once the server there has answered as
    /// a nudo. It touches no server of the app: only the one being checked.
    SaveServer {
        url: String,
    },
    /// Makes the remote server `url`, one of those kept, the server once it has answered as a
    /// nudo with its own token (ADR 0124). The Server row's arrows send it, so a refusal is
    /// not given back in an input.
    SwitchServer {
        url: String,
    },
    /// Makes the server a local nudod, which nudo starts when it needs it. Every remote server
    /// stays kept (ADR 0124).
    UseLocalServer,
    /// Removes the remote server `url`, and its token, from the config file: only from this
    /// device. If it was the server in use, the server becomes the local nudod.
    RemoveRemote {
        url: String,
    },
    /// Saves the backups directory typed in the settings tab once the folder takes a file, and restarts the local nudod so it reads it. Empty goes back to the default.
    SaveBackupDir {
        dir: String,
    },
    /// Restarts the local nudod to read the settings saved in the tab, once the
    /// last of them is a second old.
    RestartLocalServer,
}

impl Effect {
    /// Whether the effect changes anything on the server. Only then is "Saving" shown for
    /// a slow one and a reload due after it. Asking to delete a project only counts its
    /// tasks, though with none the project goes at once; see
    /// [`EffectResult::left_project`](crate::tui::runtime::effect::EffectResult::left_project).
    /// Asking to delete a task only counts its subtasks. The input queue carries out a
    /// reload and the editor itself. Every effect is listed, so a new one has to say whether
    /// it writes. A saved setting goes to the config file, not the server.
    pub fn writes(&self) -> bool {
        match self {
            Self::Reload
            | Self::OpenLink(_)
            | Self::EditInEditor(_)
            | Self::Upgrade
            | Self::Relaunch
            | Self::AskDeleteProject { .. }
            | Self::AskDeleteTask { .. }
            | Self::AskDeleteTasks { .. }
            | Self::AskLabels { .. }
            | Self::AskProjectLabels { .. }
            | Self::SaveSetting { .. }
            | Self::SaveServer { .. }
            | Self::SwitchServer { .. }
            | Self::UseLocalServer
            | Self::RemoveRemote { .. }
            | Self::SaveBackupDir { .. }
            | Self::RestartLocalServer => false,
            Self::AnswerInvitation(_)
            | Self::SetDone { .. }
            | Self::SetLabels { .. }
            | Self::SetLabelsMany { .. }
            | Self::EditTask { .. }
            | Self::Add { .. }
            | Self::SetTitle(..)
            | Self::SetStage { .. }
            | Self::SetStageMany { .. }
            | Self::SetDue { .. }
            | Self::SetNotes { .. }
            | Self::Move { .. }
            | Self::Reparent { .. }
            | Self::MoveMany { .. }
            | Self::DeleteMany(_)
            | Self::Delete(_)
            | Self::AddComment { .. }
            | Self::EditComment { .. }
            | Self::DeleteComment(_)
            | Self::AddDependency { .. }
            | Self::RemoveDependency { .. }
            | Self::Reorder(..)
            | Self::Undo { .. }
            | Self::RenameProject(..)
            | Self::SetStages { .. }
            | Self::UpdateLabel { .. }
            | Self::DeleteLabel { .. }
            | Self::DeleteProject { .. } => true,
        }
    }
}

/// What a search asks for: every task on the server, whatever `c` shows, of the project
/// of the view or of all of them. `/search` can't express the Today view, so the app
/// applies the rule of the view to the results, and no `limit` fits here for the same
/// reason. Two equal searches bring the same.
#[derive(Debug, Clone, PartialEq)]
pub struct Search {
    pub(in crate::tui) query: String,
    pub(in crate::tui) project: Option<ProjectId>,
}
