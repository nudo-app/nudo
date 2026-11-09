//! Database access: projects and tasks. Used by the server (`nudod`).

use std::borrow::Cow;
use std::path::Path;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::api::Anchor;
use crate::model::{
    DueFilter, InitOutcome, MAX_PROJECT_NAME_CHARS, MAX_TITLE_CHARS, MIN_ID_FRAGMENT_LEN, NewTask,
    Project, ProjectKind, ProjectPath, ProjectSummary, SHORT_ID_LEN, SearchHit, StatusFilter, Task,
    TaskCount, TaskFilter, TaskPatch,
};
use crate::project::ProjectIdentity;
use crate::text::{forbidden_in_line, forbidden_in_notes};
use crate::{Error, Result, TextField};

mod embedded {
    refinery::embed_migrations!("migrations");
}

pub const INBOX_KEY: &str = "inbox";

type SqlArgs = Vec<Box<dyn rusqlite::ToSql>>;

const PROJECT_COLS: &str = "id, key, name, kind, created_at, updated_at, archived_at";
/// Qualified with `t.`, so queries select them `FROM tasks t`.
const TASK_COLS: &str = "t.id, t.project_id, t.parent_id, t.title, t.notes_md, t.due_date, \
                         t.completed_at, t.position, t.created_at, t.updated_at, t.deleted_at";

/// Relative weights of title and notes when ranking search results that match in the
/// same place. bm25 penalises long rows, so no weight alone keeps title matches first.
const TITLE_WEIGHT: f64 = 10.0;
const NOTES_WEIGHT: f64 = 1.0;
/// Match markers in the raw notes snippet, and its length in words (FTS5 caps it at 64).
/// The markers are Unicode noncharacters, reserved for internal use, so unlike ASCII
/// control characters they don't turn up in pasted text, where they would read as matches.
const SNIPPET_OPEN: &str = "\u{FDD0}";
const SNIPPET_CLOSE: &str = "\u{FDD1}";
const SNIPPET_TOKENS: u32 = 12;

/// Below this gap between two neighbours, a new position would lose precision: the siblings
/// are renumbered instead.
const MIN_POSITION_GAP: f64 = 1e-6;

/// How far ahead of the server's clock a completion time may be, to absorb clock skew
/// between client and server. Times within it are clamped to the server's now.
const COMPLETION_CLOCK_SKEW: TimeDelta = TimeDelta::minutes(5);

pub struct Store {
    pub(crate) conn: Connection,
}

