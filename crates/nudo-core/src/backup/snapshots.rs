//! Taking, verifying, listing and pruning snapshots.
//!
//! A snapshot is a standalone SQLite file named `nudo-<UTC timestamp>.db`. It is written
//! under a temporary name, verified and then renamed, so a folder synced to the cloud
//! never sees a half-written snapshot.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Days, NaiveDateTime, SubsecRound, Utc};
use rusqlite::{Connection, ErrorCode, OpenFlags};

use super::Snapshot;
use crate::{Error, Result, Store, private_files};

const PREFIX: &str = "nudo-";
const SUFFIX: &str = ".db";
const STAMP: &str = "%Y%m%dT%H%M%S%.3fZ";
const REBUILD_SEARCH_INDEX: &str = "INSERT INTO tasks_fts (tasks_fts) VALUES ('rebuild')";

impl Store {
    /// Takes a consistent snapshot into `dir` (created if needed) and verifies it: the
    /// phases of [`Store::start_snapshot`] in one call, for a caller that need not release
    /// the store in between. `nudod` runs the phases itself, so that only the copy holds
    /// its store lock.
    pub fn snapshot(&self, dir: &Path) -> Result<Snapshot> {
        let pending = self.start_snapshot(dir)?;
        let search_index_rebuilt = pending.verify()?;
        if search_index_rebuilt {
            self.rebuild_search_index()?;
        }
        pending.finish(search_index_rebuilt)
    }

    /// Copies the database into a temporary file in `dir` (created if needed), the only
    /// phase of a snapshot that needs the store. The rest is done on the result without
    /// it: [`PendingSnapshot::verify`], then [`Store::rebuild_search_index`] if that says
    /// so, then [`PendingSnapshot::finish`].
    pub fn start_snapshot(&self, dir: &Path) -> Result<PendingSnapshot> {
        // Before creating anything: SQLite takes the target as text.
        crate::utf8_path(dir)?;
        private_files::create_dir(dir).map_err(Error::io(dir))?;
        for old in list(dir)? {
            private_files::restrict(&old.path);
        }
        // Truncated to what the file name stores, so `list` reads back the same value.
        let taken_at = Utc::now().trunc_subsecs(3);
        let name = file_name(taken_at);
        let pending = PendingSnapshot {
            partial: dir.join(format!(".{name}.partial")),
            path: dir.join(&name),
            taken_at,
            finished: false,
        };
        // VACUUM INTO refuses to overwrite; a leftover from a crash is safe to drop.
        let _ = std::fs::remove_file(&pending.partial);
        // Nor does it mind an empty file, which is how the copy is private from the start.
        private_files::ensure_file(&pending.partial).map_err(Error::io(&pending.partial))?;
        self.conn
            .execute("VACUUM INTO ?1", [crate::utf8_path(&pending.partial)?])?;
        Ok(pending)
    }

    /// Rebuilds the live search index from the tasks, after [`PendingSnapshot::verify`]
    /// found the snapshot's out of sync.
    pub fn rebuild_search_index(&self) -> Result<()> {
        self.conn.execute(REBUILD_SEARCH_INDEX, [])?;
        Ok(())
    }

    /// Counts every row changed since the database was opened. Comparing two readings
    /// tells whether there is anything new to back up.
    pub fn change_counter(&self) -> u64 {
        self.conn.total_changes()
    }
}

/// A snapshot copied by [`Store::start_snapshot`] but not yet verified nor in place. Its
/// temporary file is removed if it is dropped before [`PendingSnapshot::finish`].
#[derive(Debug)]
pub struct PendingSnapshot {
    partial: PathBuf,
    path: PathBuf,
    taken_at: DateTime<Utc>,
    finished: bool,
}

