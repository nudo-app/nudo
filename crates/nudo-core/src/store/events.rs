//! The log of announced events (ADR of 2026-12-19). Every event an announced write sends is
//! stored by reference, in the transaction of that write, and gets a [`Cursor`]. The cursor
//! travels with the event, so a client that lost the stream can say where it was.

use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use chrono::Utc;
use rusqlite::{OptionalExtension, params};
use uuid::Uuid;

use super::Store;
use crate::api::Event;
use crate::model::{CommentId, ProjectId, TaskId};
use crate::{Error, Result};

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

    /// Records that the write that logged the event `seq` changed which projects `users`
    /// reach. The rows are pruned with the event.
    pub fn log_access_changes(&mut self, users: &[Uuid], seq: u64) -> Result<()> {
        let seq = i64::try_from(seq).expect("the seq of a logged event fits in an i64");
        let mut insert = self
            .conn
            .prepare_cached("INSERT OR IGNORE INTO event_access (user_id, seq) VALUES (?1, ?2)")?;
        for user in users {
            insert.execute(params![user.to_string(), seq])?;
        }
        Ok(())
    }

    /// Whether the projects `user` reaches changed after the event `since`, as far as the log
    /// goes back.
    pub fn access_changed_since(&self, user: Uuid, since: u64) -> Result<bool> {
        let since = i64::try_from(since).unwrap_or(i64::MAX);
        Ok(self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM event_access WHERE user_id = ?1 AND seq > ?2)",
            params![user.to_string(), since],
            |r| r.get(0),
        )?)
    }
}

/// A page of [`Store::replay`].
#[derive(Debug, Clone, PartialEq)]
pub struct ReplayPage {
    /// The events of the page, oldest first, each with the cursor of the last row of its group.
    pub events: Vec<(Cursor, Event)>,
    /// Where the next page starts (the `after` to ask it with), or `None` when this one was
    /// the last. It is the end of the groups that were read, not the cursor of the last
    /// event: a group that is omitted (see [`Store::replay`]) is read too.
    pub next: Option<u64>,
    /// True when the log no longer has everything after `after` (it was pruned while the
    /// replay went on): the page is empty and what was lost is not known, so the client
    /// must reload.
    pub pruned: bool,
}

