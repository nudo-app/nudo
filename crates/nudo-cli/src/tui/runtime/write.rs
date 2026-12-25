//! The main-thread side of an [`Effect`]: what the app remembers of it while it is on its
//! way ([`begin`], [`PendingWrite`]), and what it does with the [`EffectResult`] once the
//! worker has run it ([`finish`]). The notes and comments edited in the editor are read here
//! too, as the editor needs the terminal ([`from_editor`]).
//!
//! Every text about a write is put into words here, on the main thread, from the typed
//! result: what it did ([`feedback_text`]), why it failed ([`failure`]), and what is left
//! untold when the session ends ([`parting_message`]). The worker builds none.

use chrono::{NaiveDate, NaiveTime};
use nudo_core::api::Anchor;
use nudo_core::model::{StageId, Task, TaskId};
use nudo_core::text::escape_line;

use super::effect::{
    ConfirmDelete, Deleting, EffectResult, Feedback, LabelChoices, LabelEdit, Select,
};
use crate::autostart::Applied;
use crate::error::{Error, Result};
use crate::tui::app::drafts::DraftKey;
use crate::tui::app::{App, Input, InputKind, Modal, Viewpoint};
use crate::tui::components::confirm::Confirm;
use crate::tui::components::label_picker::LabelPicker;
use crate::tui::shared::dates;
use crate::tui::shared::effect::{Effect, InEditor};
use crate::tui::shared::settings::Setting;
use crate::tui::shared::undo::Undo;
use crate::tui::update::delete_question;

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
            Some(Select::Reparented(id)) => {
                if let Some(parent) = app.task(id).and_then(|t| t.parent_id) {
                    app.unfold_subtasks(parent);
                }
                app.select_moved(id);
            }
            Some(Select::Commented(id, comment)) => app.highlight_new_comment(id, comment),
            None => {}
        }
    }
}

/// What the app remembers of an effect while it is on its way.
#[derive(Debug)]
pub struct PendingWrite {
    /// The add input, closed as its task goes out, to bring back if adding fails.
    added: Option<Input>,
    viewpoint: Viewpoint,
    /// The entry an undo took, to put back if it fails, and how many older entries lie
    /// under it.
    undo: Option<(Undo, usize)>,
    /// The task a reorder moves, and where it was before, to put it back if it fails.
    reorder: Option<(TaskId, Option<Anchor>)>,
    /// The draft of the text this write sends: dropped when it succeeds, kept when it fails.
    draft: Option<DraftKey>,
    /// The text a settings save sends, to type again in its input if it is refused.
    retype: Option<(InputKind, String)>,
}

impl PendingWrite {
    /// Whether it moves a task with `J`/`K`.
    pub fn reorders(&self) -> bool {
        self.reorder.is_some()
    }
}

/// Takes note of what `effect` is about to do. The add input closes now, so that what is typed next is not mixed with a task on its way.
pub fn begin(app: &mut App, effect: &Effect) -> PendingWrite {
    PendingWrite {
        viewpoint: app.viewpoint(),
        added: matches!(effect, Effect::Add { .. })
            .then(|| app.take_added())
            .flatten(),
        // The key took this very entry off the stack, and nothing ran between the two.
        undo: match effect {
            Effect::Undo { entry, .. } => Some((entry.clone(), app.session().undo().len())),
            _ => None,
        },
        // `App::reorder_due` made this very effect.
        reorder: matches!(effect, Effect::Reorder(..))
            .then(|| app.take_reorder_sent())
            .flatten(),
        draft: DraftKey::of_effect(effect),
        retype: match effect {
            Effect::SaveServer { url } => Some((InputKind::ServerUrl, url.clone())),
            Effect::SaveBackupDir { dir } => Some((InputKind::BackupDir, dir.clone())),
            Effect::SaveSetting { key, value } if *key == Setting::Author.key() => {
                Some((InputKind::Author, value.clone()))
            }
            Effect::SaveSetting { key, value } => Setting::of_key(key)
                .filter(|setting| setting.is_number())
                .map(|setting| (InputKind::BackupNumber(setting), value.clone())),
            _ => None,
        },
    }
}