impl PendingSnapshot {
    /// [`verify`], rebuilding the snapshot's search index if that is what fails: it can be
    /// derived from the tasks, so a bad index must not stop the backups. Needs no store.
    ///
    /// Returns whether it rebuilt it, in which case the live index must be rebuilt too,
    /// with [`Store::rebuild_search_index`]: the snapshot's index may be bad only because
    /// the live one is, and the other way round if `VACUUM INTO` renumbered the rows. The
    /// live one goes after the snapshot's, so a failure here leaves it as it was and the
    /// next backup finds the problem again.
    pub fn verify(&self) -> Result<bool> {
        match verify(&self.partial) {
            Err(Error::SearchIndex(reason)) => {
                tracing::warn!("backup: rebuilding the search index: {reason}");
                let snapshot =
                    Connection::open_with_flags(&self.partial, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
                snapshot.execute(REBUILD_SEARCH_INDEX, [])?;
                drop(snapshot);
                verify(&self.partial)?;
                Ok(true)
            }
            result => result.map(|_| false),
        }
    }

    /// Puts the verified snapshot in place under its final name. Needs no store.
    pub fn finish(mut self, search_index_rebuilt: bool) -> Result<Snapshot> {
        std::fs::rename(&self.partial, &self.path).map_err(Error::io(&self.path))?;
        self.finished = true;
        Ok(Snapshot {
            size: std::fs::metadata(&self.path)
                .map_err(Error::io(&self.path))?
                .len(),
            path: self.path.clone(),
            taken_at: self.taken_at,
            search_index_rebuilt,
        })
    }
}

impl Drop for PendingSnapshot {
    fn drop(&mut self) {
        if !self.finished {
            let _ = std::fs::remove_file(&self.partial);
        }
    }
}

/// Checks that a snapshot is a sound nudo database, search index included.
/// Returns its number of tasks.
///
/// Opens it read-write, because FTS5's integrity check is an `INSERT`; it changes
/// nothing, and a snapshot is in rollback mode, so no `-wal` file appears beside it.
///
/// The search index goes first: `PRAGMA integrity_check` looks inside FTS5 tables too, so
/// a broken index would otherwise be reported as [`Error::Corrupt`], which isn't repairable.
/// FTS5's check also reads the tasks, so it only blames the index if the tasks are sound.
pub fn verify(path: &Path) -> Result<u64> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    // The search index points at tasks by rowid, which VACUUM INTO doesn't promise to
    // keep for a table without an INTEGER PRIMARY KEY. `PRAGMA integrity_check` doesn't
    // look at that; FTS5's check with rank 1 compares the index with the tasks.
    match conn.execute(
        "INSERT INTO tasks_fts (tasks_fts, rank) VALUES ('integrity-check', 1)",
        [],
    ) {
        Err(err) if err.sqlite_error_code() == Some(ErrorCode::DatabaseCorrupt) => {
            integrity_check(&conn, "PRAGMA integrity_check(tasks)", path)?;
            return Err(Error::SearchIndex(format!(
                "snapshot {} has a bad search index: {err}",
                path.display()
            )));
        }
        result => result?,
    };
    integrity_check(&conn, "PRAGMA integrity_check", path)?;
    let tasks: u64 = conn.query_row("SELECT count(*) FROM tasks", [], |r| r.get(0))?;
    Ok(tasks)
}

fn integrity_check(conn: &Connection, pragma: &str, path: &Path) -> Result<()> {
    let check: String = conn.query_row(pragma, [], |r| r.get(0))?;
    if check == "ok" {
        return Ok(());
    }
    Err(Error::Corrupt(format!(
        "snapshot {} failed the integrity check: {check}",
        path.display()
    )))
}

/// Snapshots in `dir`, newest first. Other files in the folder are ignored, and so are
/// snapshots that vanish while listing (a cloud sync, another prune).
pub fn list(dir: &Path) -> Result<Vec<Snapshot>> {
    list_with(dir, |entry| entry.metadata().map(|m| m.len()))
}

/// [`list`] with the way to read a snapshot's size as a parameter, so a test can make it fail.
fn list_with(
    dir: &Path,
    size: impl Fn(&std::fs::DirEntry) -> std::io::Result<u64>,
) -> Result<Vec<Snapshot>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(Error::io(dir)(e)),
    };
    let mut snapshots = Vec::new();
    for entry in entries {
        let entry = entry.map_err(Error::io(dir))?;
        let Some(taken_at) = entry.file_name().to_str().and_then(parse_name) else {
            continue;
        };
        let size = match size(&entry) {
            Ok(size) => size,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(Error::io(entry.path())(e)),
        };
        snapshots.push(Snapshot {
            size,
            path: entry.path(),
            taken_at,
            search_index_rebuilt: false,
        });
    }
    snapshots.sort_by_key(|s| std::cmp::Reverse(s.taken_at));
    Ok(snapshots)
}

/// What [`prune`] did.
#[derive(Debug)]
pub struct Pruned {
    /// Snapshots no longer there: deleted, or already gone when it tried.
    pub deleted: Vec<PathBuf>,
    /// Snapshots it could not delete. Pruning goes on after each.
    pub failed: Vec<Error>,
}

/// Deletes old snapshots, keeping the `keep` most recent ones plus the newest one of each
/// of the last `days` days (UTC). At least one snapshot is always kept.
///
/// Fails only if the folder cannot be listed. A snapshot that cannot be deleted is
/// reported in [`Pruned::failed`] and the rest are still pruned.
pub fn prune(dir: &Path, keep: usize, days: u32, now: DateTime<Utc>) -> Result<Pruned> {
    prune_with(dir, keep, days, now, |path| std::fs::remove_file(path))
}

