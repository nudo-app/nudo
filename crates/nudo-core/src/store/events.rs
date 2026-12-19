//! The log of announced events (ADR of 2026-12-19). Every event an announced write sends is
//! stored by reference, in the transaction of that write, and gets a [`Cursor`]. The cursor
//! travels with the event, so a client that lost the stream can say where it was.

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use chrono::Utc;
use rusqlite::{OptionalExtension, params};

use super::Store;
use crate::Result;
use crate::api::Event;

/// How many events the log keeps, at most.
pub const EVENT_LOG_MAX_ROWS: u64 = 10_000;

/// How long an event stays in the log, at most.
pub const EVENT_LOG_MAX_AGE: Duration = Duration::from_hours(7 * 24);

/// The log is pruned when the events a write logs cross a multiple of this many `seq`s, so
/// a prune does not run on every write.
const PRUNE_EVERY: i64 = 100;

/// A position in the event log: the `seq` of an event and the random `tag` it was given.
/// Written `<seq>.<tag>`, as in the SSE `id:` and in `EventEnvelope::cursor`. The `seq` alone
/// would be reused by a database restored from a backup; the `tag` is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    pub seq: u64,
    pub tag: u32,
}

impl fmt::Display for Cursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.seq, self.tag)
    }
}

/// Why a cursor could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidCursor;

impl fmt::Display for InvalidCursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a cursor is two numbers joined by a dot, such as 42.1234567")
    }
}

impl std::error::Error for InvalidCursor {}

impl FromStr for Cursor {
    type Err = InvalidCursor;

    fn from_str(s: &str) -> std::result::Result<Self, InvalidCursor> {
        let (seq, tag) = s.split_once('.').ok_or(InvalidCursor)?;
        // `parse` accepts a leading `+`; a cursor never has one.
        let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
        if !digits(seq) || !digits(tag) {
            return Err(InvalidCursor);
        }
        Ok(Self {
            seq: seq.parse().map_err(|_| InvalidCursor)?,
            tag: tag.parse().map_err(|_| InvalidCursor)?,
        })
    }
}

/// The columns of a log row, as an event makes them.
struct Row {
    kind: &'static str,
    project_id: String,
    task_id: Option<String>,
    comment_id: Option<String>,
    parent_id: Option<String>,
    created: bool,
}

impl Row {
    /// `None` for `resync`, which is not a change and is never logged.
    fn of(event: &Event) -> Option<Self> {
        let row = match event {
            Event::TaskCreated { task } | Event::TaskUpdated { task } => Self {
                kind: "task",
                project_id: task.project_id.to_string(),
                task_id: Some(task.id.to_string()),
                comment_id: None,
                parent_id: task.parent_id.map(|id| id.to_string()),
                created: matches!(event, Event::TaskCreated { .. }),
            },
            Event::TaskDeleted { id, project_id } => Self {
                kind: "task",
                project_id: project_id.to_string(),
                task_id: Some(id.to_string()),
                comment_id: None,
                parent_id: None,
                created: false,
            },
            Event::ProjectUpdated { project } => Self::project(project.id.to_string()),
            Event::ProjectDeleted { id } => Self::project(id.to_string()),
            Event::CommentAdded {
                comment,
                project_id,
                parent_id,
            } => Self {
                kind: "comment",
                project_id: project_id.to_string(),
                task_id: Some(comment.task_id.to_string()),
                comment_id: Some(comment.id.to_string()),
                parent_id: parent_id.map(|id| id.to_string()),
                created: false,
            },
            Event::LabelsChanged { project_id } => Self {
                kind: "labels",
                ..Self::project(project_id.to_string())
            },
            Event::Resync => return None,
        };
        Some(row)
    }

    fn project(project_id: String) -> Self {
        Self {
            kind: "project",
            project_id,
            task_id: None,
            comment_id: None,
            parent_id: None,
            created: false,
        }
    }
}

/// A random tag.
///
/// # Panics
///
/// If the operating system has no source of randomness, which nothing here can recover from.
fn random_tag() -> u32 {
    let mut bytes = [0u8; 4];
    getrandom::fill(&mut bytes).expect("the operating system has a source of randomness");
    u32::from_le_bytes(bytes)
}

impl Store {
    /// Logs `events`, one row each, and returns their cursors in the same order (`None` for
    /// `resync`, which is not logged). It prunes the log when the new rows cross a multiple of
    /// 100 `seq`s. It runs in its own transaction, or in that of the write it is called
    /// inside of, and the rows are committed or rolled back with it.
    pub fn log_events(&mut self, events: &[Event]) -> Result<Vec<Option<Cursor>>> {
        self.log_events_at(events, Utc::now().timestamp_millis())
    }