/// Opens `what` in the editor with `edit`, and returns the effect that saves it if it
/// changed. The editor adds a trailing newline to a comment, as the input would not: it
/// is trimmed, and nothing is sent for a blank or unchanged comment. Why the editor
/// failed goes to the footer.
pub fn from_editor(
    app: &mut App,
    what: InEditor,
    edit: impl FnOnce(&App, InEditor) -> Result<Option<String>>,
) -> Option<Effect> {
    if let InEditor::Notes(id) = what {
        // The editor opens the notes on screen, so the save is checked against them.
        app.open_notes_base(id, true);
    }
    match edit(app, what) {
        Ok(text) => text
            .and_then(|text| match what {
                InEditor::Notes(id) => Some(Effect::set_notes(app, id, text)),
                InEditor::Comment(id) => app.comment_edit(id, text.trim_end().to_owned()),
            })
            // The editor's text is kept like an input's, until the write succeeds.
            .inspect(|effect| match effect {
                Effect::SetNotes { id, notes, .. } => {
                    app.store_draft(DraftKey::Notes(*id), notes.clone());
                }
                Effect::EditComment { id, body } => {
                    app.store_draft(DraftKey::EditComment(*id), body.clone());
                }
                _ => {}
            }),
        Err(e) => {
            app.set_status(e.localized(), true);
            None
        }
    }
}

/// Whether a failed effect may have gone through all the same: it wrote, and the server was
/// reached but its answer never came or made no sense.
pub fn outcome_unknown(why: &Error, writes: bool) -> bool {
    writes && matches!(why, Error::Transport(_))
}

/// The reason to show for a failed effect.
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
            title = added.field.text(),
            error = reason
        ),
        None => reason,
    }
}

/// Writes to the app what an effect left, and tells it in the footer. Returns what follows
/// the reload, or `None` when the effect failed or changed nothing (`writes` is
/// [`Effect::writes`]) and no reload is due.
pub fn finish(
    app: &mut App,
    pending: &PendingWrite,
    result: Result<EffectResult>,
    writes: bool,
) -> Option<AfterLoad> {
    let result = match result {
        Ok(result) => result,
        Err(e) => {
            failed(app, pending, &e, writes);
            return None;
        }
    };
    if let Some(key) = pending.draft {
        app.drop_draft(key);
    }
    if let Some(confirm) = result.confirm_delete {
        ask_or_tell_dropped(app, pending, confirm);
    }
    if let Some(choices) = result.pick_labels {
        pick_labels(app, pending, choices);
    }
    if let Some(labels) = result.project_labels {
        app.set_add_labels(labels.project, labels.labels);
    }
    match &result.label_edit {
        Some(LabelEdit::Updated { from, label }) => {
            app.label_renamed(from, &label.name, label.color);
        }
        Some(LabelEdit::Deleted(name)) => app.label_deleted(name),
        None => {}
    }
    let left_project = result.left_project;
    if let Some(id) = left_project {
        app.leave_project(id);
    }
    if result.server_saved {
        app.arm_server_restart(std::time::Instant::now());
    }
    if let Some(entry) = result.undo {
        app.push_undo(entry);
    }
    // An effect that tells nothing keeps the message set by the key that asked for it.
    if let Some(feedback) = &result.feedback {
        app.set_status(feedback_text(feedback), false);
    }
    // What was done stays, with its undo; the error says why the rest was not.
    if let Some(why) = &result.failed {
        app.set_status(reason(why, writes), true);
    }
    // An effect that only read leaves the data as it was, unless it found nothing to ask
    // about and deleted the project.
    if !writes && left_project.is_none() {
        return None;
    }
    Some(AfterLoad {
        select: result.select,
        viewpoint: pending.viewpoint,
    })
}

/// Undoes on screen what `pending` showed before the write that failed with `e`, and
/// says why it failed.
fn failed(app: &mut App, pending: &PendingWrite, e: &Error, writes: bool) {
    // The task goes back on screen, unless the move may have gone through: the
    // reload that follows shows where it is.
    if let Some((id, saved)) = pending.reorder
        && !outcome_unknown(e, writes)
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
    let mut why = if restored {
        reason(e, writes)
    } else {
        failure(pending, e, writes)
    };
    match pending.draft {
        Some(DraftKey::Notes(id)) if e.code() == "notes_changed" => {
            // The next editing opens over the notes as they are now, with this text as its
            // draft.
            app.drop_notes_base(id);
            why = fl!("tui-notes-changed");
        }
        Some(_) => why = fl!("tui-error-draft-kept", error = why),
        None => {}
    }
    // A setting that was refused comes back in its input, as typed, with the reason above.
    if let Some((kind, text)) = &pending.retype
        && *app.modal() == Modal::None
    {
        app.open(Modal::Input(Input::new(kind.clone(), text)));
    }
    app.set_status(why, true);
}

/// Asks the question before deleting, if the dialog can still take the place it was asked
/// from.
fn ask_or_tell_dropped(app: &mut App, pending: &PendingWrite, confirm: ConfirmDelete) {
    if *app.modal() == Modal::None && app.still_at(&pending.viewpoint) {
        app.ask(question(confirm));
    } else {
        // Help, search or another view took the place of the dialog: say so, or the
        // deletion that was asked for vanishes without a word.
        let dropped = fl!("tui-delete-dropped", name = confirm.name.as_str());
        app.set_status(dropped, false);
    }
}

