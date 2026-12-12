//! Database access: projects, tasks, labels, comments and remote links. Used by the server
//! (`nudod`).
//!
//! [`Store`] is one type with one `impl` block per aggregate: project resolution and
//! paths in `resolve`, projects in `projects`, tasks in `tasks`, labels in `labels`,
//! comments in `comments` and the questions among them in `questions`, pairing codes in `pairings`, remote links in `links` and their sync state rule in `link_sync`, search in `search`, users and sessions in
//! `sessions`, the stages of a project in `stages` and the purge in `purge`. `ids` writes and reads ids and colors in SQLite.
//! This module opens the database and holds what they share.

use std::fmt::Write;
use std::path::Path;

use chrono::NaiveDate;
use rusqlite::{Connection, OpenFlags, Row, TransactionBehavior};

pub use self::labels::LabelEdit;
pub use self::links::Linked;
pub use self::pairings::{NewPairing, PairedSession};
pub use self::sessions::{
    ENV_TOKEN_DEVICE, MAX_DEVICE_NAME_CHARS, Session, TOKEN_PREFIX, TokenHash, generate_token,
    hash_token,
};
pub use self::stages::StagesSet;
pub use self::tasks::Added;
use crate::model::{
    DueFilter, MAX_AUTHOR_CHARS, SearchHit, StageId, StatusFilter, Task, TaskFilter, is_id_fragment,
};
use crate::text::forbidden_in_line;
use crate::{Entity, Error, Result, TextField};

mod comments;
mod completions;
mod dependencies;
mod ids;
mod labels;
mod link_sync;
mod links;
mod notes;
mod pairings;
mod projects;
mod purge;
mod questions;
mod resolve;
mod search;
mod sessions;
mod stages;
mod tasks;

mod embedded {
    refinery::embed_migrations!("migrations");
}

pub const INBOX_KEY: &str = "inbox";

/// A task the details of which (labels, comments, links, dependencies) are loaded with
/// [`attach_details`]: a task itself or a search hit.
pub(super) trait TaskSlot {
    fn task(&self) -> &Task;
    fn task_mut(&mut self) -> &mut Task;
}

impl TaskSlot for Task {
    fn task(&self) -> &Task {
        self
    }

    fn task_mut(&mut self) -> &mut Task {
        self
    }
}

impl TaskSlot for SearchHit {
    fn task(&self) -> &Task {
        &self.task
    }

    fn task_mut(&mut self) -> &mut Task {
        &mut self.task
    }
}

/// Fills in the labels, comments, links and dependencies of `tasks`, one query each.
pub(super) fn attach_details(conn: &Connection, tasks: &mut [impl TaskSlot]) -> Result<()> {
    labels::attach_labels(conn, tasks)?;
    comments::attach_comments(conn, tasks)?;
    links::attach_links(conn, tasks)?;
    dependencies::attach_dependencies(conn, tasks)
}

/// The only element of the rows a lookup by ID fragment found (at most two are fetched):
/// none is `NotFound` and several are `Ambiguous`.
pub(super) fn single<T>(mut found: Vec<T>, entity: Entity, fragment: &str) -> Result<T> {
    match found.len() {
        0 => Err(Error::not_found(entity, fragment)),
        1 => Ok(found.remove(0)),
        _ => Err(Error::ambiguous(entity, fragment)),
    }
}

type SqlArgs = Vec<Box<dyn rusqlite::ToSql>>;

/// Qualified with `t.`, so queries select them `FROM tasks t`.
const TASK_COLS: &str = "t.id, t.project_id, t.parent_id, t.title, t.notes_md, t.due_date, \
                         t.completed_at, t.position, t.created_at, t.updated_at, t.deleted_at, t.due_time, t.stage, t.completed_from, \
                         t.stage_entered_at";

/// How many columns [`TASK_COLS`] has: a query that selects something after them reads it at
/// this index.
const TASK_COL_COUNT: usize = 15;