impl Store {
    /// Opens (or creates) the database in WAL mode and applies pending migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "foreign_keys", true)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        embedded::migrations::runner().run(&mut conn)?;
        Ok(Store { conn })
    }

    // ---- Projects ----

    /// Returns the project that `identity` belongs to on `machine`.
    ///
    /// - A git repo is a project automatically: it is found by any of its keys (the same repo
    ///   at another path or on another machine is the same project), then by known path (the
    ///   key changed: a directory that gained a remote, or a remote-less repo moved and linked
    ///   with [`Store::link_path`]), and created otherwise. When its keys belong to several
    ///   projects, the one already at this path wins, and projects are never merged. Keys
    ///   that are free are remembered as aliases of the project.
    /// - A plain directory belongs to the nearest project at or above it on this machine.
    ///   It is never created here: that takes an explicit [`Store::init_project`].
    ///
    /// For a git repo, the resolved path is recorded as an alias of the project, unless it
    /// already belongs to a directory project: that mapping is kept and a warning is logged.
    /// Nothing is recorded for a plain directory.
    pub fn resolve_project(
        &mut self,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<Project> {
        self.resolve(identity, machine, true)
    }

    /// Like [`Store::resolve_project`], but a git repo with no project yet fails with
    /// [`Error::NoProject`] instead of getting one. A client uses this to check whether a
    /// repo keyed by its path has moved before a new project is created for it.
    pub fn resolve_existing_project(
        &mut self,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<Project> {
        self.resolve(identity, machine, false)
    }

    fn resolve(
        &mut self,
        identity: &ProjectIdentity,
        machine: &str,
        create: bool,
    ) -> Result<Project> {
        let path = identity.root.to_string_lossy();
        if identity.kind != ProjectKind::Git {
            return match nearest_project_path(&self.conn, machine, &identity.root)? {
                Some((id, _)) => self.project(id),
                None => Err(Error::NoProject(path.into_owned())),
            };
        }

        let now = Utc::now();
        let tx = self.conn.transaction()?;

        let here = project_at_path(&tx, machine, &path)?;
        let mut owners = Vec::new();
        for key in identity_keys(identity) {
            owners.extend(project_by_any_key(&tx, key)?);
        }
        let by_key = match owners.iter().position(|p| Some(p.id) == here) {
            Some(at_this_path) => Some(owners.swap_remove(at_this_path)),
            None => owners.into_iter().next(),
        };
        let project = match by_key {
            // A directory project that became a repo without a remote keeps its key.
            Some(project) if project.kind != identity.kind => {
                set_kind(&tx, project.id, identity.kind)?
            }
            Some(project) => project,
            // The name stays: the directory is the same, and it may have been renamed.
            None => match here {
                Some(id) => {
                    tx.execute(
                        "UPDATE projects SET key = ?2, kind = ?3, updated_at = ?4
                         WHERE id = ?1",
                        params![id.to_string(), identity.key, identity.kind.as_str(), now],
                    )?;
                    get_project_in(&tx, id)?
                }
                None if create => {
                    insert_project(&tx, &identity.key, &identity.name, identity.kind, now)?
                }
                None => return Err(Error::NoProject(path.into_owned())),
            },
        };

        match project_at_path(&tx, machine, &path)? {
            Some(existing)
                if existing != project.id
                    && get_project_in(&tx, existing)?.kind == ProjectKind::Dir =>
            {
                tracing::warn!(
                    path = %path,
                    machine,
                    dir_project = %existing,
                    repo_project = %project.id,
                    "path belongs to a directory project; not re-pointing it to the repo's project"
                );
            }
            _ => upsert_path(&tx, machine, &path, project.id)?,
        }
        for key in identity_keys(identity) {
            // Its own key is not an alias, and a key of another project stays with it.
            tx.execute(
                "INSERT OR IGNORE INTO project_keys (key, project_id)
                 SELECT ?1, ?2 WHERE NOT EXISTS (SELECT 1 FROM projects WHERE key = ?1)",
                params![key, project.id.to_string()],
            )?;
        }
        tx.commit()?;
        Ok(project)
    }

    /// Turns a directory into a project (`nudo init`). Idempotent.
    ///
    /// A directory may sit inside another directory project: from then on it wins over that
    /// project for its own subdirectories, and tasks stay where they are in both directions.
    /// Projects around and below it are reported in [`InitOutcome::parent`] and
    /// [`InitOutcome::nested_paths`] so the caller can tell. A git repo can't contain
    /// projects, so a new one can't be created inside it.
    /// A git repo needs no init; for one, this is the same as [`Store::resolve_project`], and
    /// `nested_paths` tells which directory projects were left inside it.
    pub fn init_project(
        &mut self,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<InitOutcome> {
        if identity.kind == ProjectKind::Git {
            let project = self.resolve_project(identity, machine)?;
            let nested_paths = paths_below(
                &self.conn,
                machine,
                &identity.root,
                project.id,
                Some(ProjectKind::Dir),
            )?;
            return Ok(InitOutcome {
                project,
                nested_paths,
                parent: None,
            });
        }

        let root = &identity.root;
        let path = root.to_string_lossy();
        let tx = self.conn.transaction()?;

        let project = match project_at_path(&tx, machine, &path)? {
            Some(id) => {
                let project = get_project_in(&tx, id)?;
                // A repo keyed by this path is gone if the directory no longer is one.
                if project.kind == ProjectKind::Git && project.key == path {
                    set_kind(&tx, id, identity.kind)?
                } else {
                    project
                }
            }
            None => {
                if let Some(existing) = query_project(&tx, "WHERE key = ?1", params![identity.key])?
                {
                    return Err(Error::ProjectExists {
                        key: existing.key,
                        name: existing.name,
                    });
                }
                refuse_inside_repo(&tx, machine, root)?;
                let project = insert_project(
                    &tx,
                    &identity.key,
                    &identity.name,
                    identity.kind,
                    Utc::now(),
                )?;
                upsert_path(&tx, machine, &path, project.id)?;
                project
            }
        };

        let nested_paths = paths_below(&tx, machine, root, project.id, None)?;

        let parent = match root.parent() {
            Some(dir) => nearest_project_path(&tx, machine, dir)?,
            None => None,
        };
        let parent = parent
            .filter(|(id, _)| *id != project.id)
            .map(|(id, _)| get_project_in(&tx, id))
            .transpose()?;

        tx.commit()?;
        Ok(InitOutcome {
            project,
            nested_paths,
            parent,
        })
    }

    /// Links a path to an existing project (e.g. after moving a repo without a remote)
    /// and returns that project. Fails if the path belongs to another project, or if a
    /// directory project would end up inside a git repo.
    pub fn link_path(&mut self, project_id: Uuid, machine: &str, path: &str) -> Result<Project> {
        let project = self.project(project_id)?;
        if let Some(owner) = project_at_path(&self.conn, machine, path)?
            && owner != project_id
        {
            return Err(Error::PathTaken {
                path: path.to_string(),
                name: get_project_in(&self.conn, owner)?.name,
            });
        }
        if project.kind == ProjectKind::Dir {
            refuse_inside_repo(&self.conn, machine, Path::new(path))?;
        }
        upsert_path(&self.conn, machine, path, project_id)?;
        Ok(project)
    }

    /// Moves a project from `from` to `to` on `machine`: unlike [`Store::link_path`], the old
    /// path stops belonging to it. What was derived from the old path follows: a key equal
    /// to `from`, and a name equal to its last component.
    ///
    /// Fails, changing nothing, if `from` is not a path of the project, if `to` already
    /// belongs to another project, or if a directory project would end up inside a git repo.
    pub fn move_project(
        &mut self,
        project_id: Uuid,
        machine: &str,
        from: &str,
        to: &str,
    ) -> Result<Project> {
        let tx = self.conn.transaction()?;
        let project = get_project_in(&tx, project_id)?;

        if from == to {
            return Err(Error::Invalid(format!("project is already at '{to}'")));
        }
        if project_at_path(&tx, machine, from)? != Some(project_id) {
            return Err(Error::NotFound(format!(
                "path '{from}' of project '{}'",
                project.name
            )));
        }
        tx.execute(
            "DELETE FROM project_paths WHERE machine = ?1 AND path = ?2",
            params![machine, from],
        )?;

        if let Some(owner) = project_at_path(&tx, machine, to)?
            && owner != project_id
        {
            return Err(Error::PathTaken {
                path: to.to_string(),
                name: get_project_in(&tx, owner)?.name,
            });
        }
        if project.kind == ProjectKind::Dir {
            refuse_inside_repo(&tx, machine, Path::new(to))?;
        }
        upsert_path(&tx, machine, to, project_id)?;

        let key_moves = project.key == from;
        if key_moves
            && let Some(owner) = query_project(&tx, "WHERE key = ?1", params![to])?
            && owner.id != project_id
        {
            return Err(Error::PathTaken {
                path: to.to_string(),
                name: owner.name,
            });
        }
        let basename = |path: &str| {
            Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
        };
        let name = match (basename(from), basename(to)) {
            (Some(old), Some(new)) if old == project.name => {
                check_text(&new, TextField::ProjectName, forbidden_in_line)?;
                new
            }
            _ => project.name,
        };
        tx.execute(
            "UPDATE projects SET key = ?2, name = ?3, updated_at = ?4 WHERE id = ?1",
            params![
                project_id.to_string(),
                if key_moves { to } else { project.key.as_str() },
                name,
                Utc::now()
            ],
        )?;
        let project = get_project_in(&tx, project_id)?;
        tx.commit()?;
        Ok(project)
    }

    /// Every project path on `machine`.
    pub fn project_paths(&self, machine: &str) -> Result<Vec<ProjectPath>> {
        let mut stmt = self.conn.prepare(
            "SELECT project_id, path FROM project_paths WHERE machine = ?1 ORDER BY path",
        )?;
        let rows = stmt.query_map(params![machine], |r| {
            Ok(ProjectPath {
                project_id: uuid_at(r, 0)?,
                path: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The inbox, for tasks without a project. Created on first use.
    pub fn inbox(&mut self) -> Result<Project> {
        if let Some(p) = query_project(&self.conn, "WHERE key = ?1", params![INBOX_KEY])? {
            return Ok(p);
        }
        insert_project(
            &self.conn,
            INBOX_KEY,
            "Inbox",
            ProjectKind::Inbox,
            Utc::now(),
        )
    }

    pub fn project(&self, id: Uuid) -> Result<Project> {
        get_project_in(&self.conn, id)
    }

    pub fn project_by_key(&self, key: &str) -> Result<Option<Project>> {
        query_project(&self.conn, "WHERE key = ?1", params![key])
    }

    /// Non-archived projects with their number of open (non-deleted) tasks and, given the
    /// client's `today`, how many of those are overdue (0 without it).
    ///
    /// Most used first: the inbox, then projects with open tasks by their last activity (the
    /// newest `updated_at` among their non-deleted tasks), then projects without open tasks
    /// by their newest completion, empty ones last. Ties go by name, then id.
    pub fn list_projects(&self, today: Option<NaiveDate>) -> Result<Vec<ProjectSummary>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {PROJECT_COLS},
                    (SELECT count(*) FROM tasks t
                     WHERE t.project_id = p.id AND t.deleted_at IS NULL AND t.completed_at IS NULL) AS open_tasks,
                    (SELECT count(*) FROM tasks t
                     WHERE t.project_id = p.id AND t.deleted_at IS NULL AND t.completed_at IS NULL
                       AND ?1 IS NOT NULL AND t.due_date < ?1) AS overdue_tasks,
                    (SELECT max(t.updated_at) FROM tasks t
                     WHERE t.project_id = p.id AND t.deleted_at IS NULL) AS last_activity,
                    (SELECT max(t.completed_at) FROM tasks t
                     WHERE t.project_id = p.id AND t.deleted_at IS NULL) AS last_completed
             FROM projects p
             WHERE archived_at IS NULL
             ORDER BY kind = 'inbox' DESC,
                      open_tasks > 0 DESC,
                      CASE WHEN open_tasks > 0 THEN last_activity ELSE last_completed END DESC,
                      name COLLATE NOCASE, id"
        ))?;
        let rows = stmt.query_map(params![today], |r| {
            Ok(ProjectSummary {
                project: project_from_row(r)?,
                open_tasks: r.get::<_, i64>("open_tasks")? as u64,
                overdue_tasks: r.get::<_, i64>("overdue_tasks")? as u64,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Changes what a project is called. Only the name: its key, paths and tasks stay, and
    /// resolving or moving it later keeps the new name. Names need not be unique. The inbox
    /// can't be renamed.
    pub fn rename_project(&mut self, id: Uuid, name: &str) -> Result<Project> {
        if self.project(id)?.kind == ProjectKind::Inbox {
            return Err(Error::Invalid("the inbox can't be renamed".into()));
        }
        let name = clean_project_name(name)?;
        self.conn.execute(
            "UPDATE projects SET name = ?2, updated_at = ?3 WHERE id = ?1",
            params![id.to_string(), name, Utc::now()],
        )?;
        self.project(id)
    }

    /// Removes a project, its paths and all its tasks, the soft-deleted ones included. Unlike
    /// a deleted task this is for good: its key is free again, so a git repo gets a new,
    /// empty project the next time it is resolved. The inbox can't be deleted.
    pub fn delete_project(&mut self, id: Uuid) -> Result<()> {
        let tx = self.conn.transaction()?;
        if get_project_in(&tx, id)?.kind == ProjectKind::Inbox {
            return Err(Error::Invalid("the inbox can't be deleted".into()));
        }
        let id = id.to_string();
        // A subtask is always in its parent's project, and foreign keys are checked at the
        // end of the statement, so parents and subtasks can go in the same one.
        tx.execute("DELETE FROM tasks WHERE project_id = ?1", params![id])?;
        tx.execute(
            "DELETE FROM project_paths WHERE project_id = ?1",
            params![id],
        )?;
        tx.execute(
            "DELETE FROM project_keys WHERE project_id = ?1",
            params![id],
        )?;
        tx.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
        tx.commit()?;
        Ok(())
    }

    // ---- Tasks ----

    pub fn add_task(&mut self, new: NewTask) -> Result<Task> {
        let title = clean_title(&new.title)?;
        let notes = clean_notes(&new.notes_md)?;
        self.project(new.project_id)?;
        if let Some(parent_id) = new.parent_id {
            let parent = self.live_task(parent_id)?;
            if parent.project_id != new.project_id {
                return Err(Error::Invalid(
                    "a subtask must be in the same project as its parent".into(),
                ));
            }
            if parent.parent_id.is_some() {
                return Err(Error::Invalid(
                    "only one level of subtasks is supported".into(),
                ));
            }
        }

        let id = Uuid::now_v7();
        let now = Utc::now();
        let tx = self.conn.transaction()?;
        let position = next_position(&tx, new.project_id, new.parent_id)?;
        tx.execute(
            "INSERT INTO tasks (id, project_id, parent_id, title, notes_md, due_date, position,
                                created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
            params![
                id.to_string(),
                new.project_id.to_string(),
                new.parent_id.map(|p| p.to_string()),
                title,
                notes,
                new.due_date,
                position,
                now
            ],
        )?;
        tx.commit()?;
        self.task(id)
    }

    /// Task by ID (deleted ones included; see [`Self::live_task`] to exclude them).
    pub fn task(&self, id: Uuid) -> Result<Task> {
        self.conn
            .query_row(
                &format!("SELECT {TASK_COLS} FROM tasks t WHERE t.id = ?1"),
                params![id.to_string()],
                task_from_row,
            )
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("task {id}")))
    }

    /// Task by ID, `NotFound` if it was deleted.
    pub fn live_task(&self, id: Uuid) -> Result<Task> {
        let task = self.task(id)?;
        if task.deleted_at.is_some() {
            return Err(Error::NotFound(format!("task {id}")));
        }
        Ok(task)
    }

    /// Non-deleted task whose ID starts or ends with `fragment`, for short IDs in the CLI
    /// (see [`crate::model::short_id`] for the form shown to users).
    pub fn find_task(&self, fragment: &str) -> Result<Task> {
        let fragment = fragment.trim().to_lowercase();
        if fragment.len() < MIN_ID_FRAGMENT_LEN
            || !fragment.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
        {
            return Err(Error::Invalid(format!("invalid ID: '{fragment}'")));
        }
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {TASK_COLS} FROM tasks t
             WHERE t.deleted_at IS NULL AND (t.id LIKE ?1 || '%' OR t.id LIKE '%' || ?1)
             LIMIT 2"
        ))?;
        let mut found = stmt
            .query_map(params![fragment], task_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        match found.len() {
            0 => Err(Error::NotFound(format!("task {fragment}"))),
            1 => Ok(found.remove(0)),
            _ => Err(Error::Ambiguous(fragment)),
        }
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
        Ok(rows.collect::<rusqlite::Result<_>>()?)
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
            Ok((uuid_at(r, 0)?, r.get::<_, i64>(1)? as u64))
        })?;
        let mut count = TaskCount::default();
        for row in rows {
            let (project, n) = row?;
            count.total += n;
            count.by_project.insert(project, n);
        }
        Ok(count)
    }

    pub fn update_task(&mut self, id: Uuid, patch: TaskPatch) -> Result<Task> {
        let mut task = self.live_task(id)?;
        // A title or notes may predate a rule (the title's length, control characters), so
        // only new ones are checked: sending back what is stored never fails.
        if let Some(title) = patch.title.filter(|title| title.trim() != task.title) {
            task.title = clean_title(&title)?.to_string();
        }
        if let Some(notes) = patch.notes_md.filter(|notes| *notes != task.notes_md) {
            task.notes_md = clean_notes(&notes)?.into_owned();
        }
        if let Some(due) = patch.due_date {
            task.due_date = due;
        }
        let target = patch.project_id.filter(|p| *p != task.project_id);
        if let Some(project) = target {
            self.project(project)?;
            if task.parent_id.is_some() {
                return Err(Error::Invalid("a subtask moves with its parent".into()));
            }
        }

        let now = Utc::now();
        let tx = self.conn.transaction()?;
        if let Some(project) = target {
            // Subtasks keep their positions, which only order them under their parent.
            // Deleted ones go too: a subtask is always in its parent's project.
            tx.execute(
                "UPDATE tasks SET project_id = ?2, updated_at = ?3 WHERE parent_id = ?1",
                params![id.to_string(), project.to_string(), now],
            )?;
            tx.execute(
                "UPDATE tasks SET project_id = ?2, position = ?3 WHERE id = ?1",
                params![
                    id.to_string(),
                    project.to_string(),
                    next_position(&tx, project, None)?
                ],
            )?;
        }
        tx.execute(
            "UPDATE tasks SET title = ?2, notes_md = ?3, due_date = ?4, updated_at = ?5 WHERE id = ?1",
            params![id.to_string(), task.title, task.notes_md, task.due_date, now],
        )?;
        tx.commit()?;
        self.task(id)
    }

    /// Marks a task as done. Subtasks are left alone: a task may be closed with open subtasks.
    pub fn complete_task(&mut self, id: Uuid) -> Result<Task> {
        self.live_task(id)?;
        let now = Utc::now();
        self.conn.execute(
            "UPDATE tasks SET completed_at = coalesce(completed_at, ?2), updated_at = ?2 WHERE id = ?1",
            params![id.to_string(), now],
        )?;
        self.task(id)
    }

    /// Marks a task as done at a given time in the past, replacing any earlier completion time.
    /// A time slightly ahead of the server's clock is clamped to now.
    pub fn complete_task_at(&mut self, id: Uuid, at: DateTime<Utc>) -> Result<Task> {
        self.live_task(id)?;
        let now = Utc::now();
        if at > now + COMPLETION_CLOCK_SKEW {
            return Err(Error::Invalid(
                "completion time cannot be in the future".into(),
            ));
        }
        let at = at.min(now);
        self.conn.execute(
            "UPDATE tasks SET completed_at = ?2, updated_at = ?3 WHERE id = ?1",
            params![id.to_string(), at, now],
        )?;
        self.task(id)
    }

    pub fn uncomplete_task(&mut self, id: Uuid) -> Result<Task> {
        self.live_task(id)?;
        self.conn.execute(
            "UPDATE tasks SET completed_at = NULL, updated_at = ?2 WHERE id = ?1",
            params![id.to_string(), Utc::now()],
        )?;
        self.task(id)
    }

    /// Places a task right next to one of its siblings (same project, same parent), among all
    /// live siblings, completed ones included. The new position is the midpoint of the two
    /// tasks around the gap, or one past the end; when the gap is too small, the siblings
    /// are renumbered in the same transaction. Only the moved task gets a new `updated_at`.
    /// Subtasks of the moved task keep their positions: those only order them under it.
    pub fn reorder_task(&mut self, id: Uuid, anchor: Anchor) -> Result<Task> {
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
        let mut siblings: Vec<(String, f64)> = {
            let mut stmt = tx.prepare(
                "SELECT id, position FROM tasks
                 WHERE project_id = ?1 AND parent_id IS ?2 AND deleted_at IS NULL AND id != ?3
                 ORDER BY position, id",
            )?;
            stmt.query_map(
                params![
                    task.project_id.to_string(),
                    task.parent_id.map(|p| p.to_string()),
                    id.to_string()
                ],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?
            .collect::<rusqlite::Result<_>>()?
        };
        let at = siblings
            .iter()
            .position(|(sibling, _)| *sibling == neighbour_id.to_string())
            .ok_or_else(|| Error::NotFound(format!("task {neighbour_id}")))?;
        // Index in `siblings` where the moved task goes.
        let slot = if after { at + 1 } else { at };
        let lo = slot.checked_sub(1).map(|i| siblings[i].1);
        let hi = siblings.get(slot).map(|s| s.1);
        let position = match (lo, hi) {
            (Some(lo), Some(hi)) => Some((lo + hi) / 2.0)
                .filter(|mid| hi - lo >= MIN_POSITION_GAP && *mid > lo && *mid < hi),
            (Some(lo), None) => Some(lo + 1.0),
            (None, Some(hi)) => Some(hi - 1.0),
            (None, None) => Some(1.0),
        };
        let now = Utc::now();
        match position {
            Some(position) => {
                tx.execute(
                    "UPDATE tasks SET position = ?2, updated_at = ?3 WHERE id = ?1",
                    params![id.to_string(), position, now],
                )?;
            }
            None => {
                siblings.insert(slot, (id.to_string(), 0.0));
                for (n, (sibling, _)) in siblings.iter().enumerate() {
                    tx.execute(
                        "UPDATE tasks SET position = ?2 WHERE id = ?1",
                        params![sibling, (n + 1) as f64],
                    )?;
                }
                tx.execute(
                    "UPDATE tasks SET updated_at = ?2 WHERE id = ?1",
                    params![id.to_string(), now],
                )?;
            }
        }
        tx.commit()?;
        self.task(id)
    }

    /// Soft-deletes a task and its subtasks. [`Self::restore_task`] brings them back.
    pub fn delete_task(&mut self, id: Uuid) -> Result<()> {
        self.live_task(id)?;
        self.conn.execute(
            "UPDATE tasks SET deleted_at = ?2, updated_at = ?2
             WHERE (id = ?1 OR parent_id = ?1) AND deleted_at IS NULL",
            params![id.to_string(), Utc::now()],
        )?;
        Ok(())
    }

    /// Undoes [`Self::delete_task`]: brings back the task and the subtasks that delete
    /// removed with it, which share its `deleted_at`. Subtasks deleted earlier stay deleted.
    pub fn restore_task(&mut self, id: Uuid) -> Result<Task> {
        let task = self.task(id)?;
        let Some(deleted_at) = task.deleted_at else {
            return Err(Error::Invalid("task is not deleted".into()));
        };
        if let Some(parent) = task.parent_id
            && self.task(parent)?.deleted_at.is_some()
        {
            return Err(Error::Invalid("its parent task is deleted".into()));
        }
        self.project(task.project_id)?;
        self.conn.execute(
            "UPDATE tasks SET deleted_at = NULL, updated_at = ?3
             WHERE id = ?1 OR (parent_id = ?1 AND deleted_at = ?2)",
            params![id.to_string(), deleted_at, Utc::now()],
        )?;
        self.task(id)
    }

    /// Removes for good the tasks deleted before `before`. Returns how many were removed.
    ///
    /// A parent and its subtasks go in the same statement, as foreign keys are checked at
    /// its end. A deleted task that still has a subtask not being purged is kept, so the
    /// purge never breaks a `parent_id`. That can't happen today (deleting a task deletes
    /// its subtasks, and a subtask can't be restored under a deleted parent), but the guard
    /// keeps the statement safe. The search index is cleaned by the `tasks_fts` trigger.
    pub fn purge_deleted_tasks(&mut self, before: DateTime<Utc>) -> Result<usize> {
        let tx = self.conn.transaction()?;
        // `before` is bound as a `DateTime`, so it has the same text form as `deleted_at`
        // and the string comparison orders them correctly.
        let purged = tx.execute(
            "DELETE FROM tasks
             WHERE deleted_at IS NOT NULL AND deleted_at < ?1
               AND NOT EXISTS (
                 SELECT 1 FROM tasks c
                 WHERE c.parent_id = tasks.id
                   AND (c.deleted_at IS NULL OR c.deleted_at >= ?1))",
            params![before],
        )?;
        tx.commit()?;
        Ok(purged)
    }

    /// Rebuilds the database file to give free pages back to the file system. In WAL mode
    /// the rebuilt pages land in the WAL first, so a checkpoint follows to shrink the main
    /// file right away. Must not run inside a transaction.
    pub fn vacuum(&self) -> Result<()> {
        self.conn.execute_batch("VACUUM")?;
        // Returns a row (busy, log, checkpointed), which `execute_batch` discards. It is a
        // no-op for an in-memory database.
        self.conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        Ok(())
    }

    /// Full-text search over title and notes, ignoring case and accents. Every word must
    /// match the start of a word in the task (`docker` finds "Dockerfile"). Takes the same
    /// filter as [`Self::list_tasks`] (so open tasks by default), best matches first:
    /// tasks that match in the title, then those that match only in the notes. A query
    /// that is a task ID, or a prefix of a short ID (see [`crate::model::short_id`]), also
    /// returns that task, ahead of the text matches.
    pub fn search(&self, query: &str, filter: &TaskFilter) -> Result<Vec<SearchHit>> {
        let mut hits = self.search_by_id(query, filter)?;
        // Quote each word so user input is never parsed as FTS5 syntax (`C++`, `-x`, `"`).
        let query = query
            .split_whitespace()
            .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" ");
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let mut args: SqlArgs = vec![Box::new(query)];
        let conditions = task_conditions(filter, &mut args)?;
        // `highlight` changes a column only if it matched.
        let mut sql = format!(
            "SELECT {TASK_COLS},
                    CASE WHEN highlight(tasks_fts, 1, '{SNIPPET_OPEN}', '') <> t.notes_md
                         THEN snippet(tasks_fts, 1, '{SNIPPET_OPEN}', '{SNIPPET_CLOSE}', '…', {SNIPPET_TOKENS})
                    END
             FROM tasks_fts f JOIN tasks t ON t.rowid = f.rowid
             WHERE tasks_fts MATCH ?1 AND {conditions}
             ORDER BY highlight(tasks_fts, 0, '{SNIPPET_OPEN}', '') = t.title,
                      bm25(tasks_fts, {TITLE_WEIGHT}, {NOTES_WEIGHT})"
        );
        if let Some(limit) = filter.limit {
            args.push(Box::new(i64::try_from(limit).unwrap_or(i64::MAX)));
            sql += &format!(" LIMIT ?{}", args.len());
        }

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), search_hit_from_row)?;
        for hit in rows {
            let hit = hit?;
            if !hits.iter().any(|h| h.task.id == hit.task.id) {
                hits.push(hit);
            }
        }
        if let Some(limit) = filter.limit {
            hits.truncate(limit.try_into().unwrap_or(usize::MAX));
        }
        Ok(hits)
    }

    /// Tasks matching the filter whose full ID is `query`, or whose short ID starts with
    /// it; nothing if `query` doesn't look like an ID (as in [`Self::find_task`]).
    fn search_by_id(&self, query: &str, filter: &TaskFilter) -> Result<Vec<SearchHit>> {
        let fragment = query.trim().to_lowercase();
        if fragment.len() < MIN_ID_FRAGMENT_LEN
            || !fragment.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
        {
            return Ok(Vec::new());
        }
        // Only hex digits and `-` get here, so `LIKE` sees no `%` or `_` from the user.
        let mut args: SqlArgs = vec![Box::new(fragment)];
        let conditions = task_conditions(filter, &mut args)?;
        let mut sql = format!(
            "SELECT {TASK_COLS}, NULL FROM tasks t
             WHERE (t.id = ?1 OR substr(t.id, -{SHORT_ID_LEN}) LIKE ?1 || '%') AND {conditions}
             ORDER BY t.id"
        );
        if let Some(limit) = filter.limit {
            args.push(Box::new(i64::try_from(limit).unwrap_or(i64::MAX)));
            sql += &format!(" LIMIT ?{}", args.len());
        }
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), search_hit_from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

/// A search result from a row of task columns followed by the raw notes snippet, if any.
fn search_hit_from_row(r: &rusqlite::Row) -> rusqlite::Result<SearchHit> {
    Ok(SearchHit {
        task: task_from_row(r)?,
        snippet: r
            .get::<_, Option<String>>(11)?
            .as_deref()
            .map(notes_snippet),
    })
}

/// Turns FTS5's snippet of the notes into one line with the matches in `**bold**`.
fn notes_snippet(raw: &str) -> String {
    // In the result `**` means a match and nothing else, so the notes' own Markdown
    // emphasis goes, including a single `*` touching a match. That can leave two matches
    // touching, as in `docker*compose`, so they get a space.
    let text = raw
        .replace("**", "")
        .replace(&format!("*{SNIPPET_OPEN}"), SNIPPET_OPEN)
        .replace(&format!("{SNIPPET_CLOSE}*"), SNIPPET_CLOSE)
        .replace(
            &format!("{SNIPPET_CLOSE}{SNIPPET_OPEN}"),
            &format!("{SNIPPET_CLOSE} {SNIPPET_OPEN}"),
        );
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    line.replace(SNIPPET_OPEN, "**")
        .replace(SNIPPET_CLOSE, "**")
}

/// Skips no-op updates so that resolving a known project doesn't count as a change for backups.
/// Position after the last task of a project, or of a parent within it.
fn next_position(conn: &Connection, project: Uuid, parent: Option<Uuid>) -> Result<f64> {
    Ok(conn.query_row(
        "SELECT coalesce(max(position), 0) + 1 FROM tasks
         WHERE project_id = ?1 AND parent_id IS ?2",
        params![project.to_string(), parent.map(|p| p.to_string())],
        |r| r.get(0),
    )?)
}

fn upsert_path(conn: &Connection, machine: &str, path: &str, project_id: Uuid) -> Result<()> {
    conn.execute(
        "INSERT INTO project_paths (machine, path, project_id) VALUES (?1, ?2, ?3)
         ON CONFLICT (machine, path) DO UPDATE SET project_id = excluded.project_id
         WHERE project_paths.project_id IS NOT excluded.project_id",
        params![machine, path, project_id.to_string()],
    )?;
    Ok(())
}

fn project_at_path(conn: &Connection, machine: &str, path: &str) -> Result<Option<Uuid>> {
    Ok(conn
        .query_row(
            "SELECT project_id FROM project_paths WHERE machine = ?1 AND path = ?2",
            params![machine, path],
            |r| uuid_at(r, 0),
        )
        .optional()?)
}

/// The project registered at `path` or the closest directory above it, with that path.
fn nearest_project_path(
    conn: &Connection,
    machine: &str,
    path: &Path,
) -> Result<Option<(Uuid, String)>> {
    for candidate in path.ancestors() {
        let candidate = candidate.to_string_lossy();
        if let Some(id) = project_at_path(conn, machine, &candidate)? {
            return Ok(Some((id, candidate.into_owned())));
        }
    }
    Ok(None)
}

fn set_kind(conn: &Connection, id: Uuid, kind: ProjectKind) -> Result<Project> {
    conn.execute(
        "UPDATE projects SET kind = ?2, updated_at = ?3 WHERE id = ?1",
        params![id.to_string(), kind.as_str(), Utc::now()],
    )?;
    get_project_in(conn, id)
}

/// Paths below `root` that belong to other projects, optionally of one kind only.
fn paths_below(
    conn: &Connection,
    machine: &str,
    root: &Path,
    project_id: Uuid,
    kind: Option<ProjectKind>,
) -> Result<Vec<String>> {
    let path = root.to_string_lossy();
    let prefix = if path.ends_with('/') {
        path.to_string()
    } else {
        format!("{path}/")
    };
    let paths = conn
        .prepare(
            "SELECT pp.path FROM project_paths pp
             JOIN projects p ON p.id = pp.project_id
             WHERE pp.machine = ?1 AND substr(pp.path, 1, length(?2)) = ?2
               AND pp.project_id <> ?3 AND (?4 IS NULL OR p.kind = ?4)
             ORDER BY pp.path",
        )?
        .query_map(
            params![
                machine,
                prefix,
                project_id.to_string(),
                kind.map(ProjectKind::as_str)
            ],
            |r| r.get(0),
        )?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(paths)
}

/// Fails if a git repo project contains `path`, however far up.
fn refuse_inside_repo(conn: &Connection, machine: &str, path: &Path) -> Result<()> {
    for candidate in path.ancestors().skip(1) {
        let candidate = candidate.to_string_lossy();
        let Some(id) = project_at_path(conn, machine, &candidate)? else {
            continue;
        };
        let owner = get_project_in(conn, id)?;
        if owner.kind == ProjectKind::Git {
            return Err(Error::NestedProject {
                path: path.to_string_lossy().into_owned(),
                ancestor: candidate.into_owned(),
                name: owner.name,
            });
        }
    }
    Ok(())
}

/// Every key of an identity, the main one first.
fn identity_keys(identity: &ProjectIdentity) -> impl Iterator<Item = &String> {
    std::iter::once(&identity.key).chain(&identity.aliases)
}

/// The project a key belongs to, as its own or as an alias.
fn project_by_any_key(conn: &Connection, key: &str) -> Result<Option<Project>> {
    query_project(
        conn,
        "WHERE key = ?1 OR id = (SELECT project_id FROM project_keys WHERE key = ?1)",
        params![key],
    )
}

fn insert_project(
    conn: &Connection,
    key: &str,
    name: &str,
    kind: ProjectKind,
    now: DateTime<Utc>,
) -> Result<Project> {
    // Names come from directory names too: one with control characters can't be a project.
    check_text(name, TextField::ProjectName, forbidden_in_line)?;
    let id = Uuid::now_v7();
    conn.execute(
        "INSERT INTO projects (id, key, name, kind, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![id.to_string(), key, name, kind.as_str(), now],
    )?;
    get_project_in(conn, id)
}

fn get_project_in(conn: &Connection, id: Uuid) -> Result<Project> {
    query_project(conn, "WHERE id = ?1", params![id.to_string()])?
        .ok_or_else(|| Error::NotFound(format!("project {id}")))
}

fn query_project(
    conn: &Connection,
    filter: &str,
    args: impl rusqlite::Params,
) -> Result<Option<Project>> {
    Ok(conn
        .query_row(
            &format!("SELECT {PROJECT_COLS} FROM projects {filter}"),
            args,
            project_from_row,
        )
        .optional()?)
}

fn project_from_row(r: &Row) -> rusqlite::Result<Project> {
    let kind: String = r.get(3)?;
    Ok(Project {
        id: uuid_at(r, 0)?,
        key: r.get(1)?,
        name: r.get(2)?,
        kind: ProjectKind::parse(&kind)
            .ok_or_else(|| conversion_error(3, format!("kind '{kind}'")))?,
        created_at: r.get(4)?,
        updated_at: r.get(5)?,
        archived_at: r.get(6)?,
    })
}

fn task_from_row(r: &Row) -> rusqlite::Result<Task> {
    Ok(Task {
        id: uuid_at(r, 0)?,
        project_id: uuid_at(r, 1)?,
        parent_id: r
            .get::<_, Option<String>>(2)?
            .map(|s| Uuid::parse_str(&s).map_err(|e| conversion_error(2, e.to_string())))
            .transpose()?,
        title: r.get(3)?,
        notes_md: r.get(4)?,
        due_date: r.get::<_, Option<NaiveDate>>(5)?,
        completed_at: r.get(6)?,
        position: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
        deleted_at: r.get(10)?,
    })
}

/// Trims a task title and rejects it if nothing is left, it is too long or it has a
/// control character ([`forbidden_in_line`]).
fn clean_title(title: &str) -> Result<&str> {
    let title = title.trim();
    if title.is_empty() {
        return Err(Error::Invalid("a task needs a title".into()));
    }
    let chars = title.chars().count();
    if chars > MAX_TITLE_CHARS {
        return Err(Error::Invalid(format!(
            "a task title can have at most {MAX_TITLE_CHARS} characters (this one has {chars}); \
             put the details in the notes"
        )));
    }
    check_text(title, TextField::Title, forbidden_in_line)?;
    Ok(title)
}

/// Notes with their line ends as `\n`, rejected if they have a control character other
/// than a line break or a tab ([`forbidden_in_notes`]). `\r\n` and a lone `\r` become `\n`:
/// text copied from elsewhere often has them, and a raw `\r` would let text overwrite its
/// own line in a terminal.
fn clean_notes(notes: &str) -> Result<Cow<'_, str>> {
    let notes = if notes.contains('\r') {
        Cow::Owned(notes.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(notes)
    };
    check_text(&notes, TextField::Notes, forbidden_in_notes)?;
    Ok(notes)
}

/// Fails with [`Error::ControlCharacter`] on the first character of `text` that
/// `forbidden` refuses.
fn check_text(text: &str, field: TextField, forbidden: fn(char) -> bool) -> Result<()> {
    match text.chars().find(|&c| forbidden(c)) {
        Some(found) => Err(Error::ControlCharacter { field, found }),
        None => Ok(()),
    }
}

/// Trims a project name and rejects it if nothing is left, it is too long or it has a
/// control character ([`forbidden_in_line`]).
fn clean_project_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid("a project needs a name".into()));
    }
    let chars = name.chars().count();
    if chars > MAX_PROJECT_NAME_CHARS {
        return Err(Error::Invalid(format!(
            "a project name can have at most {MAX_PROJECT_NAME_CHARS} characters (this one has {chars})"
        )));
    }
    check_text(name, TextField::ProjectName, forbidden_in_line)?;
    Ok(name)
}

