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
use crate::{Error, Result, Store};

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
        std::fs::create_dir_all(dir).map_err(Error::io(dir))?;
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

/// Snapshots in `dir`, newest first. Other files in the folder are ignored.
pub fn list(dir: &Path) -> Result<Vec<Snapshot>> {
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
        snapshots.push(Snapshot {
            size: entry.metadata().map_err(Error::io(entry.path()))?.len(),
            path: entry.path(),
            taken_at,
            search_index_rebuilt: false,
        });
    }
    snapshots.sort_by_key(|s| std::cmp::Reverse(s.taken_at));
    Ok(snapshots)
}

/// Deletes old snapshots, keeping the `keep` most recent ones plus the newest one of each
/// of the last `days` days (UTC). At least one snapshot is always kept.
/// Returns the deleted paths.
pub fn prune(dir: &Path, keep: usize, days: u32, now: DateTime<Utc>) -> Result<Vec<PathBuf>> {
    let snapshots = list(dir)?;
    let oldest_day = now
        .date_naive()
        .checked_sub_days(Days::new(days.into()))
        .unwrap_or_default();

    let mut days_seen = HashSet::new();
    let mut deleted = Vec::new();
    for (i, snapshot) in snapshots.iter().enumerate() {
        let day = snapshot.taken_at.date_naive();
        let newest_of_its_day = days_seen.insert(day);
        let recent = i < keep.max(1);
        let daily = newest_of_its_day && days > 0 && day > oldest_day;
        if !recent && !daily {
            std::fs::remove_file(&snapshot.path).map_err(Error::io(&snapshot.path))?;
            deleted.push(snapshot.path.clone());
        }
    }
    Ok(deleted)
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
}