/// Opens the picker of the task's labels, with those it has now checked, if the task is
/// still there and the picker can take the place it was asked from. Otherwise the user
/// moved on, and `l` opens it again.
fn pick_labels(app: &mut App, pending: &PendingWrite, choices: LabelChoices) {
    let free = *app.modal() == Modal::None && app.still_at(&pending.viewpoint);
    let tasks: Vec<&Task> = (choices.tasks.iter())
        .filter_map(|id| app.task(*id))
        .filter(|_| free)
        .collect();
    // One of them gone since it was asked: the user moved on.
    if tasks.is_empty() || tasks.len() != choices.tasks.len() {
        return;
    }
    let picker = match tasks.as_slice() {
        [task] => {
            let has: Vec<String> = task.labels.iter().map(|l| l.name.clone()).collect();
            LabelPicker::new(task.id, task.title.clone(), choices.labels, &has)
        }
        _ => {
            let count = |name: &str| {
                let has = |t: &Task| t.labels.iter().any(|l| l.name.eq_ignore_ascii_case(name));
                tasks.iter().filter(|t| has(t)).count()
            };
            let title = fl!("tui-labels-title-many", count = tasks.len());
            LabelPicker::many(choices.tasks.clone(), title, choices.labels.clone(), count)
        }
    };
    app.open(Modal::Labels(picker));
}

/// The question to ask before deleting, from [`delete_question`].
fn question(confirm: ConfirmDelete) -> Confirm<Effect> {
    let ConfirmDelete {
        what,
        name,
        open,
        completed,
    } = confirm;
    match what {
        Deleting::Task(id) => delete_question::task(id, name, open, completed),
        Deleting::Tasks(ids) => delete_question::tasks(ids, open, completed),
        Deleting::Project(id) => delete_question::project(id, name, open, completed),
    }
}

impl Feedback {
    /// What a stage change did: back in `needs-input`, handed to agents, or cleared.
    pub(super) fn stage_set(stage: Option<StageId>, issue: Option<String>) -> Self {
        match stage {
            Some(StageId::NEEDS_INPUT) => Self::StageHeld,
            Some(_) => Self::StageOpen { issue },
            None => Self::StageCleared,
        }
    }
}

/// What an effect did, for the footer. The changes that `u` can take back say so.
pub fn feedback_text(feedback: &Feedback) -> String {
    match feedback {
        Feedback::Done(title) => undoable(fl!("tui-task-done", title = title.as_str())),
        Feedback::Reopened(title) => undoable(fl!("tui-task-reopened", title = title.as_str())),
        Feedback::ServerSaved => fl!("tui-settings-server-saved"),
        Feedback::ServerAddedUnpaired(url) => {
            fl!("tui-settings-server-added-unpaired", url = url.as_str())
        }
        Feedback::RemoteRemoved(url) => fl!("tui-settings-server-removed", url = url.as_str()),
        Feedback::ServerRestarted(restart) => match restart {
            Applied::Restarted => fl!("tui-settings-backup-restarted"),
            Applied::RestartYourself => fl!("tui-settings-backup-restart-yourself"),
            Applied::NotRunning => fl!("tui-settings-backup-saved"),
        },
        Feedback::Added(id) => fl!("tui-task-added", id = id.as_str()),
        Feedback::DueSet { date, time } => {
            undoable(fl!("tui-due-set", date = due_text(*date, *time)))
        }
        Feedback::DueCleared => undoable(fl!("tui-due-cleared")),
        Feedback::StageOpen { issue: None } => fl!("tui-stage-open-set"),
        Feedback::StageOpen { issue: Some(issue) } => {
            fl!("tui-stage-open-set-issue", issue = issue.as_str())
        }
        Feedback::StageHeld => fl!("tui-stage-needs-input-set"),
        Feedback::StageCleared => fl!("tui-stage-open-cleared"),
        Feedback::NotesSaved => fl!("tui-notes-saved"),
        Feedback::Commented { released: true, .. } => fl!("tui-comment-added-open"),
        Feedback::Commented { ready: true, .. } => fl!("tui-comment-added-ready"),
        Feedback::Commented { .. } => fl!("tui-comment-added"),
        Feedback::CommentEdited => fl!("tui-comment-edited"),
        Feedback::CommentDeleted => fl!("tui-comment-deleted"),
        Feedback::DependencyAdded => fl!("tui-dependency-added"),
        Feedback::DependencyRemoved => fl!("tui-dependency-removed"),
        Feedback::LabelsSaved => undoable(fl!("tui-labels-saved")),
        Feedback::LabelsSavedMany(count) => undoable(fl!(
            "tui-labels-saved-many",
            count = i64::try_from(*count).unwrap_or(i64::MAX)
        )),
        Feedback::StageSetMany { .. } => stage_many_text(feedback),
        Feedback::LabelRemoved(name) => undoable(fl!("tui-label-removed", name = name.as_str())),
        Feedback::Moved(project) => undoable(fl!("tui-task-moved", project = project.as_str())),
        Feedback::MovedMany(count) => undoable(fl!(
            "tui-tasks-moved-many",
            count = i64::try_from(*count).unwrap_or(i64::MAX)
        )),
        Feedback::Nested(parent) => undoable(fl!("tui-task-nested", parent = parent.as_str())),
        Feedback::Unnested => undoable(fl!("tui-task-unnested")),
        Feedback::Deleted => undoable(fl!("tui-task-deleted")),
        Feedback::DeletedMany(count) => undoable(fl!(
            "tui-tasks-deleted-many",
            count = i64::try_from(*count).unwrap_or(i64::MAX)
        )),
        Feedback::Undone { what, more: false } => fl!("tui-undone", what = what.label()),
        Feedback::Undone { what, more: true } => fl!("tui-undone-more", what = what.label()),
        Feedback::ProjectRenamed(name) => fl!("tui-project-renamed", name = name.as_str()),
        Feedback::ProjectDeleted(name) => fl!("tui-project-deleted", name = name.as_str()),
        Feedback::LabelUpdated(name) => fl!("tui-label-updated", name = name.as_str()),
        Feedback::LabelDeleted(name) => fl!("tui-label-deleted", name = name.as_str()),
        Feedback::InvitationAccepted(name) => {
            let name = escape_line(name);
            fl!("tui-invitation-accepted", name = name.as_ref())
        }
        Feedback::InvitationDeclined(name) => {
            let name = escape_line(name);
            fl!("tui-invitation-declined", name = name.as_ref())
        }
    }
}

