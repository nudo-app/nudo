//! Tasks: adding, finding, listing, changing, completing, reordering, deleting and
//! restoring them. Their labels are read and written through `labels`.

use std::borrow::Cow;

use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta, Timelike, Utc};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::labels::{carry_labels, clean_label_names, label_ids, labels_change, set_task_labels};
use super::questions::check_stage_leaves;
use super::{
    SqlArgs, Store, TASK_COLS, attach_details, check_text, is_id_fragment, single, task_conditions,
    task_from_row,
};
use crate::api::Anchor;
use crate::model::{
    MAX_NOTES_CHARS, MAX_TITLE_CHARS, NewTask, ProjectId, StageId, StatusFilter, Task, TaskCount,
    TaskFilter, TaskId, TaskPatch,
};
use crate::text::{forbidden_in_line, forbidden_in_notes, normalize_line_breaks};
use crate::{Entity, Error, Rejection, Result, TextField};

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
        check_stage(new.stage)?;
        let tx = self.conn.transaction()?;
        let position = next_position(&tx, new.project_id, new.parent_id)?;
        tx.execute(
            "INSERT INTO tasks (id, project_id, parent_id, title, notes_md, due_date, position,
                                created_at, updated_at, due_time, stage)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9, ?10)",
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
                new.stage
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

    /// Non-deleted task whose ID starts or ends with `fragment`, for short IDs in the CLI
    /// (see [`crate::model::short_id`] for the form shown to users).
    pub fn find_task(&self, fragment: &str) -> Result<Task> {
        let fragment = fragment.trim().to_lowercase();
        if !is_id_fragment(&fragment) {
            return Err(Error::invalid_id(fragment));
        }
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {TASK_COLS} FROM tasks t
             WHERE t.deleted_at IS NULL AND (t.id LIKE ?1 || '%' OR t.id LIKE '%' || ?1)
             LIMIT 2"
        ))?;
        let found = stmt
            .query_map(params![fragment], task_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut task = single(found, Entity::Task, &fragment)?;
        attach_details(&self.conn, std::slice::from_mut(&mut task))?;
        Ok(task)
    }

    /// Non-deleted tasks matching the filter, in manual order. Parents and subtasks come
    /// mixed; callers group them by `parent_id`.
    pub fn list_tasks(&self, filter: &TaskFilter) -> Result<Vec<Task>> {
        let mut args = SqlArgs::new();
        let conditions = task_conditions(filter, &mut args)?;
        let mut sql = format!("SELECT {TASK_COLS} FROM tasks t WHERE {conditions}");
        sql += if filter.status == StatusFilter::Completed {
            " ORDER BY t.completed_at DESC, t.id DESC"
        } else {
            " ORDER BY t.project_id, t.position, t.id"
        };
        if let Some(limit) = filter.limit {
            args.push(Box::new(i64::try_from(limit).unwrap_or(i64::MAX)));
            sql += &format!(" LIMIT ?{}", args.len());
        }

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), task_from_row)?;
        let mut tasks = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        attach_details(&self.conn, &mut tasks)?;
        Ok(tasks)
    }

    /// Tasks matching a filter (its `limit` aside), per project.
    pub fn count_tasks(&self, filter: &TaskFilter) -> Result<TaskCount> {
        let mut args = SqlArgs::new();
        let conditions = task_conditions(filter, &mut args)?;
        let sql = format!(
            "SELECT t.project_id, count(*) FROM tasks t WHERE {conditions} GROUP BY t.project_id"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), |r| {
            Ok((r.get::<_, ProjectId>(0)?, r.get::<_, u64>(1)?))
        })?;
        let mut count = TaskCount::default();
        for row in rows {
            let (project, n) = row?;
            count.total += n;
            count.by_project.insert(project, n);
        }
        Ok(count)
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
            due_date,
            due_time,
            stage,
            project_id,
            parent_id,
            add_labels,
            remove_labels,
        } = patch;
        let task = self.live_task(id)?;
        let (mut patched, mut changed) = patched_task(&task, title, notes_md)?;
        changed.due_date = patch_due(&task, &mut patched, due_date, due_time)?;
        changed.stage = patch_stage(&task, &mut patched, stage)?;
        let add_labels = clean_label_names(&add_labels)?;
        let remove_labels = clean_label_names(&remove_labels)?;
        let target = self.project_moved_to(&task, project_id)?;
        let new_parent = parent_id.filter(|p| *p != task.parent_id);
        if let Some(parent) = new_parent {
            if target.is_some() {
                return Err(Error::Invalid(
                    "change a task's project and its parent separately".into(),
                ));
            }
            if let Some(parent) = parent {
                self.check_new_parent(&task, parent)?;
            }
        }
        // Nothing to write: the task keeps its `updated_at`, the database is not marked as
        // changed and the search index is left alone.
        if changed.none()
            && target.is_none()
            && new_parent.is_none()
            && !labels_change(&task, &add_labels, &remove_labels)
        {
            // A patch that removes a label the project has no label for fails, as it does
            // when it changes something else. The labels it removes are ones the task
            // doesn't have, so nothing is written and nothing is created.
            if !remove_labels.is_empty() {
                label_ids(
                    &self.conn,
                    task.project_id,
                    &remove_labels,
                    false,
                    Utc::now(),
                )?;
            }
            return Ok(task);
        }

        let now = Utc::now();
        let tx = self.conn.transaction()?;
        if let Some(project) = target {
            // Subtasks keep their positions, which only order them under their parent.
            // Deleted ones go too: a subtask is always in its parent's project.
            tx.execute(
                "UPDATE tasks SET project_id = ?2, updated_at = ?3 WHERE parent_id = ?1",
                params![id, project, now],
            )?;
            tx.execute(
                "UPDATE tasks SET project_id = ?2, position = ?3 WHERE id = ?1",
                params![id, project, next_position(&tx, project, None)?],
            )?;
            carry_labels(&tx, id, project, now)?;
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
        write_changed_fields(&tx, id, &patched, &changed, now)?;
        tx.commit()?;
        self.task(id)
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
        self.live_task(id)?;
        let now = Utc::now();
        self.conn.execute(
            "UPDATE tasks SET completed_from = CASE WHEN completed_at IS NULL THEN stage ELSE completed_from END,
                 completed_at = coalesce(completed_at, ?2), stage = NULL, updated_at = ?2
             WHERE id = ?1",
            params![id, now],
        )?;
        self.task(id)
    }

    /// Marks a task as done at a given time in the past, replacing any earlier completion time.
    /// A time slightly ahead of the server's clock is clamped to now.
    pub fn complete_task_at(&mut self, id: TaskId, at: DateTime<Utc>) -> Result<Task> {
        self.live_task(id)?;
        let now = Utc::now();
        let at = completion_time(at, now)?;
        self.conn.execute(
            "UPDATE tasks SET completed_from = CASE WHEN completed_at IS NULL THEN stage ELSE completed_from END,
                 completed_at = ?2, stage = NULL, updated_at = ?3
             WHERE id = ?1",
            params![id, at, now],
        )?;
        self.task(id)
    }

    /// Reopens a completed task. If it has open questions it goes back to `needs-input`;
    /// otherwise it has no stage (ADR 0103).
    pub fn uncomplete_task(&mut self, id: TaskId) -> Result<Task> {
        self.live_task(id)?;
        self.immediate(|store| {
            store.conn.execute(
                "UPDATE tasks SET completed_at = NULL, completed_from = NULL, updated_at = ?2 WHERE id = ?1",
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

        let tx = self.conn.transaction()?;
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

/// Applies the stage of a patch to `patched`, and says whether it changes. A stage this
/// build does not know is refused, and so is a stage on a completed task, which has none
/// (ADR 0072).
#[expect(
    clippy::option_option,
    reason = "a patch tells an absent field from null with Option<Option<T>>"
)]
fn patch_stage(task: &Task, patched: &mut Task, stage: Option<Option<StageId>>) -> Result<bool> {
    let Some(stage) = stage else {
        return Ok(false);
    };
    check_stage(stage)?;
    if stage.is_some() && task.is_completed() {
        return Err(Error::Invalid("a completed task has no stage".into()));
    }
    if stage != task.stage {
        check_stage_leaves(task, stage)?;
    }
    patched.stage = stage;
    Ok(stage != task.stage)
}

/// Only the stages of the flow can be written (ADR 0072, ADR 0112). The message lists the
/// valid ones, for a skill that still writes an old id such as `wip`.
fn check_stage(stage: Option<StageId>) -> Result<()> {
    match stage {
        Some(id) if id.flow_rank().is_none() => {
            let valid: Vec<&str> = StageId::FLOW.iter().map(StageId::as_str).collect();
            Err(Error::Invalid(format!(
                "unknown stage '{id}'; valid stages: {}",
                valid.join(", ")
            )))
        }
        _ => Ok(()),
    }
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
/// A title or notes may predate a rule (the title's length, control characters), so only
/// new ones are checked: sending back what is stored never fails. The notes may differ
/// from the stored ones and clean to the same text (a Windows line ending is a newline),
/// which is no change.
fn patched_task(
    task: &Task,
    title: Option<String>,
    notes_md: Option<String>,
) -> Result<(Task, Changed)> {
    let mut patched = task.clone();
    let mut changed = Changed::default();
    if let Some(title) = title.filter(|title| title.trim() != task.title) {
        patched.title = clean_title(&title)?.to_string();
        changed.title = true;
    }
    if let Some(notes) = notes_md.filter(|notes| *notes != task.notes_md) {
        let notes = clean_notes(&notes)?;
        changed.notes = notes.as_ref() != task.notes_md;
        patched.notes_md = notes.into_owned();
    }
    Ok((patched, changed))
}

/// Writes the fields of `task` that the patch changed. The title and the notes are only
/// written when they change, so a patch that leaves them alone does not rebuild the
/// search index.
fn write_changed_fields(
    tx: &Transaction,
    id: TaskId,
    task: &Task,
    changed: &Changed,
    now: DateTime<Utc>,
) -> Result<()> {
    let mut fields = Vec::new();
    if changed.title {
        fields.push("title = ?2");
    }
    if changed.notes {
        fields.push("notes_md = ?3");
    }
    if changed.due_date {
        fields.push("due_date = ?4");
        fields.push("due_time = ?5");
    }
    if changed.stage {
        fields.push("stage = ?6");
    }
    fields.push("updated_at = ?7");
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

/// Notes with their line ends as `\n`, rejected if they have a control character other
/// than a line break or a tab ([`forbidden_in_notes`]). `\r\n` and a lone `\r` become `\n`:
/// text copied from elsewhere often has them, and a raw `\r` would let text overwrite its
/// own line in a terminal.
fn clean_notes(notes: &str) -> Result<Cow<'_, str>> {
    let notes = normalize_line_breaks(notes);
    let chars = notes.chars().count();
    if chars > MAX_NOTES_CHARS {
        return Err(Error::Invalid(format!(
            "task notes can have at most {MAX_NOTES_CHARS} characters (these have {chars})"
        )));
    }
    check_text(&notes, TextField::Notes, forbidden_in_notes)?;
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::super::testing::store_with_task;
    use super::*;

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
        let (mut store, id) = store_with_task("t");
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
        let (mut store, id) = store_with_task("t");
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
        let (mut store, id) = store_with_task("t");
        let project_id = store.task(id).unwrap().project_id;
        let new = NewTask {
            project_id,
            title: "n".into(),
            stage: Some(StageId::PREPARING),
            ..Default::default()
        };
        assert_eq!(
            store.add_task(&new).unwrap().stage,
            Some(StageId::PREPARING)
        );
    }

    #[test]
    fn a_stage_outside_the_flow_is_refused_and_the_message_lists_the_valid_ones() {
        let (mut store, id) = store_with_task("t");
        let old = StageId::parse("wip").unwrap();
        let Err(Error::Invalid(message)) = store.update_task(id, stage_patch(Some(old))) else {
            panic!("an old id is refused");
        };
        assert!(message.contains("'wip'"), "{message}");
        assert!(message.contains("in-progress"), "{message}");
        assert!(message.contains("preparing"), "{message}");
    }

    #[test]
    fn the_unknown_stage_is_refused_on_write() {
        let (mut store, id) = store_with_task("t");
        assert!(matches!(
            store.update_task(id, stage_patch(Some(StageId::UNKNOWN))),
            Err(Error::Invalid(_))
        ));
        let project_id = store.task(id).unwrap().project_id;
        let new = NewTask {
            project_id,
            title: "n".into(),
            stage: Some(StageId::UNKNOWN),
            ..Default::default()
        };
        assert!(matches!(store.add_task(&new), Err(Error::Invalid(_))));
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
        let (mut store, id) = store_with_task("t");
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
        let (mut store, id) = store_with_task("t");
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
        let (mut store, a) = store_with_task("a");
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