/// The database. Its connection starts every `Connection::transaction` as `IMMEDIATE`
/// (see [`Store::init`]), so a transaction that reads and then writes takes the write lock
/// first and waits for `busy_timeout` instead of failing with `SQLITE_BUSY_SNAPSHOT` when
/// another process (such as `nudod device add`) commits in between.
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

    /// Opens a database that must already exist and be at the schema version of this build:
    /// it neither creates nor migrates it. For a process that runs next to a server, such as
    /// `nudod device add`, which must not migrate the database from under it.
    ///
    /// Fails with [`Error::SchemaVersion`] when the version differs.
    pub fn open_existing(path: impl AsRef<Path>) -> Result<Self> {
        let mut conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_URI
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        Self::configure(&mut conn)?;
        let runner = embedded::migrations::runner();
        let expected = runner
            .get_migrations()
            .iter()
            .map(refinery::Migration::version)
            .max()
            .unwrap_or(0);
        // A database that was never migrated has no history table: version `None`.
        let has_history: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'refinery_schema_history')",
            [],
            |r| r.get(0),
        )?;
        let database = if has_history {
            runner
                .get_last_applied_migration(&mut conn)?
                .map(|m| m.version())
        } else {
            None
        };
        if database != Some(expected) {
            return Err(Error::SchemaVersion { database, expected });
        }
        Ok(Self { conn })
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Self> {
        Self::configure(&mut conn)?;
        embedded::migrations::runner().run(&mut conn)?;
        Ok(Self { conn })
    }

    /// The settings of every connection. `IMMEDIATE` goes first so that the migrations'
    /// transaction and every `Connection::transaction` of the store take the write lock
    /// when they begin, those added in the future included.
    fn configure(conn: &mut Connection) -> Result<()> {
        conn.pragma_update(None, "foreign_keys", true)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.set_transaction_behavior(TransactionBehavior::Immediate);
        Ok(())
    }

    /// Runs `body` inside a `BEGIN IMMEDIATE` transaction, committing when it returns `Ok`.
    ///
    /// When this returns, the connection is never left inside a transaction: if `body` or
    /// the `COMMIT` fails, the transaction is rolled back and that first error is returned
    /// (a failed rollback is only logged). The same happens when `body` panics: the
    /// transaction is rolled back and the panic then goes on. It exists because the bodies
    /// call `&mut self` methods, which a `rusqlite::Transaction` borrowing the connection
    /// would not allow.
    pub(crate) fn immediate<T>(&mut self, body: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(self)));
        match outcome {
            Ok(result) => result
                .and_then(|value| {
                    self.conn.execute_batch("COMMIT")?;
                    Ok(value)
                })
                .inspect_err(|_| self.rollback_quietly()),
            Err(payload) => {
                self.rollback_quietly();
                std::panic::resume_unwind(payload)
            }
        }
    }

    /// Rolls back the open transaction, only logging a failure so that the caller keeps
    /// the error (or panic) that made the rollback necessary.
    fn rollback_quietly(&self) {
        if let Err(err) = self.conn.execute_batch("ROLLBACK") {
            tracing::warn!("rollback of a failed transaction: {err}");
        }
    }
}

fn task_from_row(r: &Row) -> rusqlite::Result<Task> {
    Ok(Task {
        id: r.get(0)?,
        project_id: r.get(1)?,
        parent_id: r.get(2)?,
        title: r.get(3)?,
        notes_md: r.get(4)?,
        due_date: r.get::<_, Option<NaiveDate>>(5)?,
        completed_at: r.get(6)?,
        position: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
        deleted_at: r.get(10)?,
        due_time: r.get(11)?,
        stage: r.get(12)?,
        completed_from: r.get(13)?,
        stage_entered_at: r.get(14)?,
        labels: Vec::new(),
        comments: Vec::new(),
        links: Vec::new(),
        depends_on: Vec::new(),
        blocks: Vec::new(),
    })
}

/// `ids` as one JSON array of strings, for `json_each`: a listing reads what its tasks have
/// with one query, whatever their number. UUIDs need no JSON escaping.
fn json_ids<T: std::fmt::Display>(ids: impl Iterator<Item = T>) -> String {
    let mut json = String::from("[");
    for (i, id) in ids.enumerate() {
        let comma = if i == 0 { "" } else { "," };
        write!(json, "{comma}\"{id}\"").expect("writing to a String never fails");
    }
    json.push(']');
    json
}

