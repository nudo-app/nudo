//! Database access: projects, tasks, labels, comments and remote links. Used by the server
//! (`nudod`).
//!
//! [`Store`] is one type with one `impl` block per aggregate: project resolution and
//! paths in `resolve`, projects in `projects`, tasks in `tasks`, labels in `labels`,
//! comments in `comments` and the questions among them in `questions`, pairing codes in `pairings`, remote links in `links` and their sync state rule in `link_sync`, search in `search`, users and sessions in
//! `sessions`, who can reach what in `access`, the stages of a project in `stages` and the purge in `purge`. `ids` writes and reads ids and colors in SQLite.
//! This module opens the database and holds what they share.

use std::fmt::Write;
use std::path::Path;

use chrono::NaiveDate;
use rusqlite::{Connection, OpenFlags, Row, TransactionBehavior};
use uuid::Uuid;

pub use self::access::Role;
pub use self::events::{Cursor, EVENT_LOG_MAX_AGE, EVENT_LOG_MAX_ROWS, InvalidCursor, ReplayPage};
pub use self::labels::LabelEdit;
pub use self::links::Linked;
pub use self::members::MemberChange;
pub use self::pairings::{NewPairing, PairedSession};
pub use self::sessions::{
    ENV_TOKEN_DEVICE, MAX_DEVICE_NAME_CHARS, Session, TOKEN_PREFIX, TokenHash, generate_token,
    hash_token,
};
pub use self::stages::StagesSet;
pub use self::tasks::Added;
pub use self::users::UserRemoval;
use crate::model::{
    DueFilter, MAX_AUTHOR_CHARS, SearchHit, StageId, StatusFilter, Task, TaskFilter, is_id_fragment,
};
use crate::text::forbidden_in_line;
use crate::{Entity, Error, Result, TextField, private_files};

mod access;
mod comments;
mod completions;
mod dependencies;
mod events;
mod ids;
mod invitations;
mod labels;
mod link_sync;
mod links;
mod members;
mod notes;
mod pairings;
mod paths;
mod projects;
mod purge;
mod questions;
mod resolve;
mod search;
mod sessions;
mod stages;
mod task_queries;
mod tasks;
mod tree;
mod tx;
mod users;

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
                         t.stage_entered_at, t.created_by, t.completed_by";

/// How many columns [`TASK_COLS`] has: a query that selects something after them reads it at
/// this index.
const TASK_COL_COUNT: usize = 17;

/// The database. Its connection starts every `Connection::transaction` as `IMMEDIATE`
/// (see [`Store::init`]), so a transaction that reads and then writes takes the write lock
/// first and waits for `busy_timeout` instead of failing with `SQLITE_BUSY_SNAPSHOT` when
/// another process (such as `nudod device add`) commits in between.
pub struct Store {
    pub(crate) conn: Connection,
}

impl Store {
    /// Opens (or creates) the database in WAL mode and applies pending migrations. Only its
    /// owner can read it: SQLite gives its `-wal` and `-shm` the permissions of the file.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        private_files::ensure_file(path).map_err(Error::io(path))?;
        // SQLite puts them beside the file itself when `path` is a link to it.
        let file = path.canonicalize().map_err(Error::io(path))?;
        for suffix in ["-wal", "-shm"] {
            let mut beside = file.as_os_str().to_owned();
            beside.push(suffix);
            private_files::restrict(Path::new(&beside));
        }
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
    /// transaction and every `Connection::transaction` take the write lock when they
    /// begin, those added in the future included. The store's own transactions go through
    /// `immediate` and `tx`, which take it too.
    fn configure(conn: &mut Connection) -> Result<()> {
        conn.pragma_update(None, "foreign_keys", true)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.set_transaction_behavior(TransactionBehavior::Immediate);
        Ok(())
    }
}