/// SQL conditions (after `WHERE`, on `tasks t`) for a task filter, `limit` aside. Their
/// arguments are appended to `args`, numbered after the ones already there.
fn task_conditions(filter: &TaskFilter, args: &mut SqlArgs) -> Result<String> {
    let mut sql = String::from("t.deleted_at IS NULL");
    if let Some(project_id) = filter.project_id {
        args.push(Box::new(project_id.to_string()));
        sql += &format!(" AND t.project_id = ?{}", args.len());
    }
    if let Some(parent_id) = filter.parent_id {
        args.push(Box::new(parent_id.to_string()));
        sql += &format!(" AND t.parent_id = ?{}", args.len());
    }
    match filter.status {
        StatusFilter::Open => sql += " AND t.completed_at IS NULL",
        StatusFilter::Completed => sql += " AND t.completed_at IS NOT NULL",
        StatusFilter::All => {}
    }
    if let Some(since) = filter.completed_since {
        args.push(Box::new(since));
        sql += &format!(
            " AND (t.completed_at IS NULL OR t.completed_at >= ?{})",
            args.len()
        );
    }
    if let Some(before) = filter.completed_before {
        args.push(Box::new(before));
        sql += &format!(
            " AND (t.completed_at IS NULL OR t.completed_at < ?{})",
            args.len()
        );
    }
    if let Some(due) = filter.due {
        match due_comparison(due) {
            None => sql += " AND t.due_date IS NULL",
            Some(op) => {
                let today = filter.today.ok_or_else(|| {
                    Error::Invalid("filtering by due date requires 'today'".into())
                })?;
                args.push(Box::new(today));
                sql += &format!(" AND t.due_date {op} ?{}", args.len());
            }
        }
    }
    Ok(sql)
}