/// The `SET` fragment that writes a stage: `stage_entered_at` goes with `stage`, holding
/// `at` when there is a stage and nothing when there is none. `stage` and `at` are SQL
/// expressions (each site binds its own parameters), and both are read with the row's old
/// values.
fn set_stage_sql(stage: &str, at: &str) -> String {
    format!(
        "stage = {stage}, stage_entered_at = CASE WHEN ({stage}) IS NULL THEN NULL ELSE {at} END"
    )
}

/// The `SET` fragment that completes a task: where it was completed from is kept the first
/// time, and the stage goes with its entry time. The caller sets `completed_at`.
const COMPLETE_COLUMNS: &str =
    "completed_from = CASE WHEN completed_at IS NULL THEN stage ELSE completed_from END,
     stage = NULL, stage_entered_at = NULL";

/// Fails with [`Error::ControlCharacter`] on the first character of `text` that
/// `forbidden` refuses.
fn check_text(text: &str, field: TextField, forbidden: fn(char) -> bool) -> Result<()> {
    match text.chars().find(|&c| forbidden(c)) {
        Some(found) => Err(Error::ControlCharacter { field, found }),
        None => Ok(()),
    }
}

/// The author of a comment or of a change of the notes, trimmed: at most
/// [`MAX_AUTHOR_CHARS`] characters and one line. Empty is allowed (ADR 0040).
fn clean_author(author: &str) -> Result<&str> {
    let author = author.trim();
    let chars = author.chars().count();
    if chars > MAX_AUTHOR_CHARS {
        return Err(Error::Invalid(format!(
            "an author can have at most {MAX_AUTHOR_CHARS} characters (this one has {chars})"
        )));
    }
    check_text(author, TextField::Author, forbidden_in_line)?;
    Ok(author)
}

/// SQL conditions (after `WHERE`, on `tasks t`) for a task filter, `limit` aside. Their
/// arguments are appended to `args`, numbered after the ones already there.
fn task_conditions(filter: &TaskFilter, args: &mut SqlArgs) -> Result<String> {
    let mut sql = String::from("t.deleted_at IS NULL");
    if let Some(project_id) = filter.project_id {
        args.push(Box::new(project_id));
        sql += &format!(" AND t.project_id = ?{}", args.len());
    }
    if let Some(parent_id) = filter.parent_id {
        args.push(Box::new(parent_id));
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
    if let Some(stage) = filter.stage {
        if stage == StageId::UNKNOWN {
            return Err(Error::Invalid("unknown stage".into()));
        }
        args.push(Box::new(stage));
        sql += &format!(" AND t.stage = ?{}", args.len());
    }
    if filter.unblocked {
        sql += " AND t.completed_at IS NULL AND NOT EXISTS (
                 SELECT 1 FROM task_dependencies d JOIN tasks b ON b.id = d.depends_on_id
                 WHERE d.task_id = t.id AND b.completed_at IS NULL AND b.deleted_at IS NULL)";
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

fn conversion_error(idx: usize, msg: String) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, msg.into())
}

/// What the in-file tests of the store's modules share.
#[cfg(test)]
mod testing {
    use std::path::PathBuf;

    use super::Store;
    use crate::api::SetStages;
    use crate::model::{NewTask, ProjectKind, StageDef, TaskId};
    use crate::project::ProjectIdentity;

    /// A store with one project and a task in it, titled `title`.
    pub(super) fn store_with_task(title: &str) -> (Store, TaskId) {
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
        let id = store.add_task(&task).unwrap().id;
        (store, id)
    }

    /// As [`store_with_task`], with the stages of a factory in the project: the mandatory
    /// ones and the template.
    pub(super) fn store_with_factory(title: &str) -> (Store, TaskId) {
        let (mut store, id) = store_with_task(title);
        let project = store.task(id).unwrap().project_id;
        let set = SetStages {
            stages: [StageDef::MANDATORY.to_vec(), StageDef::TEMPLATE.to_vec()].concat(),
            moves: std::collections::BTreeMap::new(),
        };
        store.set_stages(project, &set).unwrap();
        (store, id)
    }
}