    /// [`Store::log_events`] with the clock given as unix milliseconds. The clock is only
    /// used to prune by age.
    fn log_events_at(&mut self, events: &[Event], now_ms: i64) -> Result<Vec<Option<Cursor>>> {
        self.immediate(|store| {
            let mut cursors = Vec::with_capacity(events.len());
            let mut seqs: Option<(i64, i64)> = None;
            {
                let mut insert = store.conn.prepare_cached(
                    "INSERT INTO events (tag, at, kind, project_id, task_id, comment_id, parent_id, created) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                )?;
                for event in events {
                    let Some(row) = Row::of(event) else {
                        cursors.push(None);
                        continue;
                    };
                    let tag = random_tag();
                    insert.execute(params![
                        i64::from(tag),
                        now_ms,
                        row.kind,
                        row.project_id,
                        row.task_id,
                        row.comment_id,
                        row.parent_id,
                        row.created,
                    ])?;
                    let seq = store.conn.last_insert_rowid();
                    seqs = Some(seqs.map_or((seq, seq), |(first, _)| (first, seq)));
                    cursors.push(Some(Cursor {
                        seq: u64::try_from(seq).expect("an AUTOINCREMENT seq is positive"),
                        tag,
                    }));
                }
            }
            if let Some((first, last)) = seqs
                && last / PRUNE_EVERY > (first - 1) / PRUNE_EVERY
            {
                store.prune_events(now_ms)?;
            }
            Ok(cursors)
        })
    }

    /// Deletes the events beyond [`EVENT_LOG_MAX_ROWS`] and older than [`EVENT_LOG_MAX_AGE`].
    fn prune_events(&self, now_ms: i64) -> Result<()> {
        let max_age = i64::try_from(EVENT_LOG_MAX_AGE.as_millis()).unwrap_or(i64::MAX);
        let max_rows = i64::try_from(EVENT_LOG_MAX_ROWS).unwrap_or(i64::MAX);
        self.conn.execute(
            "DELETE FROM events WHERE seq <= (SELECT MAX(seq) FROM events) - ?1 OR at < ?2",
            params![max_rows, now_ms.saturating_sub(max_age)],
        )?;
        Ok(())
    }

    /// Whether the log has the event `cursor` points at: a row with that `seq` and that
    /// `tag`. False when it was pruned, when `seq` is ahead of the log, and when the `tag`
    /// differs, which is what a database restored from a backup looks like.
    pub fn check_cursor(&self, cursor: Cursor) -> Result<bool> {
        let (Ok(seq), tag) = (i64::try_from(cursor.seq), i64::from(cursor.tag)) else {
            return Ok(false);
        };
        let found: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM events WHERE seq = ?1 AND tag = ?2",
                params![seq, tag],
                |r| r.get(0),
            )
            .optional()?;
        Ok(found.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;
    use crate::model::{ProjectId, TaskId};

    fn deleted() -> Event {
        Event::TaskDeleted {
            id: TaskId::now_v7(),
            project_id: ProjectId::now_v7(),
        }
    }

    fn count(store: &Store) -> i64 {
        store
            .conn
            .query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))
            .unwrap()
    }

