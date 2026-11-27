//! Database access: projects, tasks, labels, comments and remote links. Used by the server
//! (`nudod`).
//!
//! [`Store`] is one type with one `impl` block per aggregate: project resolution and
//! paths in `resolve`, projects in `projects`, tasks in `tasks`, labels in `labels`,
//! comments in `comments`, pairing codes in `pairings`, remote links in `links` and their sync state rule in `link_sync`, search in `search`, users and sessions in
//! `sessions` and the purge in `purge`. `ids` writes and reads ids and colors in SQLite.
//! This module opens the database and holds what they share.

use std::fmt::Write;
use std::path::Path;

use chrono::NaiveDate;
use rusqlite::{Connection, Row};

pub use self::links::Linked;
pub use self::pairings::{NewPairing, PairedSession};
pub use self::sessions::{
    ENV_TOKEN_DEVICE, MAX_DEVICE_NAME_CHARS, Session, TOKEN_PREFIX, TokenHash, generate_token,
    hash_token,
};
use crate::model::{DueFilter, MIN_ID_FRAGMENT_LEN, StatusFilter, Task, TaskFilter, TaskId};
use crate::{Error, Result, TextField};

mod comments;
mod dependencies;
mod ids;
mod labels;
mod link_sync;
mod links;
mod pairings;
mod projects;
mod purge;
mod resolve;
mod search;
mod sessions;
mod tasks;

mod embedded {
    refinery::embed_migrations!("migrations");
}

pub const INBOX_KEY: &str = "inbox";

type SqlArgs = Vec<Box<dyn rusqlite::ToSql>>;

/// Qualified with `t.`, so queries select them `FROM tasks t`.
const TASK_COLS: &str = "t.id, t.project_id, t.parent_id, t.title, t.notes_md, t.due_date, \
                         t.completed_at, t.position, t.created_at, t.updated_at, t.deleted_at, t.due_time";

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
        Ok(Self { conn })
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
        labels: Vec::new(),
        comments: Vec::new(),
        links: Vec::new(),
        depends_on: Vec::new(),
        blocks: Vec::new(),
    })
}

/// `ids` as one JSON array of strings, for `json_each`: a listing reads what its tasks have
/// with one query, whatever their number. UUIDs need no JSON escaping.
fn json_ids(ids: impl Iterator<Item = TaskId>) -> String {
    let mut json = String::from("[");
    for (i, id) in ids.enumerate() {
        let comma = if i == 0 { "" } else { "," };
        write!(json, "{comma}\"{id}\"").expect("writing to a String never fails");
    }
    json.push(']');
    json
}

/// Whether `fragment`, already trimmed and lowercased, can be part of a task or comment ID: at least
/// [`MIN_ID_FRAGMENT_LEN`] characters, all hex digits or `-`.
fn is_id_fragment(fragment: &str) -> bool {
    fragment.len() >= MIN_ID_FRAGMENT_LEN
        && fragment.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// Fails with [`Error::ControlCharacter`] on the first character of `text` that
/// `forbidden` refuses.
fn check_text(text: &str, field: TextField, forbidden: fn(char) -> bool) -> Result<()> {
    match text.chars().find(|&c| forbidden(c)) {
        Some(found) => Err(Error::ControlCharacter { field, found }),
        None => Ok(()),
    }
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
    use crate::model::{NewTask, ProjectKind, TaskId};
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
}

#[cfg(test)]
mod tests {
    use super::Store;
    use crate::Error;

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
        assert!(result.is_err());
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
        assert!(result.is_err());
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
}