/// The user ID in column `index`, if it has one.
pub(super) fn user_from_row(r: &Row, index: usize) -> rusqlite::Result<Option<Uuid>> {
    r.get::<_, Option<String>>(index)?
        .map(|text| {
            Uuid::parse_str(&text).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    index,
                    rusqlite::types::Type::Text,
                    Box::new(e),
                )
            })
        })
        .transpose()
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
        created_by: user_from_row(r, 15)?,
        completed_by: user_from_row(r, 16)?,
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
/// arguments are appended to `args`, numbered after the ones already there. With a `viewer`,
/// only the tasks of the projects that user can reach.
fn task_conditions(
    filter: &TaskFilter,
    viewer: Option<uuid::Uuid>,
    args: &mut SqlArgs,
) -> Result<String> {
    let mut sql = String::from("t.deleted_at IS NULL");
    // A dependency the viewer can't see is not one that blocks for them.
    let mut seen = String::new();
    if let Some(viewer) = viewer {
        args.push(Box::new(viewer.to_string()));
        seen = format!(
            " AND b.project_id IN {}",
            access::accessible_sql(args.len())
        );
        sql += &format!(
            " AND t.project_id IN {}",
            access::accessible_sql(args.len())
        );
    }
    if let Some(project_id) = filter.project_id {
        args.push(Box::new(project_id));
        sql += &format!(" AND t.project_id = ?{}", args.len());
    }
    if let Some(parent_id) = filter.parent_id {
        args.push(Box::new(parent_id));
        sql += &tree::parent_condition(args.len(), filter.descendants);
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
        sql += &format!(
            " AND t.completed_at IS NULL AND NOT EXISTS (
                 SELECT 1 FROM task_dependencies d JOIN tasks b ON b.id = d.depends_on_id
                 WHERE d.task_id = t.id AND b.completed_at IS NULL AND b.deleted_at IS NULL{seen})"
        );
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
    use super::{Store, TASK_COL_COUNT, TASK_COLS};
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

    /// A database as V2 left it, migrated by the current schema.
    fn v2_database() -> rusqlite::Connection {
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        Store::configure(&mut conn).unwrap();
        super::embedded::migrations::runner()
            .set_target(refinery::Target::Version(2))
            .run(&mut conn)
            .unwrap();
        conn
    }

    #[test]
    fn v4_gives_the_work_that_exists_to_the_admin() {
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        Store::configure(&mut conn).unwrap();
        super::embedded::migrations::runner()
            .set_target(refinery::Target::Version(3))
            .run(&mut conn)
            .unwrap();
        let admin: String = conn
            .query_row("SELECT id FROM users WHERE is_admin = 1", [], |r| r.get(0))
            .unwrap();
        conn.execute_batch(
            "INSERT INTO projects (id, owner_id, key, name, kind, created_at, updated_at)
                 VALUES ('p1', (SELECT id FROM users WHERE is_admin = 1), 'k', 'k', 'dir',
                         '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z');
             INSERT INTO tasks (id, project_id, title, position, created_at, updated_at, completed_at)
                 VALUES ('open', 'p1', 'a', 1.0, '2026-02-02T00:00:00Z', '2026-02-02T00:00:00Z', NULL),
                        ('done', 'p1', 'b', 2.0, '2026-02-02T00:00:00Z', '2026-02-02T00:00:00Z',
                         '2026-02-03T00:00:00Z');
             INSERT INTO comments (id, task_id, body_md, author, created_at)
                 VALUES ('c1', 'open', 'hi', 'x', '2026-02-02T00:00:00Z');",
        )
        .unwrap();
        super::embedded::migrations::runner()
            .run(&mut conn)
            .unwrap();

        let by = |sql: &str| -> Option<String> { conn.query_row(sql, [], |r| r.get(0)).unwrap() };
        let admin = Some(admin);
        assert_eq!(by("SELECT created_by FROM tasks WHERE id = 'open'"), admin);
        assert_eq!(by("SELECT created_by FROM tasks WHERE id = 'done'"), admin);
        assert_eq!(by("SELECT completed_by FROM tasks WHERE id = 'open'"), None);
        assert_eq!(
            by("SELECT completed_by FROM tasks WHERE id = 'done'"),
            admin
        );
        assert_eq!(by("SELECT created_by FROM comments WHERE id = 'c1'"), admin);
    }

    #[test]
    fn v3_gives_every_project_to_the_admin() {
        let mut conn = v2_database();
        conn.execute_batch(
            "INSERT INTO users (id, name, is_admin, created_at)
                 VALUES ('0192a000-0000-7000-8000-000000000001', 'boss', 1, '2026-01-01T00:00:00Z');
             INSERT INTO projects (id, key, name, kind, created_at, updated_at) VALUES
                 ('p1', 'github.com/a/b', 'b', 'git', '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z'),
                 ('p2', '/work/c', 'c', 'dir', '2026-03-01T00:00:00Z', '2026-03-01T00:00:00Z'),
                 ('p3', 'inbox', 'Inbox', 'inbox', '2026-04-01T00:00:00Z', '2026-04-01T00:00:00Z');
             INSERT INTO project_paths (machine, path, project_id) VALUES ('m', '/work/b', 'p1');
             INSERT INTO project_keys (key, project_id) VALUES ('github.com/a/old', 'p1');
             INSERT INTO project_remotes (source, project_id) VALUES ('forge/a/b', 'p1');
             INSERT INTO tasks (id, project_id, title, position, created_at, updated_at)
                 VALUES ('t1', 'p1', 'a task', 1.0, '2026-02-02T00:00:00Z', '2026-02-02T00:00:00Z');",
        )
        .unwrap();
        super::embedded::migrations::runner()
            .run(&mut conn)
            .unwrap();

        let admin = "0192a000-0000-7000-8000-000000000001";
        let owners: Vec<(String, String)> = conn
            .prepare("SELECT id, owner_id FROM projects ORDER BY id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(owners.len(), 3);
        assert!(owners.iter().all(|(_, owner)| owner == admin));
        let one = |sql: &str| -> String { conn.query_row(sql, [], |r| r.get(0)).unwrap() };
        assert_eq!(
            one("SELECT user_id FROM project_paths WHERE project_id = 'p1'"),
            admin
        );
        assert_eq!(
            one("SELECT owner_id FROM project_keys WHERE project_id = 'p1'"),
            admin
        );
        assert_eq!(one("SELECT project_id FROM project_remotes"), "p1");
        assert_eq!(one("SELECT project_id FROM tasks"), "p1");
        let members: Vec<(String, String, String, String)> = conn
            .prepare("SELECT project_id, user_id, role, added_at FROM project_members ORDER BY project_id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            members,
            [
                ("p1", "2026-02-01T00:00:00Z"),
                ("p2", "2026-03-01T00:00:00Z"),
                ("p3", "2026-04-01T00:00:00Z"),
            ]
            .map(|(p, at)| (p.into(), admin.into(), "owner".into(), at.into()))
        );
        let users: i64 = conn
            .query_row("SELECT count(*) FROM users", [], |r| r.get(0))
            .unwrap();
        assert_eq!(users, 1);
        let violations: i64 = conn
            .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(violations, 0);
    }

    #[test]
    fn v7_leaves_the_past_notes_of_a_shared_project_to_who_created_the_task() {
        let mut conn = v2_database();
        super::embedded::migrations::runner()
            .set_target(refinery::Target::Version(6))
            .run(&mut conn)
            .unwrap();
        conn.execute_batch(
            "INSERT INTO users (id, name, is_admin, created_at) VALUES
                 ('u1', 'ana', 0, '2026-01-01T00:00:00Z'), ('u2', 'bob', 0, '2026-01-01T00:00:00Z');
             INSERT INTO projects (id, owner_id, key, name, kind, created_at, updated_at) VALUES
                 ('p1', 'u1', 'a', 'a', 'git', '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z'),
                 ('p2', 'u1', 'b', 'b', 'git', '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z');
             INSERT INTO project_members (project_id, user_id, role, added_at) VALUES
                 ('p1', 'u1', 'owner', '2026-02-01T00:00:00Z'),
                 ('p2', 'u1', 'owner', '2026-02-01T00:00:00Z'),
                 ('p2', 'u2', 'editor', '2026-02-02T00:00:00Z');
             INSERT INTO tasks (id, project_id, title, position, created_at, updated_at, created_by)
             VALUES
                 ('own', 'p1', 't', 1, '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z', 'u1'),
                 ('shared', 'p2', 't', 1, '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z', 'u2');
             INSERT INTO task_notes_versions (task_id, seq, notes_md, replaced_at, replaced_by) VALUES
                 ('own', 1, 'x', '2026-02-01T00:00:00Z', ''),
                 ('shared', 1, 'x', '2026-02-01T00:00:00Z', '');",
        )
        .unwrap();
        super::embedded::migrations::runner()
            .run(&mut conn)
            .unwrap();
        let read = |task: &str| -> (Option<String>, Option<String>) {
            conn.query_row(
                "SELECT project_id, owner_id FROM task_notes_versions WHERE task_id = ?1",
                [task],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap()
        };
        assert_eq!(read("own"), (Some("p1".into()), Some("u1".into())));
        assert_eq!(read("shared"), (None, Some("u2".into())));
    }

    #[test]
    fn v5_lets_the_members_there_are_keep_finding_their_projects() {
        let mut conn = v2_database();
        super::embedded::migrations::runner()
            .set_target(refinery::Target::Version(4))
            .run(&mut conn)
            .unwrap();
        conn.execute_batch(
            "INSERT INTO users (id, name, is_admin, created_at) VALUES
                 ('u1', 'ana', 0, '2026-01-01T00:00:00Z'), ('u2', 'bob', 0, '2026-01-01T00:00:00Z');
             INSERT INTO projects (id, owner_id, key, name, kind, created_at, updated_at) VALUES
                 ('p1', 'u1', 'forge/a/b', 'b', 'git', '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z');
             INSERT INTO project_keys (owner_id, key, project_id) VALUES ('u1', 'forge/a/old', 'p1');
             INSERT INTO project_members (project_id, user_id, role, added_at) VALUES
                 ('p1', 'u1', 'owner', '2026-02-01T00:00:00Z'),
                 ('p1', 'u2', 'editor', '2026-02-02T00:00:00Z');",
        )
        .unwrap();
        super::embedded::migrations::runner()
            .run(&mut conn)
            .unwrap();
        let mut stmt = conn
            .prepare("SELECT user_id || ' ' || key FROM project_member_keys ORDER BY key")
            .unwrap();
        let keys = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(keys, ["u2 forge/a/b", "u2 forge/a/old"]);
    }

    #[test]
    fn v3_creates_the_admin_of_an_empty_database() {
        let mut conn = v2_database();
        super::embedded::migrations::runner()
            .run(&mut conn)
            .unwrap();
        let (name, is_admin, id): (String, bool, String) = conn
            .query_row("SELECT name, is_admin, id FROM users", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .unwrap();
        assert_eq!((name.as_str(), is_admin), ("admin", true));
        let id: uuid::Uuid = id.parse().unwrap();
        assert_eq!(id.get_version_num(), 7);
        let violations: i64 = conn
            .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(violations, 0);
    }

    #[test]
    fn a_new_project_is_owned_and_has_its_owner_as_a_member() {
        let mut store = Store::open_in_memory().unwrap();
        let inbox = store.inbox().unwrap();
        assert_eq!(store.inbox().unwrap().id, inbox.id);
        let rows: i64 = store
            .conn
            .query_row(
                "SELECT count(*) FROM projects p
                 JOIN project_members m ON m.project_id = p.id AND m.user_id = p.owner_id
                 WHERE m.role = 'owner'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(rows, 1);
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
        let Err(Error::SchemaVersion { database, .. }) = Store::open_existing(&path) else {
            panic!("an older database was expected to be refused");
        };
        let left: i32 = conn
            .query_row(
                "SELECT max(version) FROM refinery_schema_history",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(database, Some(left));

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
