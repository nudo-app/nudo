//! Tasks: adding, finding, listing, changing, completing, reordering, deleting and
//! restoring them. Their labels are read and written through `labels`.

use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta, Timelike, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::labels::{carry_labels, clean_label_names, label_ids, labels_change, set_task_labels};
use super::notes::{
    NotesEdit, check_notes_hash, clean_notes, edited_notes, patch_author, record_replaced_notes,
};
use super::stages::{check_stage, patch_stage, project_stages};
use super::{
    COMPLETE_COLUMNS, Store, TASK_COLS, attach_details, check_text, json_ids, set_stage_sql,
    task_from_row,
};
use crate::api::Anchor;
use crate::model::{MAX_TITLE_CHARS, NewTask, ProjectId, Task, TaskId, TaskPatch};
use crate::text::forbidden_in_line;
use crate::{Entity, Error, Rejection, Result, TextField};

/// A patch that removes a label the project has no label for fails, as it does when it
/// changes something else. The labels it removes are ones the task doesn't have, so
/// nothing is written and nothing is created.
fn refuse_unknown_removed_labels(
    conn: &Connection,
    project: ProjectId,
    remove_labels: &[&str],
) -> Result<()> {
    if !remove_labels.is_empty() {
        label_ids(conn, project, remove_labels, false, Utc::now())?;
    }
    Ok(())
}

/// Moves a task, with its subtasks and its labels, to the end of `project`.
fn move_to_project(
    tx: &Connection,
    id: TaskId,
    project: ProjectId,
    now: DateTime<Utc>,
) -> Result<()> {
    // Subtasks keep their positions, which only order them under their parent.
    // Deleted ones go too: a subtask is always in its parent's project.
    // A subtask keeps its stage if the project has it, as its parent does.
    // The valid stages are the project's, with the mandatory ones (ADR 0112).
    let valid = json_ids(project_stages(tx, project)?.iter().map(|s| s.id));
    let keep = set_stage_sql(
        "CASE WHEN stage IN (SELECT value FROM json_each(?4)) THEN stage END",
        "stage_entered_at",
    );
    tx.execute(
        &format!("UPDATE tasks SET project_id = ?2, updated_at = ?3, {keep} WHERE parent_id = ?1"),
        params![id, project, now, valid],
    )?;
    tx.execute(
        "UPDATE tasks SET project_id = ?2, position = ?3 WHERE id = ?1",
        params![id, project, next_position(tx, project, None)?],
    )?;
    carry_labels(tx, id, project, now)
}

/// Below this gap between two neighbours, a new position would lose precision: the siblings
/// are renumbered instead.
const MIN_POSITION_GAP: f64 = 1e-6;

/// How far ahead of the server's clock a completion time may be, to absorb clock skew
/// between client and server. Times within it are clamped to the server's now.
const COMPLETION_CLOCK_SKEW: TimeDelta = TimeDelta::minutes(5);

/// The outcome of [`Store::create_task`].
#[derive(Debug, Clone)]
pub struct Added {
    pub task: Task,
    /// False when the id already existed and nothing was written.
    pub created: bool,
}

impl Store {
    /// Adds a task and returns it. See [`Self::create_task`] for the client-chosen id.
    pub fn add_task(&mut self, new: &NewTask) -> Result<Task> {
        Ok(self.create_task(new)?.task)
    }

    /// Adds a task, honouring a client-chosen id (ADR 0068). With an id, the first step is
    /// to look it up: a task that exists, alive or in the trash, is returned as it is
    /// (`created: false`), without comparing content, validating or writing. A task already
    /// purged is created again. An id that is not a UUID v7 is rejected with `invalid_id`.
    pub fn create_task(&mut self, new: &NewTask) -> Result<Added> {
        self.create_task_by(new, None)
    }