/// What a range given a stage did: each stage reached that was, then the tasks left as they
/// were.
fn stage_many_text(feedback: &Feedback) -> String {
    let Feedback::StageSetMany {
        opened,
        held,
        cleared,
        skipped,
    } = feedback
    else {
        return String::new();
    };
    let count = |n: &usize| i64::try_from(*n).unwrap_or(i64::MAX);
    let mut parts = Vec::new();
    if *opened > 0 {
        parts.push(fl!("tui-stage-open-set-many", count = count(opened)));
    }
    if *held > 0 {
        parts.push(fl!("tui-stage-needs-input-set-many", count = count(held)));
    }
    if *cleared > 0 {
        parts.push(fl!("tui-stage-open-cleared-many", count = count(cleared)));
    }
    if *skipped > 0 {
        parts.push(fl!("tui-stage-skipped-many", count = count(skipped)));
    }
    parts.join(" · ")
}

/// Tells that the change can be taken back.
fn undoable(message: String) -> String {
    fl!("tui-undoable", message = message)
}

/// The date of a task, with the time of the day when it has one.
fn due_text(date: NaiveDate, time: Option<NaiveTime>) -> String {
    match time {
        Some(time) => dates::with_time(&date.to_string(), time),
        None => date.to_string(),
    }
}

/// The worker thread is gone. Like a request whose answer never came, a write on its way
/// may or may not have gone through.
pub fn worker_gone() -> Error {
    Error::Transport(fl!("tui-error-worker"))
}

/// A write that nobody saw end, when the session ends: the footer was not looked at, or the
/// session did not wait for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unseen {
    /// Why it failed, as the footer said it.
    Failed(String),
    /// The session was left with it on its way.
    OutcomeUnknown,
}

/// What to say on the way out about an `unseen` write, and, if keys that would have written
/// were `dropped`, that they never went: with the text still in the input (`modal`), if the
/// user pressed `enter` on it.
pub fn parting_message(unseen: &Unseen, dropped: bool, modal: &Modal) -> String {
    let mut message = match unseen {
        Unseen::Failed(why) => why.clone(),
        Unseen::OutcomeUnknown => fl!("tui-write-unknown"),
    };
    if dropped {
        message.push('\n');
        message.push_str(&match modal {
            Modal::Input(input) | Modal::AddLabels { input, .. }
                if !input.field.text().is_empty() =>
            {
                fl!("tui-error-unsent-text", text = input.field.text())
            }
            _ => fl!("tui-error-unsent"),
        });
    }
    message
}