    fn min_seq(store: &Store) -> i64 {
        store
            .conn
            .query_row("SELECT MIN(seq) FROM events", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn a_cursor_is_written_and_read_as_seq_dot_tag() {
        let cursor = Cursor { seq: 42, tag: 7 };
        assert_eq!(cursor.to_string(), "42.7");
        assert_eq!("42.7".parse::<Cursor>(), Ok(cursor));
        for bad in [
            "", "42", "42.", ".7", "4.2.7", "a.7", "+4.7", "4.-7", "4. 7",
        ] {
            assert_eq!(bad.parse::<Cursor>(), Err(InvalidCursor), "{bad:?}");
        }
        // Past the range of the numbers.
        assert!("1.4294967296".parse::<Cursor>().is_err());
        assert!("18446744073709551616.1".parse::<Cursor>().is_err());
    }

    #[test]
    fn each_event_gets_the_next_seq_and_a_cursor_that_checks() {
        let mut store = Store::open_in_memory().unwrap();
        let cursors = store
            .log_events(&[deleted(), Event::Resync, deleted()])
            .unwrap();
        assert_eq!(cursors.len(), 3);
        assert_eq!(cursors[1], None, "resync is not logged");
        let (first, second) = (cursors[0].unwrap(), cursors[2].unwrap());
        assert_eq!((first.seq, second.seq), (1, 2));
        assert_eq!(count(&store), 2);
        assert!(store.check_cursor(first).unwrap());
        assert!(store.check_cursor(second).unwrap());
        let ahead = Cursor { seq: 3, ..second };
        assert!(!store.check_cursor(ahead).unwrap());
        let huge = Cursor {
            seq: u64::MAX,
            tag: 0,
        };
        assert!(!store.check_cursor(huge).unwrap());
    }

    #[test]
    fn a_cursor_survives_reopening_the_database() {
        let dir = tempfile_dir();
        let path = dir.join("nudo.db");
        let cursor = {
            let mut store = Store::open(&path).unwrap();
            store.log_events(&[deleted()]).unwrap()[0].unwrap()
        };
        let mut store = Store::open(&path).unwrap();
        assert!(store.check_cursor(cursor).unwrap());
        let next = store.log_events(&[deleted()]).unwrap()[0].unwrap();
        assert_eq!(next.seq, cursor.seq + 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn tempfile_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("nudo-events-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_restored_database_does_not_honour_a_cursor_of_the_one_it_replaced() {
        let mut store = Store::open_in_memory().unwrap();
        let before = store.log_events(&[deleted()]).unwrap()[0].unwrap();
        // A restore brings back the database as of an earlier time: the rows of later events
        // are gone and their `seq`s are given to other events.
        store.conn.execute("DELETE FROM events", []).unwrap();
        store
            .conn
            .execute("DELETE FROM sqlite_sequence WHERE name = 'events'", [])
            .unwrap();
        let after = store.log_events(&[deleted()]).unwrap()[0].unwrap();
        assert_eq!(after.seq, before.seq, "the seq was reused");
        assert!(store.check_cursor(after).unwrap());
        // (A 1-in-4-billion collision of tags is the only way this fails.)
        assert!(!store.check_cursor(before).unwrap());
    }

    #[test]
    fn a_write_that_fails_leaves_no_row() {
        let mut store = Store::open_in_memory().unwrap();
        let result: Result<()> = store.immediate(|store| {
            store.log_events(&[deleted()])?;
            Err(Error::from(rusqlite::Error::QueryReturnedNoRows))
        });
        assert!(result.is_err());
        assert_eq!(count(&store), 0);
        // The failed row did not consume a seq.
        let cursor = store.log_events(&[deleted()]).unwrap()[0].unwrap();
        assert_eq!(cursor.seq, 1);
    }

    #[test]
    fn the_log_keeps_the_last_rows_and_never_reuses_a_seq() {
        let mut store = Store::open_in_memory().unwrap();
        let total = EVENT_LOG_MAX_ROWS + 150;
        let now = Utc::now().timestamp_millis();
        for _ in 0..total {
            store.log_events_at(&[deleted()], now).unwrap();
        }
        // Pruned at every multiple of 100: the last prune was at `total` rounded down.
        let kept = count(&store);
        assert!(
            (EVENT_LOG_MAX_ROWS..EVENT_LOG_MAX_ROWS + 100).contains(&kept.cast_unsigned()),
            "{kept} rows"
        );
        assert!(min_seq(&store) > 100, "the oldest rows are gone");
        let next = store.log_events_at(&[deleted()], now).unwrap()[0].unwrap();
        assert_eq!(next.seq, total + 1);
    }

    #[test]
    fn a_write_that_logs_several_events_prunes_when_it_crosses_a_multiple_of_100() {
        let mut store = Store::open_in_memory().unwrap();
        let day = 24 * 60 * 60 * 1000;
        let now = 100 * day;
        // 95 old events, then a batch of 10 that crosses seq 100 without landing on it.
        for _ in 0..95 {
            store.log_events_at(&[deleted()], now - 8 * day).unwrap();
        }
        assert_eq!(count(&store), 95, "not pruned before the multiple of 100");
        store.log_events_at(&vec![deleted(); 10], now).unwrap();
        assert_eq!(count(&store), 10, "the old rows went with the prune");
    }

    #[test]
    fn the_log_drops_what_is_older_than_a_week() {
        let mut store = Store::open_in_memory().unwrap();
        let day = 24 * 60 * 60 * 1000;
        let now = 100 * day;
        let old = store
            .log_events_at(&vec![deleted(); 99], now - 8 * day)
            .unwrap()[0]
            .unwrap();
        let recent = store.log_events_at(&[deleted()], now).unwrap()[0].unwrap();
        // The 100th event crosses the multiple of 100 and prunes.
        assert_eq!(recent.seq, 100);
        assert_eq!(count(&store), 1, "only the recent event is left");
        assert!(!store.check_cursor(old).unwrap());
        assert!(store.check_cursor(recent).unwrap());
    }
}