/// [`prune`] with the way to delete a snapshot as a parameter, so a test can make it fail.
fn prune_with(
    dir: &Path,
    keep: usize,
    days: u32,
    now: DateTime<Utc>,
    mut remove: impl FnMut(&Path) -> std::io::Result<()>,
) -> Result<Pruned> {
    let snapshots = list(dir)?;
    let oldest_day = now
        .date_naive()
        .checked_sub_days(Days::new(days.into()))
        .unwrap_or_default();

    let mut days_seen = HashSet::new();
    let mut pruned = Pruned {
        deleted: Vec::new(),
        failed: Vec::new(),
    };
    for (i, snapshot) in snapshots.iter().enumerate() {
        let day = snapshot.taken_at.date_naive();
        let newest_of_its_day = days_seen.insert(day);
        let recent = i < keep.max(1);
        let daily = newest_of_its_day && days > 0 && day > oldest_day;
        if recent || daily {
            continue;
        }
        match remove(&snapshot.path) {
            Ok(()) => pruned.deleted.push(snapshot.path.clone()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                pruned.deleted.push(snapshot.path.clone());
            }
            Err(e) => pruned.failed.push(Error::io(&snapshot.path)(e)),
        }
    }
    Ok(pruned)
}

/// The file name of a snapshot taken at `at`, to the millisecond. The inverse of
/// `parse_name`.
pub fn file_name(at: DateTime<Utc>) -> String {
    format!("{PREFIX}{}{SUFFIX}", at.format(STAMP))
}

fn parse_name(name: &str) -> Option<DateTime<Utc>> {
    let stamp = name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
    let naive = NaiveDateTime::parse_from_str(stamp, STAMP).ok()?;
    Some(naive.and_utc())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        let at = "2026-10-19T02:45:53.123Z".parse::<DateTime<Utc>>().unwrap();
        let name = file_name(at);
        assert_eq!(name, "nudo-20261019T024553.123Z.db");
        assert_eq!(parse_name(&name), Some(at));
        assert_eq!(parse_name("notes.db"), None);
        assert_eq!(parse_name(".nudo-20261019T024553.123Z.db.partial"), None);
    }

    fn touch_snapshots(dir: &Path, stamps: &[&str]) {
        for stamp in stamps {
            let at = stamp.parse::<DateTime<Utc>>().unwrap();
            std::fs::write(dir.join(file_name(at)), b"x").unwrap();
        }
    }

    fn io_error(kind: std::io::ErrorKind) -> std::io::Error {
        std::io::Error::new(kind, "injected")
    }

    const FOUR: [&str; 4] = [
        "2026-10-19T12:00:00Z",
        "2026-10-18T12:00:00Z",
        "2026-10-17T12:00:00Z",
        "2026-10-16T12:00:00Z",
    ];

    #[test]
    fn list_skips_files_that_vanish() {
        let tmp = tempfile::tempdir().unwrap();
        touch_snapshots(tmp.path(), &FOUR);
        let gone = file_name(FOUR[1].parse().unwrap());
        let listed = list_with(tmp.path(), |entry| {
            if entry.file_name().to_str() == Some(gone.as_str()) {
                Err(io_error(std::io::ErrorKind::NotFound))
            } else {
                Ok(1)
            }
        })
        .unwrap();
        assert_eq!(listed.len(), 3);
        assert!(listed.iter().all(|s| !s.path.ends_with(&gone)));
    }

    #[test]
    fn list_reports_other_errors() {
        let tmp = tempfile::tempdir().unwrap();
        touch_snapshots(tmp.path(), &FOUR);
        let err = list_with(tmp.path(), |_| {
            Err(io_error(std::io::ErrorKind::PermissionDenied))
        })
        .unwrap_err();
        assert!(matches!(err, Error::Io { .. }));
    }

    #[test]
    fn prune_keeps_going_after_a_failure() {
        let tmp = tempfile::tempdir().unwrap();
        touch_snapshots(tmp.path(), &FOUR);
        let now = "2026-10-19T13:00:00Z".parse().unwrap();
        let mut calls = 0;
        let pruned = prune_with(tmp.path(), 1, 0, now, |path| {
            calls += 1;
            if calls == 1 {
                Err(io_error(std::io::ErrorKind::PermissionDenied))
            } else {
                std::fs::remove_file(path)
            }
        })
        .unwrap();
        assert_eq!(pruned.deleted.len(), 2);
        assert_eq!(pruned.failed.len(), 1);
        assert!(matches!(pruned.failed[0], Error::Io { .. }));
    }

    #[test]
    fn prune_counts_a_vanished_file_as_gone() {
        let tmp = tempfile::tempdir().unwrap();
        touch_snapshots(tmp.path(), &FOUR);
        let now = "2026-10-19T13:00:00Z".parse().unwrap();
        let pruned = prune_with(tmp.path(), 1, 0, now, |_| {
            Err(io_error(std::io::ErrorKind::NotFound))
        })
        .unwrap();
        assert_eq!(pruned.deleted.len(), 3);
        assert!(pruned.failed.is_empty());
    }
}