    /// [`Self::create_task`] for a task created by the user `by`, if anyone: the server
    /// records who created it in shared projects.
    pub fn create_task_by(&mut self, new: &NewTask, by: Option<Uuid>) -> Result<Added> {
        if let Some(id) = new.id {
            match self.task(id) {
                Ok(task) => {
                    return Ok(Added {
                        task,
                        created: false,
                    });
                }
                Err(Error::NotFound { .. }) => {}
                Err(e) => return Err(e),
            }
            if id.as_uuid().get_version_num() != 7 {
                return Err(Error::Rejected(Rejection::InvalidId { id: id.to_string() }));
            }
        }
        let title = clean_title(&new.title)?;
        let notes = clean_notes(&new.notes_md)?;
        let labels = clean_label_names(&new.labels)?;
        self.project(new.project_id)?;
        if let Some(parent) = new.parent_id {
            self.check_parent(new.project_id, parent)?;
        }

        let id = new.id.unwrap_or_else(TaskId::now_v7);
        let now = Utc::now();
        check_due_time(new.due_date, new.due_time)?;
        check_stage(&self.conn, new.project_id, new.stage)?;
        let tx = self.tx()?;
        let position = next_position(&tx, new.project_id, new.parent_id)?;
        tx.execute(
            "INSERT INTO tasks (id, project_id, parent_id, title, notes_md, due_date, position,
                                created_at, updated_at, due_time, stage, stage_entered_at, created_by)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9, ?10,
                     CASE WHEN ?10 IS NULL THEN NULL ELSE ?8 END, ?11)",
            params![
                id,
                new.project_id,
                new.parent_id,
                title,
                notes,
                new.due_date,
                position,
                now,
                new.due_time,
                new.stage,
                by.map(|user| user.to_string())
            ],
        )?;
        let labels = label_ids(&tx, new.project_id, &labels, true, now)?;
        set_task_labels(&tx, id, &labels, &[])?;
        tx.commit()?;
        Ok(Added {
            task: self.task(id)?,
            created: true,
        })
    }

    /// Task by ID (deleted ones included; see [`Self::live_task`] to exclude them).
    pub fn task(&self, id: TaskId) -> Result<Task> {
        let mut task = self
            .conn
            .query_row(
                &format!("SELECT {TASK_COLS} FROM tasks t WHERE t.id = ?1"),
                params![id],
                task_from_row,
            )
            .optional()?
            .ok_or_else(|| Error::not_found(Entity::Task, id))?;
        attach_details(&self.conn, std::slice::from_mut(&mut task))?;
        Ok(task)
    }

    /// Task by ID, `NotFound` if it was deleted.
    pub fn live_task(&self, id: TaskId) -> Result<Task> {
        let task = self.task(id)?;
        if task.deleted_at.is_some() {
            return Err(Error::not_found(Entity::Task, id));
        }
        Ok(task)
    }

    /// Checks that `parent` can take a subtask in `project`: it is a live, top-level task
    /// of that project.
    fn check_parent(&self, project: ProjectId, parent: TaskId) -> Result<()> {
        let parent = self.live_task(parent)?;
        if parent.project_id != project {
            return Err(Error::Rejected(Rejection::ParentInOtherProject));
        }
        if parent.parent_id.is_some() {
            return Err(Error::Rejected(Rejection::SubtaskTooDeep));
        }
        Ok(())
    }

    /// Checks that `task` can become a subtask of `parent`: not itself, a parent that can
    /// take a subtask in the task's project, and no live subtasks of its own.
    fn check_new_parent(&self, task: &Task, parent: TaskId) -> Result<()> {
        if parent == task.id {
            return Err(Error::Rejected(Rejection::OwnParent));
        }
        self.check_parent(task.project_id, parent)?;
        let has_subtasks: bool = self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM tasks WHERE parent_id = ?1 AND deleted_at IS NULL)",
            params![task.id],
            |r| r.get(0),
        )?;
        if has_subtasks {
            return Err(Error::Rejected(Rejection::ParentHasSubtasks));
        }
        Ok(())
    }

    /// Changes the fields the patch carries (see [`TaskPatch`]). A new project moves the
    /// task, with its subtasks, to the end of that project; a new parent moves it to the
    /// end of that parent's subtasks, or of the top level. The project and the parent are
    /// changed by separate patches. A task that moves keeps its labels by name, and so do
    /// its subtasks; the labels the patch adds or removes are those of its new project.
    /// The id and `created_at` never change.
    ///
    /// A patch that changes nothing writes nothing: the task keeps its `updated_at`, the
    /// database is not marked as changed (which is what wakes the backup), and the search
    /// index is left alone. Only the fields that change are written, so a patch that
    /// moves a task or changes its labels does not reindex its title and its notes.
    pub fn update_task(&mut self, id: TaskId, patch: TaskPatch) -> Result<Task> {
        let TaskPatch {
            title,
            notes_md,
            notes_prepend,
            notes_append,
            if_notes_hash,
            author,
            due_date,
            due_time,
            stage,
            project_id,
            parent_id,
            add_labels,
            remove_labels,
        } = patch;
        let task = self.live_task(id)?;
        check_notes_hash(&task, if_notes_hash.as_deref())?;
        let author = patch_author(author.as_deref())?;
        let notes = NotesEdit::from_patch(notes_md, notes_prepend, notes_append)?;
        let (mut patched, mut changed) = patched_task(&task, title, notes)?;
        changed.due_date = patch_due(&task, &mut patched, due_date, due_time)?;
        let add_labels = clean_label_names(&add_labels)?;
        let remove_labels = clean_label_names(&remove_labels)?;
        let target = self.project_moved_to(&task, project_id)?;
        // The stage is checked against the project the task ends up in.
        let destination = target.unwrap_or(task.project_id);
        changed.stage = patch_stage(&self.conn, &task, destination, &mut patched, stage)?;
        let new_parent = parent_id.filter(|p| *p != task.parent_id);
        if let Some(parent) = new_parent {
            self.check_parent_change(&task, parent, target.is_some())?;
        }
        // Nothing to write: the task keeps its `updated_at`, the database is not marked as
        // changed and the search index is left alone.
        if changed.none()
            && target.is_none()
            && new_parent.is_none()
            && !labels_change(&task, &add_labels, &remove_labels)
        {
            refuse_unknown_removed_labels(&self.conn, task.project_id, &remove_labels)?;
            return Ok(task);
        }

        let now = Utc::now();
        let tx = self.tx()?;
        if let Some(project) = target {
            move_to_project(&tx, id, project, now)?;
        }
        if let Some(parent) = new_parent {
            tx.execute(
                "UPDATE tasks SET parent_id = ?2, position = ?3 WHERE id = ?1",
                params![id, parent, next_position(&tx, task.project_id, parent)?],
            )?;
        }
        if !(add_labels.is_empty() && remove_labels.is_empty()) {
            let project = target.unwrap_or(task.project_id);
            let add = label_ids(&tx, project, &add_labels, true, now)?;
            let remove = label_ids(&tx, project, &remove_labels, false, now)?;
            set_task_labels(&tx, id, &add, &remove)?;
        }
        record_replaced_notes(&tx, &task, changed.notes, author, now)?;
        write_changed_fields(&tx, id, &patched, &changed, now)?;
        tx.commit()?;
        self.task(id)
    }

    /// The error of a change of parent that cannot happen: the project and the parent
    /// change in separate patches, and the new parent (none for the top level) must be
    /// able to take the task.
    fn check_parent_change(
        &self,
        task: &Task,
        parent: Option<TaskId>,
        project_changes: bool,
    ) -> Result<()> {
        if project_changes {
            return Err(Error::Invalid(
                "change a task's project and its parent separately".into(),
            ));
        }
        match parent {
            Some(parent) => self.check_new_parent(task, parent),
            None => Ok(()),
        }
    }

    /// The project that `project_id` moves the task to, or the error of a move that
    /// cannot happen: a subtask stays in its parent's project.
    fn project_moved_to(
        &self,
        task: &Task,
        project_id: Option<ProjectId>,
    ) -> Result<Option<ProjectId>> {
        let target = project_id.filter(|p| *p != task.project_id);
        if let Some(project) = target {
            self.project(project)?;
            if task.parent_id.is_some() {
                return Err(Error::Invalid("a subtask moves with its parent".into()));
            }
        }
        Ok(target)
    }

    /// Marks a task as done. Subtasks are left alone: a task may be closed with open subtasks.
    pub fn complete_task(&mut self, id: TaskId) -> Result<Task> {
        self.complete_task_by(id, None)
    }

    /// [`Self::complete_task`] by the user `by`, if anyone. A task that is already done keeps
    /// its completion, and who made it.
    pub fn complete_task_by(&mut self, id: TaskId, by: Option<Uuid>) -> Result<Task> {
        self.live_task(id)?;
        let now = Utc::now();
        self.conn.execute(
            &format!(
                "UPDATE tasks SET {COMPLETE_COLUMNS}, updated_at = ?2,
                     completed_by = CASE WHEN completed_at IS NULL THEN ?3 ELSE completed_by END,
                     completed_at = coalesce(completed_at, ?2)
                 WHERE id = ?1"
            ),
            params![id, now, by.map(|user| user.to_string())],
        )?;
        self.task(id)
    }

    /// Marks a task as done at a given time in the past, replacing any earlier completion time.
    /// A time slightly ahead of the server's clock is clamped to now.
    pub fn complete_task_at(&mut self, id: TaskId, at: DateTime<Utc>) -> Result<Task> {
        self.complete_task_at_by(id, at, None)
    }

    /// [`Self::complete_task_at`] by the user `by`, if anyone.
    pub fn complete_task_at_by(
        &mut self,
        id: TaskId,
        at: DateTime<Utc>,
        by: Option<Uuid>,
    ) -> Result<Task> {
        self.live_task(id)?;
        let now = Utc::now();
        let at = completion_time(at, now)?;
        self.conn.execute(
            &format!(
                "UPDATE tasks SET {COMPLETE_COLUMNS}, completed_at = ?2, updated_at = ?3,
                     completed_by = ?4
                 WHERE id = ?1"
            ),
            params![id, at, now, by.map(|user| user.to_string())],
        )?;
        self.task(id)
    }

    /// Reopens a completed task. If it has open questions it goes back to `needs-input`;
    /// otherwise it has no stage (ADR 0103).
    pub fn uncomplete_task(&mut self, id: TaskId) -> Result<Task> {
        self.live_task(id)?;
        self.immediate(|store| {
            store.conn.execute(
                "UPDATE tasks SET completed_at = NULL, completed_from = NULL, completed_by = NULL,
                     updated_at = ?2
                 WHERE id = ?1",
                params![id, Utc::now()],
            )?;
            store.hold_for_questions(id)
        })?;
        self.task(id)
    }

    /// Places a task right next to one of its siblings (same project, same parent), among all
    /// live siblings, completed ones included. The new position is the midpoint of the two
    /// tasks around the gap, or one past the end; when the gap is too small, the siblings
    /// are renumbered in the same transaction. Only the moved task gets a new `updated_at`.
    /// Subtasks of the moved task keep their positions: those only order them under it.
    pub fn reorder_task(&mut self, id: TaskId, anchor: Anchor) -> Result<Task> {
        let task = self.live_task(id)?;
        let (neighbour_id, after) = match anchor {
            Anchor::After(n) => (n, true),
            Anchor::Before(n) => (n, false),
        };
        if neighbour_id == id {
            return Err(Error::Invalid(
                "a task cannot be placed next to itself".into(),
            ));
        }
        let neighbour = self.live_task(neighbour_id)?;
        if neighbour.project_id != task.project_id || neighbour.parent_id != task.parent_id {
            return Err(Error::Invalid(
                "a task can only be placed next to a sibling".into(),
            ));
        }

        let tx = self.tx()?;
        let mut siblings: Vec<(TaskId, f64)> = {
            let mut stmt = tx.prepare(
                "SELECT id, position FROM tasks
                 WHERE project_id = ?1 AND parent_id IS ?2 AND deleted_at IS NULL AND id != ?3
                 ORDER BY position, id",
            )?;
            stmt.query_map(params![task.project_id, task.parent_id, id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?
            .collect::<rusqlite::Result<_>>()?
        };
        let at = siblings
            .iter()
            .position(|(sibling, _)| *sibling == neighbour_id)
            .ok_or_else(|| Error::not_found(Entity::Task, neighbour_id))?;
        // Index in `siblings` where the moved task goes.
        let slot = if after { at + 1 } else { at };
        let lo = slot.checked_sub(1).map(|i| siblings[i].1);
        let hi = siblings.get(slot).map(|s| s.1);
        let now = Utc::now();
        match position_between(lo, hi) {
            Some(position) => {
                tx.execute(
                    "UPDATE tasks SET position = ?2, updated_at = ?3 WHERE id = ?1",
                    params![id, position, now],
                )?;
            }
            None => {
                siblings.insert(slot, (id, 0.0));
                let mut position = 0.0;
                for (sibling, _) in &siblings {
                    position += 1.0;
                    tx.execute(
                        "UPDATE tasks SET position = ?2 WHERE id = ?1",
                        params![sibling, position],
                    )?;
                }
                tx.execute(
                    "UPDATE tasks SET updated_at = ?2 WHERE id = ?1",
                    params![id, now],
                )?;
            }
        }
        tx.commit()?;
        self.task(id)
    }

    /// Soft-deletes a task and its subtasks. [`Self::restore_task`] brings them back.
    pub fn delete_task(&mut self, id: TaskId) -> Result<()> {
        self.live_task(id)?;
        self.conn.execute(
            "UPDATE tasks SET deleted_at = ?2, updated_at = ?2
             WHERE (id = ?1 OR parent_id = ?1) AND deleted_at IS NULL",
            params![id, Utc::now()],
        )?;
        Ok(())
    }

    /// Undoes [`Self::delete_task`]: brings back the task and the subtasks that delete
    /// removed with it, which share its `deleted_at`. Subtasks deleted earlier stay deleted.
    /// A subtask whose parent has since become a subtask itself cannot be restored: there
    /// is only one level of subtasks.
    pub fn restore_task(&mut self, id: TaskId) -> Result<Task> {
        let task = self.task(id)?;
        let Some(deleted_at) = task.deleted_at else {
            return Err(Error::Invalid("task is not deleted".into()));
        };
        if let Some(parent) = task.parent_id {
            let parent = self.task(parent)?;
            if parent.deleted_at.is_some() {
                return Err(Error::Invalid("its parent task is deleted".into()));
            }
            if parent.parent_id.is_some() {
                return Err(Error::Invalid("its parent task is now a subtask".into()));
            }
        }
        self.project(task.project_id)?;
        self.conn.execute(
            "UPDATE tasks SET deleted_at = NULL, updated_at = ?3
             WHERE id = ?1 OR (parent_id = ?1 AND deleted_at = ?2)",
            params![id, deleted_at, Utc::now()],
        )?;
        self.task(id)
    }
}

/// Position after the last task of a project, or of a parent within it.
fn next_position(conn: &Connection, project: ProjectId, parent: Option<TaskId>) -> Result<f64> {
    Ok(conn.query_row(
        "SELECT coalesce(max(position), 0) + 1 FROM tasks
         WHERE project_id = ?1 AND parent_id IS ?2",
        params![project, parent],
        |r| r.get(0),
    )?)
}

/// Position for a task placed between neighbours at `lo` and `hi` (`None`: that end of
/// the list): their midpoint, one past the last or one before the first, and `1.0` in an
/// empty list. `None` when the gap is below [`MIN_POSITION_GAP`] or too small for a
/// midpoint strictly between them, so the siblings must be renumbered.
fn position_between(lo: Option<f64>, hi: Option<f64>) -> Option<f64> {
    match (lo, hi) {
        (Some(lo), Some(hi)) => Some(f64::midpoint(lo, hi))
            .filter(|mid| hi - lo >= MIN_POSITION_GAP && *mid > lo && *mid < hi),
        (Some(lo), None) => Some(lo + 1.0),
        (None, Some(hi)) => Some(hi - 1.0),
        (None, None) => Some(1.0),
    }
}

/// Applies the due date and the due time of a patch to `patched`, and says whether either
/// changes. A date of `Some(None)` clears it, and the time with it; a time that is absent
/// keeps the time, even when the date changes (ADR 0054).
#[expect(
    clippy::option_option,
    reason = "a patch tells an absent field from null with Option<Option<T>>"
)]
fn patch_due(
    task: &Task,
    patched: &mut Task,
    due_date: Option<Option<NaiveDate>>,
    due_time: Option<Option<NaiveTime>>,
) -> Result<bool> {
    if let Some(due) = due_date {
        patched.due_date = due;
    }
    if let Some(time) = due_time {
        patched.due_time = time;
    }
    if patched.due_date.is_none() && due_time.is_none_or(|time| time.is_none()) {
        patched.due_time = None;
    }
    check_due_time(patched.due_date, patched.due_time)?;
    Ok(patched.due_date != task.due_date || patched.due_time != task.due_time)
}