#[cfg(test)]
mod tests {
    use super::{Store, TASK_COL_COUNT, TASK_COLS, embedded};
    use crate::Error;

    #[test]
    fn the_task_column_count_is_the_number_of_task_columns() {
        assert_eq!(TASK_COLS.split(',').count(), TASK_COL_COUNT);
    }

    const ORPHAN_SESSION: &str =
        "INSERT INTO sessions (id, user_id, token_hash, device_name, created_at)
         VALUES ('s1', 'no-such-user', x'00', 'd', '2026-01-01T00:00:00Z')";

    #[test]
    fn immediate_leaves_no_transaction_open_when_the_commit_fails() {
        let mut store = Store::open_in_memory().unwrap();
        let result: Result<(), Error> = store.immediate(|store| {
            store.conn.execute_batch("PRAGMA defer_foreign_keys = ON")?;
            store.conn.execute_batch(ORPHAN_SESSION)?;
            Ok(())
        });
        assert!(matches!(result, Err(Error::Db(_))));
        assert!(store.conn.is_autocommit());
    }

    #[test]
    fn immediate_rolls_back_the_body_when_it_fails() {
        let mut store = Store::open_in_memory().unwrap();
        let result: Result<(), Error> = store.immediate(|store| {
            store.conn.execute_batch("PRAGMA defer_foreign_keys = ON")?;
            store.conn.execute_batch(ORPHAN_SESSION)?;
            Err(Error::from(rusqlite::Error::QueryReturnedNoRows))
        });
        assert!(matches!(result, Err(Error::Db(_))));
        assert!(store.conn.is_autocommit());
        let rows: i64 = store
            .conn
            .query_row("SELECT count(*) FROM sessions", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }

    #[test]
    fn immediate_rolls_back_when_the_body_panics() {
        let mut store = Store::open_in_memory().unwrap();
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            store.immediate(|store| -> Result<(), Error> {
                store.conn.execute_batch("PRAGMA defer_foreign_keys = ON")?;
                store.conn.execute_batch(ORPHAN_SESSION)?;
                panic!("boom")
            })
        }));
        assert!(outcome.is_err());
        assert!(store.conn.is_autocommit());
        let rows: i64 = store
            .conn
            .query_row("SELECT count(*) FROM sessions", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 0);
        store.immediate(|_| Ok(())).unwrap();
    }

    /// A database migrated up to `version`, with one project and the tasks `rows` as
    /// `(id, stage, completed_from, deleted)`, all stamped 2026-01-01.
    fn database_at(
        version: i32,
        rows: &[(&str, &str, Option<&str>, bool)],
    ) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nudo.db");
        let mut conn = rusqlite::Connection::open(&path).unwrap();
        embedded::migrations::runner()
            .set_target(refinery::Target::Version(version))
            .run(&mut conn)
            .unwrap();
        conn.execute_batch(
            "INSERT INTO projects (id, key, name, kind, created_at, updated_at)
             VALUES ('p', 'p', 'p', 'dir', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .unwrap();
        for (i, (id, stage, from, deleted)) in rows.iter().enumerate() {
            let from = from.map_or("NULL".to_owned(), |f| format!("'{f}'"));
            let deleted = if *deleted {
                "'2026-01-02T00:00:00Z'"
            } else {
                "NULL"
            };
            let has_from = version >= 14;
            let sql = if has_from {
                format!(
                    "INSERT INTO tasks (id, project_id, title, position, created_at, updated_at, stage, completed_from, deleted_at)
                     VALUES ('{id}', 'p', '{id}', {i}, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', '{stage}', {from}, {deleted})"
                )
            } else {
                format!(
                    "INSERT INTO tasks (id, project_id, title, position, created_at, updated_at, stage, deleted_at)
                     VALUES ('{id}', 'p', '{id}', {i}, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', '{stage}', {deleted})"
                )
            };
            conn.execute_batch(&sql).unwrap();
        }
        (dir, path)
    }

    /// Applies the migrations up to `version` and no further.
    fn migrate_to(path: &std::path::Path, version: i32) {
        let mut conn = rusqlite::Connection::open(path).unwrap();
        embedded::migrations::runner()
            .set_target(refinery::Target::Version(version))
            .run(&mut conn)
            .unwrap();
    }

    /// `(id, stage, completed_from, updated_at)`; `completed_from` is read from V14 on.
    fn raw_stages(path: &std::path::Path) -> Vec<(String, String, Option<String>, String)> {
        let conn = rusqlite::Connection::open(path).unwrap();
        let has_from = conn.prepare("SELECT completed_from FROM tasks").is_ok();
        let from = if has_from { "completed_from" } else { "NULL" };
        conn.prepare(&format!(
            "SELECT id, stage, {from}, updated_at FROM tasks ORDER BY id"
        ))
        .unwrap()
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get(3)?,
            ))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
    }

    #[test]
    fn the_refinement_migration_renames_the_grooming_stage() {
        let (_dir, path) = database_at(
            11,
            &[
                ("a", "grooming", None, false),
                ("b", "grooming", None, true),
                ("c", "wip", None, false),
            ],
        );
        let mut conn = rusqlite::Connection::open(&path).unwrap();
        embedded::migrations::runner()
            .set_target(refinery::Target::Version(12))
            .run(&mut conn)
            .unwrap();
        drop(conn);

        let rows = raw_stages(&path);
        let stages: Vec<&str> = rows.iter().map(|r| r.1.as_str()).collect();
        assert_eq!(stages, ["refinement", "refinement", "wip"]);
        assert!(rows.iter().all(|r| r.3 == "2026-01-01T00:00:00Z"));
    }

    #[test]
    fn the_stage_migration_renames_stages_and_completed_from_without_touching_updated_at() {
        let (_dir, path) = database_at(
            16,
            &[
                ("a", "ci", Some("wip"), false),
                ("b", "refinement", Some("refinement"), true),
                ("c", "wip", Some("ci"), false),
                ("d", "on-review", None, false),
                ("e", "needs-input", Some("ready"), true),
            ],
        );
        migrate_to(&path, 17);

        let rows = raw_stages(&path);
        let seen: Vec<(&str, Option<&str>)> = rows
            .iter()
            .map(|r| (r.1.as_str(), r.2.as_deref()))
            .collect();
        assert_eq!(
            seen,
            [
                ("on-review", Some("in-progress")),
                ("preparing", Some("preparing")),
                ("in-progress", Some("on-review")),
                ("on-review", None),
                ("needs-input", Some("ready")),
            ]
        );
        assert!(rows.iter().all(|r| r.3 == "2026-01-01T00:00:00Z"));
    }

    #[test]
    fn the_stages_migration_seeds_the_projects_that_use_stages_beyond_the_mandatory_ones() {
        let (_dir, path) = database_at(
            17,
            &[
                ("a", "in-progress", None, false),
                ("b", "needs-input", Some("open"), false),
            ],
        );
        let conn = rusqlite::Connection::open(&path).unwrap();
        // A second project with only the mandatory stages, one with a completed task that
        // came from `ready`, and one with a deleted task in `on-review`.
        for (id, stage, from, deleted) in [
            ("q", "'open'", "NULL", false),
            ("r", "NULL", "'ready'", false),
            ("s", "'on-review'", "NULL", true),
        ] {
            let project = format!("p-{id}");
            conn.execute_batch(&format!(
                "INSERT INTO projects (id, key, name, kind, created_at, updated_at)
                 VALUES ('{project}', '{project}', '{project}', 'dir', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
                 INSERT INTO tasks (id, project_id, title, position, created_at, updated_at, stage, completed_from, deleted_at)
                 VALUES ('{id}', '{project}', '{id}', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z',
                         {stage}, {from}, {deleted});",
                deleted = if deleted { "'2026-01-02T00:00:00Z'" } else { "NULL" },
            ))
            .unwrap();
        }
        drop(conn);

        migrate_to(&path, 18);
        let conn = rusqlite::Connection::open(&path).unwrap();
        let ids = |project: &str| -> Vec<String> {
            let mut stmt = conn
                .prepare("SELECT id FROM project_stages WHERE project_id = ?1 ORDER BY position")
                .unwrap();
            stmt.query_map([project], |r| r.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        };
        let template = [
            "open",
            "needs-input",
            "preparing",
            "ready",
            "in-progress",
            "on-review",
        ];
        assert_eq!(ids("p"), template);
        assert_eq!(ids("p-q"), Vec::<String>::new());
        assert_eq!(ids("p-r"), template);
        assert_eq!(ids("p-s"), template);
    }

    #[test]
    fn the_planning_migration_renames_preparing_in_stages_and_tasks() {
        let (_dir, path) = database_at(
            20,
            &[
                ("a", "preparing", None, false),
                ("b", "preparing", None, true),
                ("c", "ready", Some("preparing"), false),
                ("d", "open", None, false),
            ],
        );
        let conn = rusqlite::Connection::open(&path).unwrap();
        // `p` uses the template (with an own name and colour for `preparing`); `q` also has
        // an own `planning` stage and a task in `preparing`.
        conn.execute_batch(
            "INSERT INTO project_stages (project_id, id, name, color, color_light, blink, position)
             VALUES ('p', 'open', 'open', 1, 1, 0, 0), ('p', 'needs-input', 'needs-input', 1, 1, 0, 1),
                    ('p', 'preparing', 'Prep', 1234, 1234, 0, 2), ('p', 'ready', 'ready', 1, 1, 0, 3);
             INSERT INTO projects (id, key, name, kind, created_at, updated_at)
             VALUES ('q', 'q', 'q', 'dir', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
             INSERT INTO project_stages (project_id, id, name, color, color_light, blink, position)
             VALUES ('q', 'open', 'open', 1, 1, 0, 0), ('q', 'preparing', 'preparing', 2, 2, 0, 1),
                    ('q', 'planning', 'planning', 3, 3, 0, 2);
             INSERT INTO tasks (id, project_id, title, position, created_at, updated_at, stage, completed_from, stage_entered_at)
             VALUES ('e', 'q', 'e', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', 'preparing', 'preparing', '2026-01-03T00:00:00Z');
             UPDATE tasks SET stage_entered_at = '2026-01-03T00:00:00Z' WHERE id IN ('a', 'b');",
        )
        .unwrap();
        drop(conn);

        drop(Store::open(&path).unwrap());

        let conn = rusqlite::Connection::open(&path).unwrap();
        let rows = raw_stages(&path);
        let by_id = |id: &str| rows.iter().find(|t| t.0 == id).unwrap();
        assert_eq!(by_id("a").1, "planning");
        assert_eq!(by_id("b").1, "planning");
        assert_eq!(by_id("c").2.as_deref(), Some("planning"));
        assert_eq!(by_id("d").1, "open");
        assert_eq!(
            (by_id("e").1.as_str(), by_id("e").2.as_deref()),
            ("preparing", Some("preparing"))
        );
        assert!(rows.iter().all(|t| t.3 == "2026-01-01T00:00:00Z"));
        let entered: String = conn
            .query_row(
                "SELECT stage_entered_at FROM tasks WHERE id = 'b'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(entered, "2026-01-03T00:00:00Z");

        let stage = |project: &str, id: &str| -> Option<(String, i64, i64)> {
            conn.query_row(
                "SELECT name, color, position FROM project_stages WHERE project_id = ?1 AND id = ?2",
                [project, id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .ok()
        };
        let renamed = stage("p", "planning").unwrap();
        assert_eq!(
            (renamed.0.as_str(), renamed.1, renamed.2),
            ("Prep", 1234, 2)
        );
        assert_eq!(stage("p", "preparing"), None);
        assert_eq!(stage("q", "preparing").unwrap().0, "preparing");
        assert_eq!(stage("q", "planning").unwrap().1, 3);
    }

    /// `(id, color, color_light, tone)` of the stages of `p` after the tone migration.
    fn tones_after_migration(stages: &str) -> Vec<(String, i64, Option<i64>, Option<String>)> {
        let (_dir, path) = database_at(21, &[]);
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(&format!(
            "INSERT INTO project_stages (project_id, id, name, color, color_light, blink, position)
             VALUES {stages}"
        ))
        .unwrap();
        drop(conn);
        drop(Store::open(&path).unwrap());
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.prepare("SELECT id, color, color_light, tone FROM project_stages ORDER BY position")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    #[test]
    #[expect(clippy::unreadable_literal, reason = "colours are written as hex rgb")]
    fn migration_tones_untouched_template_stages() {
        let rows = tones_after_migration(
            "('p', 'open', NULL, 0x5fffff, 0x008787, 0, 0),
             ('p', 'needs-input', NULL, 0xff8787, 0xd70000, 0, 1),
             ('p', 'planning', NULL, 0xffff00, 0xaf8700, 1, 2),
             ('p', 'ready', NULL, 0x00d75f, 0x00af00, 0, 3),
             ('p', 'in-progress', NULL, 0x5fafff, 0x005fd7, 1, 4),
             ('p', 'on-review', NULL, 0xff87d7, 0xaf0087, 1, 5),
             ('p', 'qa', NULL, 0xffff00, 0xaf8700, 0, 6),
             ('p', 'old-review', NULL, 0x5fafff, 0x005fd7, 0, 7)",
        );
        let seen: Vec<(&str, i64, i64, &str)> = rows
            .iter()
            .map(|(id, c, l, t)| (id.as_str(), *c, l.unwrap(), t.as_deref().unwrap()))
            .collect();
        assert_eq!(
            seen,
            [
                // The template stages follow their role or tone, and their fallback is
                // the pair of its ANSI equivalent.
                ("open", 0x5fafff, 0x005fd7, "blue"),
                ("needs-input", 0xff8787, 0xd70000, "danger"),
                ("planning", 0x5fffff, 0x008787, "accent"),
                ("ready", 0x00d75f, 0x00af00, "success"),
                ("in-progress", 0xffff00, 0xaf8700, "warning"),
                ("on-review", 0xff87d7, 0xaf0087, "magenta"),
                // Any other stage with a template pair gets the pair's ANSI tone.
                ("qa", 0xffff00, 0xaf8700, "yellow"),
                ("old-review", 0x5fafff, 0x005fd7, "blue"),
            ]
        );
    }

    #[test]
    #[expect(clippy::unreadable_literal, reason = "colours are written as hex rgb")]
    fn migration_tones_the_on_review_that_v18_seeded_yellow() {
        // V18 seeded `on-review` in yellow, before the template moved it to magenta: it is
        // the old template, so it follows the new one and does not look like in-progress.
        let rows = tones_after_migration(
            "('p', 'open', NULL, 0x5fffff, 0x008787, 0, 0),
             ('p', 'needs-input', NULL, 0xff8787, 0xd70000, 0, 1),
             ('p', 'in-progress', NULL, 0x5fafff, 0x005fd7, 1, 2),
             ('p', 'on-review', NULL, 0xffff00, 0xaf8700, 1, 3)",
        );
        let on_review = &rows[3];
        assert_eq!(
            (on_review.1, on_review.2, on_review.3.as_deref()),
            (0xff87d7, Some(0xaf0087), Some("magenta"))
        );
        assert_eq!(rows[2].3.as_deref(), Some("warning"));
    }

    #[test]
    #[expect(clippy::unreadable_literal, reason = "colours are written as hex rgb")]
    fn migration_leaves_hand_picked_colours() {
        let rows = tones_after_migration(
            "('p', 'open', NULL, 1234, 5678, 0, 0),
             ('p', 'planning', NULL, 0xffff00, NULL, 0, 1),
             ('p', 'ready', NULL, 0x00d75f, 0x00af01, 0, 2),
             ('p', 'qa', NULL, 0xd787ff, 0x8700af, 0, 3)",
        );
        assert!(rows.iter().all(|r| r.3.is_none()), "{rows:?}");
        assert_eq!(
            rows.iter().map(|r| (r.1, r.2)).collect::<Vec<_>>(),
            [
                (1234, Some(5678)),
                (0xffff00, None),
                (0x00d75f, Some(0x00af01)),
                (0xd787ff, Some(0x8700af))
            ]
        );
    }

    #[test]
    fn the_stage_entry_migration_copies_updated_at_where_there_is_a_stage() {
        let (_dir, path) = database_at(
            19,
            &[
                ("a", "in-progress", None, false),
                ("b", "on-review", None, true),
            ],
        );
        let conn = rusqlite::Connection::open(&path).unwrap();
        // Timestamps as the store writes them, with a fraction and an offset, and a task
        // that has no stage.
        let written = "2026-12-01 10:00:00.123456+00:00";
        conn.execute("UPDATE tasks SET updated_at = ?1 WHERE id = 'a'", [written])
            .unwrap();
        conn.execute_batch(
            "INSERT INTO tasks (id, project_id, title, position, created_at, updated_at)
             VALUES ('c', 'p', 'c', 9, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .unwrap();
        drop(conn);

        let mut store = Store::open(&path).unwrap();
        let marks: Vec<(String, Option<String>)> = store
            .conn
            .prepare("SELECT id, stage_entered_at FROM tasks ORDER BY id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            marks,
            [
                ("a".to_owned(), Some(written.to_owned())),
                ("b".to_owned(), Some("2026-01-01T00:00:00Z".to_owned())),
                ("c".to_owned(), None),
            ]
        );
        // The store reads the copy back as the time `updated_at` is, so that the tasks of a
        // stage sort by it.
        let id = crate::model::TaskId::now_v7();
        let inbox = store.inbox().unwrap().id;
        store
            .conn
            .execute(
                "INSERT INTO tasks (id, project_id, title, position, created_at, updated_at, stage, stage_entered_at)
                 VALUES (?1, ?3, 'd', 10, ?2, ?2, 'ready', ?2)",
                rusqlite::params![id, written, inbox],
            )
            .unwrap();
        let task = store.task(id).unwrap();
        assert_eq!(task.stage_entered_at, Some(task.updated_at));
        assert_eq!(
            task.stage_entered_at.unwrap().to_rfc3339(),
            "2026-12-01T10:00:00.123456+00:00"
        );
    }

    #[test]
    fn transactions_take_the_write_lock_when_they_begin() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nudo.db");
        let mut store = Store::open(&path).unwrap();
        let other = rusqlite::Connection::open(&path).unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        store.conn.busy_timeout(std::time::Duration::ZERO).unwrap();
        let err = store.conn.transaction().unwrap_err();
        assert_eq!(
            err.sqlite_error_code(),
            Some(rusqlite::ErrorCode::DatabaseBusy)
        );
    }

    #[test]
    fn open_existing_neither_creates_nor_migrates() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nudo.db");
        assert!(matches!(Store::open_existing(&path), Err(Error::Db(_))));
        assert!(!path.exists());

        let garbage = dir.path().join("garbage.db");
        std::fs::write(&garbage, vec![b'x'; 4096]).unwrap();
        let err = Store::open_existing(&garbage).err().unwrap();
        assert!(!matches!(err, Error::SchemaVersion { .. }), "{err}");

        drop(Store::open(&path).unwrap());
        drop(Store::open_existing(&path).unwrap());

        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute(
            "DELETE FROM refinery_schema_history WHERE version = (SELECT max(version) FROM refinery_schema_history)",
            [],
        )
        .unwrap();
        let Err(Error::SchemaVersion { database, expected }) = Store::open_existing(&path) else {
            panic!("an older database was expected to be refused");
        };
        assert_eq!(database, Some(expected - 1));

        conn.execute(
            "INSERT INTO refinery_schema_history VALUES (9999, 'future', '2026-01-01T00:00:00Z', '1')",
            [],
        )
        .unwrap();
        let Err(Error::SchemaVersion { database, .. }) = Store::open_existing(&path) else {
            panic!("a newer database was expected to be refused");
        };
        assert_eq!(database, Some(9999));
    }
}