impl Store {
    /// The cursor of the newest event in the log, or `None` if it is empty.
    pub fn event_head(&self) -> Result<Option<Cursor>> {
        let head: Option<(i64, i64)> = self
            .conn
            .query_row(
                "SELECT seq, tag FROM events ORDER BY seq DESC LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        Ok(head.map(|(seq, tag)| Cursor {
            seq: u64::try_from(seq).expect("an AUTOINCREMENT seq is positive"),
            tag: u32::try_from(tag).expect("a tag is written from a u32"),
        }))
    }

    /// What changed in the log after `since` up to `upto`, summarised: one event per entity
    /// (a task, a comment, a project, the labels of a project), rebuilt from its current
    /// state and not from what each write did. A page holds the `limit` groups whose last
    /// row is after `after` (`since` for the first page, then the `next` of the previous
    /// one), oldest last row first, so a gap of any size is read in pages.
    ///
    /// - a task that is deleted or gone comes as `task_deleted`; one created within the gap
    ///   as `task_created`; any other as `task_updated`;
    /// - a comment that exists comes as `comment_added`, withdrawn or not; one that no
    ///   longer exists, or whose task was deleted, is omitted;
    /// - a project that exists comes as `project_updated` (there is no `project_created`),
    ///   one that no longer exists as `project_deleted`;
    /// - the labels of a project as `labels_changed`.
    ///
    /// The events carry no session, and they use the current state: one may already show a
    /// write after `upto`, which then arrives live as well. Events are idempotent. Nor is
    /// the order between entities kept (a `comment_added` may come before the
    /// `task_updated` of the same write).
    pub fn replay(&self, since: u64, after: u64, upto: u64, limit: usize) -> Result<ReplayPage> {
        self.replay_in(since, after, upto, limit, None)
    }

    /// [`Store::replay`] for a reader that reaches only `projects` (`None` for all): the
    /// groups of any other project are read, to keep the paging, but never rebuilt, so the
    /// page has nothing of them. A task that left one of `projects` for another project
    /// comes as `task_deleted`.
    pub fn replay_in(
        &self,
        since: u64,
        after: u64,
        upto: u64,
        limit: usize,
        projects: Option<&HashSet<ProjectId>>,
    ) -> Result<ReplayPage> {
        let to_i64 = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
        let limit_rows = i64::try_from(limit).unwrap_or(i64::MAX);
        // The log is pruned from its oldest end, and a `seq` is never reused, so it has all
        // that is after `after` if it still holds the row that follows it.
        let oldest: Option<i64> = self
            .conn
            .query_row("SELECT MIN(seq) FROM events", [], |r| r.get(0))?;
        if oldest.is_none_or(|oldest| oldest > to_i64(after).saturating_add(1)) {
            return Ok(ReplayPage {
                events: Vec::new(),
                next: None,
                pruned: true,
            });
        }
        let mut stmt = self.conn.prepare_cached(
            "SELECT g.kind, e.project_id, e.task_id, e.comment_id, g.created, g.last, e.tag
             FROM (
                 SELECT kind, MAX(seq) AS last, MAX(created) AS created, project_id
                 FROM events
                 WHERE seq > ?1 AND seq <= ?3
                 GROUP BY kind, CASE kind WHEN 'task' THEN task_id WHEN 'comment' THEN comment_id ELSE project_id END
                 HAVING MAX(seq) > ?2
                 ORDER BY last
                 LIMIT ?4
             ) g JOIN events e ON e.seq = g.last
             ORDER BY g.last",
        )?;
        let groups = stmt
            .query_map(
                params![to_i64(since), to_i64(after), to_i64(upto), limit_rows],
                |r| {
                    Ok(Group {
                        kind: r.get(0)?,
                        project_id: r.get(1)?,
                        task_id: r.get(2)?,
                        comment_id: r.get(3)?,
                        created: r.get(4)?,
                        last: r.get(5)?,
                        tag: r.get(6)?,
                    })
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let next = if groups.len() == limit {
            groups.last().map(|g| g.last.unsigned_abs())
        } else {
            None
        };
        let mut events = Vec::with_capacity(groups.len());
        for group in &groups {
            let reached = projects.is_none_or(|projects| {
                group
                    .project_id
                    .parse::<ProjectId>()
                    .is_ok_and(|id| projects.contains(&id))
            });
            let cursor = Cursor {
                seq: group.last.unsigned_abs(),
                tag: u32::try_from(group.tag).unwrap_or_default(),
            };
            let event = if reached {
                self.rebuild(group)?
                    .and_then(|event| still_reached(event, group, projects))
            } else {
                self.departure(group, since, upto, projects)?
            };
            if let Some(event) = event {
                events.push((cursor, event));
            }
        }
        Ok(ReplayPage {
            events,
            next,
            pruned: false,
        })
    }

    /// For a reader who does not reach the project of the last row of `group`: a task that
    /// was in one they do reach, earlier in the gap, has left it, which for them is a delete.
    fn departure(
        &self,
        group: &Group,
        since: u64,
        upto: u64,
        projects: Option<&HashSet<ProjectId>>,
    ) -> Result<Option<Event>> {
        let task = group.task_id.as_deref().filter(|_| group.kind == "task");
        let (Some(task), Some(projects)) = (task, projects) else {
            return Ok(None);
        };
        let Ok(id) = task.parse::<TaskId>() else {
            return Ok(None);
        };
        let mut stmt = self.conn.prepare_cached(
            "SELECT project_id FROM events
             WHERE kind = 'task' AND task_id = ?1 AND seq > ?2 AND seq <= ?3
             ORDER BY seq DESC",
        )?;
        let to_i64 = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
        let earlier = stmt
            .query_map(params![task, to_i64(since), to_i64(upto)], |r| {
                r.get::<_, ProjectId>(0)
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(earlier
            .into_iter()
            .find(|project| projects.contains(project))
            .map(|project_id| Event::TaskDeleted { id, project_id }))
    }

    /// The event of a group of rows, from the current state; `None` if there is nothing to say.
    fn rebuild(&self, group: &Group) -> Result<Option<Event>> {
        let project_id = group.project_id.parse::<ProjectId>().ok();
        match (group.kind.as_str(), project_id) {
            ("task", Some(project_id)) => self.rebuild_task(group, project_id),
            ("comment", _) => self.rebuild_comment(group),
            ("project", Some(id)) => Ok(Some(match missing(self.project(id))? {
                Some(project) => Event::ProjectUpdated { project },
                None => Event::ProjectDeleted { id },
            })),
            ("labels", Some(project_id)) => Ok(Some(Event::LabelsChanged { project_id })),
            _ => Ok(None),
        }
    }

    fn rebuild_task(&self, group: &Group, project_id: ProjectId) -> Result<Option<Event>> {
        let Some(id) = group
            .task_id
            .as_deref()
            .and_then(|id| id.parse::<TaskId>().ok())
        else {
            return Ok(None);
        };
        Ok(Some(match missing(self.task(id))? {
            Some(task) if task.deleted_at.is_none() && group.created => Event::TaskCreated { task },
            Some(task) if task.deleted_at.is_none() => Event::TaskUpdated { task },
            _ => Event::TaskDeleted { id, project_id },
        }))
    }

    fn rebuild_comment(&self, group: &Group) -> Result<Option<Event>> {
        let Some(id) = group
            .comment_id
            .as_deref()
            .and_then(|id| id.parse::<CommentId>().ok())
        else {
            return Ok(None);
        };
        let Some(comment) = missing(self.comment(id))? else {
            return Ok(None);
        };
        Ok(missing(self.task(comment.task_id))?
            .filter(|task| task.deleted_at.is_none())
            .map(|task| Event::CommentAdded {
                comment,
                project_id: task.project_id,
                parent_id: task.parent_id,
            }))
    }
}

/// `event`, rebuilt from `group`, for a reader that reaches only `projects`. It has the
/// current state, and the task may be by now in another project than the one of the row: if
/// they don't reach it, the task is deleted for them and its comments are nothing.
fn still_reached(
    event: Event,
    group: &Group,
    projects: Option<&HashSet<ProjectId>>,
) -> Option<Event> {
    let reached = |id| projects.is_none_or(|projects| projects.contains(&id));
    match event {
        Event::TaskCreated { task } | Event::TaskUpdated { task } if !reached(task.project_id) => {
            let project_id = group.project_id.parse().ok()?;
            Some(Event::TaskDeleted {
                id: task.id,
                project_id,
            })
        }
        Event::CommentAdded { project_id, .. } if !reached(project_id) => None,
        event => Some(event),
    }
}

/// `None` for a lookup that found nothing.
fn missing<T>(found: Result<T>) -> Result<Option<T>> {
    match found {
        Ok(value) => Ok(Some(value)),
        Err(Error::NotFound { .. }) => Ok(None),
        Err(err) => Err(err),
    }
}

/// The rows of one entity in a gap, as [`Store::replay`] reads them: `project_id`, the ids and
/// `tag` are those of the last row.
struct Group {
    kind: String,
    project_id: String,
    task_id: Option<String>,
    comment_id: Option<String>,
    created: bool,
    last: i64,
    tag: i64,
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
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nudo.db");
        let cursor = {
            let mut store = Store::open(&path).unwrap();
            store.log_events(&[deleted()]).unwrap()[0].unwrap()
        };
        let mut store = Store::open(&path).unwrap();
        assert!(store.check_cursor(cursor).unwrap());
        let next = store.log_events(&[deleted()]).unwrap()[0].unwrap();
        assert_eq!(next.seq, cursor.seq + 1);
        // Windows cannot remove a directory with an open database in it.
        drop(store);
    }

    #[test]
    fn a_change_of_access_counts_for_its_user_from_before_it() {
        let mut store = Store::open_in_memory().unwrap();
        let user = store.ensure_admin().unwrap();
        // Never written, only asked about.
        let other = Uuid::now_v7();
        let seq = store.log_events(&[deleted()]).unwrap()[0].unwrap().seq;
        store.log_access_changes(&[user, user], seq).unwrap();
        assert!(store.access_changed_since(user, seq - 1).unwrap());
        assert!(!store.access_changed_since(user, seq).unwrap());
        assert!(!store.access_changed_since(other, 0).unwrap());
    }

    #[test]
    fn a_change_of_access_is_pruned_with_its_event() {
        let mut store = Store::open_in_memory().unwrap();
        let user = store.ensure_admin().unwrap();
        let now = Utc::now().timestamp_millis();
        let day = 24 * 60 * 60 * 1000;
        let old = store.log_events_at(&[deleted()], now - 8 * day).unwrap()[0].unwrap();
        store.log_access_changes(&[user], old.seq).unwrap();
        store.log_events_at(&vec![deleted(); 100], now).unwrap();
        assert!(!store.access_changed_since(user, 0).unwrap());
    }

    #[test]
    fn a_write_that_fails_records_no_change_of_access() {
        let mut store = Store::open_in_memory().unwrap();
        let user = store.ensure_admin().unwrap();
        let result: Result<()> = store.immediate(|store| {
            let seq = store.log_events(&[deleted()])?[0].unwrap().seq;
            store.log_access_changes(&[user], seq)?;
            Err(Error::from(rusqlite::Error::QueryReturnedNoRows))
        });
        assert!(result.is_err());
        assert!(!store.access_changed_since(user, 0).unwrap());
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

    #[test]
    fn a_gap_is_replayed_in_pages_with_one_event_per_entity() {
        let mut store = Store::open_in_memory().unwrap();
        assert_eq!(store.event_head().unwrap(), None);
        let task = deleted();
        let mut events: Vec<Event> = (0..249).map(|_| deleted()).collect();
        // The same task three times in the gap makes one event.
        events.extend([task.clone(), task.clone(), task]);
        let cursors = store.log_events(&events).unwrap();
        let head = *cursors.last().unwrap().as_ref().unwrap();
        assert_eq!(store.event_head().unwrap(), Some(head));

        let (mut after, mut sizes, mut seen) = (0, Vec::new(), Vec::new());
        loop {
            let page = store.replay(0, after, head.seq, 100).unwrap();
            sizes.push(page.events.len());
            seen.extend(page.events.into_iter().map(|(cursor, _)| cursor.seq));
            match page.next {
                Some(next) => after = next,
                None => break,
            }
        }
        assert_eq!(sizes, [100, 100, 50]);
        assert_eq!(seen.len(), 250);
        assert!(seen.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(*seen.last().unwrap(), head.seq);

        // Only what is after `since`, and only up to `upto`.
        let page = store.replay(250, 250, 251, 100).unwrap();
        assert_eq!(page.events.len(), 1);
        assert_eq!(page.next, None);
    }

    #[test]
    fn a_replay_for_some_projects_leaves_out_the_others_but_keeps_the_paging() {
        let mut store = Store::open_in_memory().unwrap();
        let (mine, other) = (ProjectId::now_v7(), ProjectId::now_v7());
        let gone = |project_id| Event::TaskDeleted {
            id: TaskId::now_v7(),
            project_id,
        };
        store
            .log_events(&[gone(other), gone(mine), gone(other), gone(mine)])
            .unwrap();
        let only_mine = HashSet::from([mine]);
        // Two groups a page: the first page is full of groups, one of them not mine.
        let page = store.replay_in(0, 0, 4, 2, Some(&only_mine)).unwrap();
        assert_eq!(
            page.events.iter().map(|(c, _)| c.seq).collect::<Vec<_>>(),
            [2]
        );
        assert_eq!(page.next, Some(2));
        let page = store.replay_in(0, 2, 4, 2, Some(&only_mine)).unwrap();
        assert_eq!(
            page.events.iter().map(|(c, _)| c.seq).collect::<Vec<_>>(),
            [4]
        );
        let none = store.replay_in(0, 0, 4, 10, Some(&HashSet::new())).unwrap();
        assert_eq!(none.events.len(), 0);
    }

    #[test]
    fn a_replay_that_the_log_was_pruned_under_says_so() {
        let mut store = Store::open_in_memory().unwrap();
        store
            .log_events(&(0..5).map(|_| deleted()).collect::<Vec<_>>())
            .unwrap();
        assert!(!store.replay(0, 0, 5, 100).unwrap().pruned);
        // Rows 1 to 3 are pruned while a replay of the gap after 0 is at its start...
        store
            .conn
            .execute("DELETE FROM events WHERE seq <= 3", [])
            .unwrap();
        let page = store.replay(0, 0, 5, 100).unwrap();
        assert!(page.pruned && page.events.is_empty() && page.next.is_none());
        // ...but one that is past them is not affected.
        let page = store.replay(0, 3, 5, 100).unwrap();
        assert!(!page.pruned);
        assert_eq!(page.events.len(), 2);
        // An empty log has nothing after any position either.
        store.conn.execute("DELETE FROM events", []).unwrap();
        assert!(store.replay(0, 3, 5, 100).unwrap().pruned);
    }
}