/// Comparison against `today` for a due filter; `None` for `NoDate`, which needs no date.
fn due_comparison(due: DueFilter) -> Option<&'static str> {
    match due {
        DueFilter::Today => Some("="),
        DueFilter::Overdue => Some("<"),
        DueFilter::Upcoming => Some(">"),
        DueFilter::NoDate => None,
    }
}

fn uuid_at(r: &Row, idx: usize) -> rusqlite::Result<Uuid> {
    let s: String = r.get(idx)?;
    Uuid::parse_str(&s).map_err(|e| conversion_error(idx, e.to_string()))
}

fn conversion_error(idx: usize, msg: String) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, msg.into())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A store with one project and a task in it, titled `title`.
    fn store_with_task(title: &str) -> (Store, Uuid) {
        let mut store = Store::open_in_memory().unwrap();
        let identity = ProjectIdentity {
            aliases: Vec::new(),
            key: "forgejo/xleon/foo".into(),
            name: "foo".into(),
            kind: ProjectKind::Git,
            root: PathBuf::from("/src/foo"),
        };
        let project = store.resolve_project(&identity, "laptop").unwrap();
        let task = NewTask {
            project_id: project.id,
            title: title.into(),
            ..Default::default()
        };
        let id = store.add_task(task).unwrap().id;
        (store, id)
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

    #[test]
    fn search_snippet_ignores_control_characters_in_the_notes() {
        let (store, _) = store_with_task("Deploy");
        // The store no longer takes them, but older rows may have them.
        store
            .conn
            .execute(
                "UPDATE tasks SET notes_md = ?1",
                ["unrelated \u{2} text \u{3}"],
            )
            .unwrap();

        let hits = store.search("deploy", &TaskFilter::default()).unwrap();
        assert_eq!(hits[0].snippet, None);
    }
}