/// A time needs a day, and has minute precision (ADR 0054).
fn check_due_time(date: Option<NaiveDate>, time: Option<NaiveTime>) -> Result<()> {
    let Some(time) = time else {
        return Ok(());
    };
    if date.is_none() {
        return Err(Error::Invalid("a due time needs a due date".into()));
    }
    if time.second() != 0 || time.nanosecond() != 0 {
        return Err(Error::Invalid(
            "a due time has minute precision, without seconds".into(),
        ));
    }
    Ok(())
}

/// The fields of a task that a patch changes.
#[derive(Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag for each field a patch can change"
)]
struct Changed {
    title: bool,
    notes: bool,
    due_date: bool,
    stage: bool,
}

impl Changed {
    /// Whether the patch changes none of the fields.
    fn none(&self) -> bool {
        !self.title && !self.notes && !self.due_date && !self.stage
    }
}

/// The task with the title and the notes of the patch applied, and the fields the patch
/// changes.
///
/// A title may predate a rule (its length, control characters), so only a new one is
/// checked: sending back what is stored never fails. The notes follow [`edited_notes`].
fn patched_task(
    task: &Task,
    title: Option<String>,
    notes: Option<NotesEdit>,
) -> Result<(Task, Changed)> {
    let mut patched = task.clone();
    let mut changed = Changed::default();
    if let Some(title) = title.filter(|title| title.trim() != task.title) {
        patched.title = clean_title(&title)?.to_string();
        changed.title = true;
    }
    if let Some(notes) = notes
        .map(|edit| edited_notes(&task.notes_md, edit))
        .transpose()?
        .flatten()
    {
        patched.notes_md = notes;
        changed.notes = true;
    }
    Ok((patched, changed))
}

