//! Database snapshots: taking, verifying, listing and pruning them.
//!
//! A snapshot is a standalone SQLite file named `nudo-<UTC timestamp>.db`. It is written
//! under a temporary name, verified and then renamed, so a folder synced to the cloud
//! never sees a half-written snapshot.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Days, NaiveDateTime, SubsecRound, Utc};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;

use crate::{Error, Result, Store};

const PREFIX: &str = "nudo-";
const SUFFIX: &str = ".db";
const STAMP: &str = "%Y%m%dT%H%M%S%.3fZ";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Snapshot {
    pub path: PathBuf,
    pub taken_at: DateTime<Utc>,
    pub size: u64,
}

impl Store {
    /// Takes a consistent snapshot into `dir` (created if needed) and verifies it.
    pub fn snapshot(&self, dir: &Path) -> Result<Snapshot> {
        std::fs::create_dir_all(dir)?;
        // Truncated to what the file name stores, so `list` reads back the same value.
        let taken_at = Utc::now().trunc_subsecs(3);
        let name = format!("{PREFIX}{}{SUFFIX}", taken_at.format(STAMP));
        let partial = dir.join(format!(".{name}.partial"));
        let path = dir.join(&name);
        // VACUUM INTO refuses to overwrite; a leftover from a crash is safe to drop.
        let _ = std::fs::remove_file(&partial);

        let result = self
            .conn
            .execute("VACUUM INTO ?1", [partial.to_string_lossy()])
            .map_err(Error::from)
            .and_then(|_| verify(&partial))
            .and_then(|_| Ok(std::fs::rename(&partial, &path)?));
        if let Err(err) = result {
            let _ = std::fs::remove_file(&partial);
            return Err(err);
        }
        Ok(Snapshot {
            size: std::fs::metadata(&path)?.len(),
            path,
            taken_at,
        })
    }

    /// Counts every row changed since the database was opened. Comparing two readings
    /// tells whether there is anything new to back up.
    pub fn change_counter(&self) -> u64 {
        self.conn.total_changes()
    }
}

/// Opens a snapshot read-only and checks it is a sound nudo database.
/// Returns its number of tasks.
pub fn verify(path: &Path) -> Result<u64> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let check: String = conn.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    if check != "ok" {
        return Err(Error::Invalid(format!(
            "snapshot {} failed the integrity check: {check}",
            path.display()
        )));
    }
    let tasks: i64 = conn.query_row("SELECT count(*) FROM tasks", [], |r| r.get(0))?;
    Ok(tasks as u64)
}

/// Snapshots in `dir`, newest first. Other files in the folder are ignored.
pub fn list(dir: &Path) -> Result<Vec<Snapshot>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut snapshots = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Some(taken_at) = entry.file_name().to_str().and_then(parse_name) else {
            continue;
        };
        snapshots.push(Snapshot {
            size: entry.metadata()?.len(),
            path: entry.path(),
            taken_at,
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
            std::fs::remove_file(&snapshot.path)?;
            deleted.push(snapshot.path.clone());
        }
    }
    Ok(deleted)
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
        let name = format!("{PREFIX}{}{SUFFIX}", at.format(STAMP));
        assert_eq!(name, "nudo-20261019T024553.123Z.db");
        assert_eq!(parse_name(&name), Some(at));
        assert_eq!(parse_name("notes.db"), None);
        assert_eq!(parse_name(".nudo-20261019T024553.123Z.db.partial"), None);
    }
}