/// Writes the fields of `task` that the patch changed. The title and the notes are only
/// written when they change, so a patch that leaves them alone does not rebuild the
/// search index.
fn write_changed_fields(
    tx: &Connection,
    id: TaskId,
    task: &Task,
    changed: &Changed,
    now: DateTime<Utc>,
) -> Result<()> {
    let mut fields = Vec::new();
    if changed.title {
        fields.push("title = ?2".to_owned());
    }
    if changed.notes {
        fields.push("notes_md = ?3".to_owned());
    }
    if changed.due_date {
        fields.push("due_date = ?4".to_owned());
        fields.push("due_time = ?5".to_owned());
    }
    if changed.stage {
        fields.push(set_stage_sql("?6", "?7"));
    }
    fields.push("updated_at = ?7".to_owned());
    tx.execute(
        &format!("UPDATE tasks SET {} WHERE id = ?1", fields.join(", ")),
        params![
            id,
            task.title,
            task.notes_md,
            task.due_date,
            task.due_time,
            task.stage,
            now
        ],
    )?;
    Ok(())
}

/// The completion time to store for `at`, given the server's `now`: `at` itself, or `now`
/// for a time up to [`COMPLETION_CLOCK_SKEW`] ahead of it. A time further ahead is refused.
fn completion_time(at: DateTime<Utc>, now: DateTime<Utc>) -> Result<DateTime<Utc>> {
    if at > now + COMPLETION_CLOCK_SKEW {
        return Err(Error::Invalid(
            "completion time cannot be in the future".into(),
        ));
    }
    Ok(at.min(now))
}

/// Trims a task title and rejects it if nothing is left, it is too long or it has a
/// control character ([`forbidden_in_line`]).
fn clean_title(title: &str) -> Result<&str> {
    let title = title.trim();
    if title.is_empty() {
        return Err(Error::Rejected(Rejection::TitleEmpty));
    }
    let chars = title.chars().count();
    if chars > MAX_TITLE_CHARS {
        return Err(Error::Rejected(Rejection::TitleTooLong { chars }));
    }
    check_text(title, TextField::Title, forbidden_in_line)?;
    Ok(title)
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::super::testing::{store_with_factory, store_with_task};
    use super::*;
    use crate::model::{MAX_NOTES_CHARS, NewComment, StageId, TaskFilter, TaskId};

    /// A user put in the database by hand: nothing else creates one here.
    fn user(store: &Store, name: &str) -> Uuid {
        let id = Uuid::now_v7();
        store
            .conn
            .execute(
                "INSERT INTO users (id, name, is_admin, created_at)
                 VALUES (?1, ?2, 0, '2026-12-20T00:00:00Z')",
                params![id.to_string(), name],
            )
            .unwrap();
        id
    }

    #[test]
    fn a_task_records_who_created_and_who_completed_it() {
        let (mut store, project_task) = store_with_task("seed");
        let project = store.task(project_task).unwrap().project_id;
        let (ana, bo) = (user(&store, "ana"), user(&store, "bo"));
        let new = NewTask {
            project_id: project,
            title: "shared".into(),
            ..NewTask::default()
        };
        let created = store.create_task_by(&new, Some(ana)).unwrap().task;
        assert_eq!(
            (created.created_by, created.completed_by),
            (Some(ana), None)
        );

        let done = store.complete_task_by(created.id, Some(bo)).unwrap();
        assert_eq!((done.created_by, done.completed_by), (Some(ana), Some(bo)));

        // Completing again keeps the first completion, and who made it.
        let again = store.complete_task_by(created.id, Some(ana)).unwrap();
        assert_eq!(again.completed_by, Some(bo));

        // A completion at a given time replaces it, and the author with it.
        let moved = store
            .complete_task_at_by(created.id, Utc::now(), Some(ana))
            .unwrap();
        assert_eq!(moved.completed_by, Some(ana));

        let reopened = store.uncomplete_task(created.id).unwrap();
        assert_eq!(
            (reopened.created_by, reopened.completed_by),
            (Some(ana), None)
        );
    }

    #[test]
    fn work_nobody_did_through_the_server_has_no_author() {
        let (mut store, task) = store_with_task("plain");
        let done = store.complete_task(task).unwrap();
        assert_eq!((done.created_by, done.completed_by), (None, None));
    }

    #[test]
    fn a_comment_records_who_wrote_it() {
        let (mut store, task) = store_with_task("talk");
        let ana = user(&store, "ana");
        let new = NewComment {
            body_md: "hello".into(),
            author: "Ana".into(),
            ..NewComment::default()
        };
        let written = store.add_comment_by(task, &new, Some(ana)).unwrap();
        assert_eq!(written.created_by, Some(ana));
        let read = store.task(task).unwrap().comments;
        assert_eq!(
            (read[0].created_by, read[0].author.as_str()),
            (Some(ana), "Ana")
        );
        let anonymous = store.add_comment(task, &new).unwrap();
        assert_eq!(anonymous.created_by, None);
    }

    #[test]
    fn position_between_takes_the_midpoint_or_one_past_an_end() {
        assert_eq!(position_between(Some(1.0), Some(2.0)), Some(1.5));
        // A gap of exactly the minimum still fits.
        assert_eq!(
            position_between(Some(0.0), Some(MIN_POSITION_GAP)),
            Some(MIN_POSITION_GAP / 2.0)
        );
        assert_eq!(position_between(Some(3.0), None), Some(4.0));
        assert_eq!(position_between(None, Some(1.0)), Some(0.0));
        assert_eq!(position_between(None, None), Some(1.0));
    }

    #[test]
    fn position_between_gives_up_when_the_gap_is_too_small() {
        // The midpoint can be represented, but the gap is below the minimum.
        assert_eq!(position_between(Some(1.0), Some(1.0 + 5e-7)), None);
        // From 2^53 up, f64 values are 2 apart and halfway cases round to the even one. The
        // midpoint 2^53 + 1 rounds down onto `lo`, and 2^53 + 3 up onto `hi`, although both
        // gaps are far above the minimum.
        let big = 2f64.powi(53);
        assert_eq!(position_between(Some(big), Some(big + 2.0)), None);
        assert_eq!(position_between(Some(big + 2.0), Some(big + 4.0)), None);
    }

    #[test]
    fn completion_time_clamps_within_the_skew_and_rejects_beyond() {
        let now = Utc::now();
        let past = now - TimeDelta::hours(1);
        assert_eq!(completion_time(past, now).unwrap(), past);
        let ahead = now + TimeDelta::seconds(30);
        assert_eq!(completion_time(ahead, now).unwrap(), now);
        let at_the_limit = now + COMPLETION_CLOCK_SKEW;
        assert_eq!(completion_time(at_the_limit, now).unwrap(), now);
        let beyond = at_the_limit + TimeDelta::nanoseconds(1);
        assert!(matches!(
            completion_time(beyond, now),
            Err(Error::Invalid(_))
        ));
    }

    #[test]
    fn a_title_from_before_the_limit_can_stay() {
        let (mut store, id) = store_with_task("short");
        let old = "a".repeat(MAX_TITLE_CHARS + 1);
        store
            .conn
            .execute("UPDATE tasks SET title = ?1", [&old])
            .unwrap();

        let patch = TaskPatch {
            title: Some(format!(" {old} ")),
            notes_md: Some("notes".into()),
            ..Default::default()
        };
        let task = store.update_task(id, patch).unwrap();
        assert_eq!(task.title, old);
        assert_eq!(task.notes_md, "notes");

        let longer = TaskPatch {
            title: Some(format!("{old}a")),
            ..Default::default()
        };
        assert!(matches!(
            store.update_task(id, longer),
            Err(Error::Rejected(_))
        ));
    }

    #[test]
    fn notes_from_before_the_limit_can_stay() {
        let (mut store, id) = store_with_task("short");
        let old = "a".repeat(MAX_NOTES_CHARS + 1);
        store
            .conn
            .execute("UPDATE tasks SET notes_md = ?1", [&old])
            .unwrap();

        // A patch that leaves the notes alone, or sends them unchanged, passes.
        let title = TaskPatch {
            title: Some("renamed".into()),
            ..Default::default()
        };
        assert_eq!(store.update_task(id, title).unwrap().notes_md, old);
        let same = TaskPatch {
            notes_md: Some(old.clone()),
            ..Default::default()
        };
        assert_eq!(store.update_task(id, same).unwrap().notes_md, old);

        let other = TaskPatch {
            notes_md: Some(format!("{old}b")),
            ..Default::default()
        };
        assert!(matches!(
            store.update_task(id, other),
            Err(Error::Invalid(_))
        ));
    }

    #[test]
    fn text_from_before_the_control_character_rule_can_stay() {
        let (mut store, id) = store_with_task("placeholder");
        let (title, notes) = ("x\u{1b}]0;pwned\u{7}y", "old \u{1b}[2J notes\r\n");
        store
            .conn
            .execute("UPDATE tasks SET title = ?1, notes_md = ?2", [title, notes])
            .unwrap();

        // Changing something else does not check the text.
        let due = TaskPatch {
            due_date: Some(NaiveDate::from_ymd_opt(2026, 11, 10)),
            ..Default::default()
        };
        assert_eq!(store.update_task(id, due).unwrap().title, title);
        // Nor does sending back what is stored, as a client that edits one field may.
        let same = TaskPatch {
            title: Some(title.into()),
            notes_md: Some(notes.into()),
            ..Default::default()
        };
        let task = store.update_task(id, same).unwrap();
        assert_eq!(
            (task.title.as_str(), task.notes_md.as_str()),
            (title, notes)
        );

        let changed = TaskPatch {
            title: Some(format!("{title} edited")),
            ..Default::default()
        };
        assert!(matches!(
            store.update_task(id, changed),
            Err(Error::ControlCharacter {
                field: TextField::Title,
                found: '\u{1b}'
            })
        ));
        let changed = TaskPatch {
            notes_md: Some(format!("{notes} edited")),
            ..Default::default()
        };
        assert!(matches!(
            store.update_task(id, changed),
            Err(Error::ControlCharacter {
                field: TextField::Notes,
                found: '\u{1b}'
            })
        ));
    }

    fn stage_patch(stage: Option<StageId>) -> TaskPatch {
        TaskPatch {
            stage: Some(stage),
            ..Default::default()
        }
    }

    fn in_stage(store: &Store, stage: StageId) -> Vec<TaskId> {
        let filter = TaskFilter {
            stage: Some(stage),
            ..Default::default()
        };
        store
            .list_tasks(&filter)
            .unwrap()
            .iter()
            .map(|t| t.id)
            .collect()
    }

    #[test]
    fn a_stage_is_set_changed_and_cleared_by_a_patch() {
        let (mut store, id) = store_with_factory("t");
        assert_eq!(store.task(id).unwrap().stage, None);
        let task = store
            .update_task(id, stage_patch(Some(StageId::ON_REVIEW)))
            .unwrap();
        assert_eq!(task.stage, Some(StageId::ON_REVIEW));
        let task = store
            .update_task(id, stage_patch(Some(StageId::IN_PROGRESS)))
            .unwrap();
        assert_eq!(task.stage, Some(StageId::IN_PROGRESS));
        // A patch without the field leaves it alone.
        let task = store.update_task(id, TaskPatch::default()).unwrap();
        assert_eq!(task.stage, Some(StageId::IN_PROGRESS));
        let task = store.update_task(id, stage_patch(None)).unwrap();
        assert_eq!(task.stage, None);
    }

    #[test]
    fn the_open_stage_is_saved_read_and_filtered() {
        let (mut store, id) = store_with_task("t");
        let task = store
            .update_task(id, stage_patch(Some(StageId::OPEN)))
            .unwrap();
        assert_eq!(task.stage, Some(StageId::OPEN));
        assert_eq!(store.task(id).unwrap().stage, Some(StageId::OPEN));
        assert_eq!(in_stage(&store, StageId::OPEN), [id]);
        assert_eq!(
            store.update_task(id, stage_patch(None)).unwrap().stage,
            None
        );
    }

    #[test]
    fn a_patch_that_sets_the_stage_it_has_writes_nothing() {
        let (mut store, id) = store_with_factory("t");
        let first = store
            .update_task(id, stage_patch(Some(StageId::ON_REVIEW)))
            .unwrap();
        let again = store
            .update_task(id, stage_patch(Some(StageId::ON_REVIEW)))
            .unwrap();
        assert_eq!(again.updated_at, first.updated_at);
    }

    #[test]
    fn a_new_task_can_start_in_a_stage() {
        let (mut store, id) = store_with_factory("t");
        let project_id = store.task(id).unwrap().project_id;
        let new = NewTask {
            project_id,
            title: "n".into(),
            stage: Some(StageId::PLANNING),
            ..Default::default()
        };
        assert_eq!(store.add_task(&new).unwrap().stage, Some(StageId::PLANNING));
    }

    #[test]
    fn a_stage_outside_the_project_is_refused_and_the_message_lists_the_valid_ones() {
        let (mut store, id) = store_with_factory("t");
        let old = StageId::parse("wip").unwrap();
        let Err(err @ Error::Rejected(Rejection::StageNotInProject { .. })) =
            store.update_task(id, stage_patch(Some(old)))
        else {
            panic!("an old id is refused");
        };
        let message = err.to_string();
        assert!(message.contains("'wip'"), "{message}");
        assert!(message.contains("in-progress"), "{message}");
        assert!(message.contains("planning"), "{message}");
    }

    #[test]
    fn the_unknown_stage_is_refused_on_write() {
        let (mut store, id) = store_with_factory("t");
        assert!(matches!(
            store.update_task(id, stage_patch(Some(StageId::UNKNOWN))),
            Err(Error::Rejected(_))
        ));
        let project_id = store.task(id).unwrap().project_id;
        let new = NewTask {
            project_id,
            title: "n".into(),
            stage: Some(StageId::UNKNOWN),
            ..Default::default()
        };
        assert!(matches!(store.add_task(&new), Err(Error::Rejected(_))));
        assert_eq!(store.task(id).unwrap().stage, None);
    }

    #[test]
    fn a_stage_the_database_has_that_is_not_an_id_reads_as_unknown() {
        let (store, id) = store_with_task("t");
        store
            .conn
            .execute("UPDATE tasks SET stage = 'Future Stage'", [])
            .unwrap();
        assert_eq!(store.task(id).unwrap().stage, Some(StageId::UNKNOWN));
    }

    #[test]
    fn completing_clears_the_stage_and_reopening_does_not_bring_it_back() {
        let (mut store, id) = store_with_factory("t");
        store
            .update_task(id, stage_patch(Some(StageId::IN_PROGRESS)))
            .unwrap();
        assert_eq!(store.complete_task(id).unwrap().stage, None);
        assert_eq!(store.uncomplete_task(id).unwrap().stage, None);

        store
            .update_task(id, stage_patch(Some(StageId::ON_REVIEW)))
            .unwrap();
        let task = store.complete_task_at(id, Utc::now()).unwrap();
        assert_eq!(task.stage, None);
        assert_eq!(store.uncomplete_task(id).unwrap().stage, None);
    }

    #[test]
    fn a_completed_task_cannot_be_given_a_stage() {
        let (mut store, id) = store_with_factory("t");
        store.complete_task(id).unwrap();
        assert!(matches!(
            store.update_task(id, stage_patch(Some(StageId::IN_PROGRESS))),
            Err(Error::Invalid(_))
        ));
        // Clearing the stage of a completed task is a patch that changes nothing.
        assert_eq!(
            store.update_task(id, stage_patch(None)).unwrap().stage,
            None
        );
    }

    #[test]
    fn the_stage_filter_lists_the_tasks_in_that_stage() {
        let (mut store, a) = store_with_factory("a");
        let project_id = store.task(a).unwrap().project_id;
        let b = store
            .add_task(&NewTask {
                project_id,
                title: "b".into(),
                ..Default::default()
            })
            .unwrap()
            .id;
        store
            .update_task(a, stage_patch(Some(StageId::IN_PROGRESS)))
            .unwrap();
        store
            .update_task(b, stage_patch(Some(StageId::READY)))
            .unwrap();
        assert_eq!(in_stage(&store, StageId::IN_PROGRESS), [a]);
        assert_eq!(in_stage(&store, StageId::READY), [b]);
        assert_eq!(in_stage(&store, StageId::ON_REVIEW), []);
        let count = store
            .count_tasks(&TaskFilter {
                stage: Some(StageId::IN_PROGRESS),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(count.total, 1);
    }
}
