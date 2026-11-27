//! Snapshots on real files in temporary directories.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use nudo_core::backup;
use nudo_core::model::{NewTask, TaskFilter};
use nudo_core::{Error, Store};
use tempfile::TempDir;

mod common;
use common::{MACHINE, git_identity};

fn store_with_tasks(dir: &Path, count: usize) -> Store {
    let mut store = Store::open(dir.join("nudo.db")).unwrap();
    let project = store
        .resolve_project(&git_identity("example.com/me/foo", "/src/foo"), MACHINE)
        .unwrap();
    for i in 0..count {
        store
            .add_task(&NewTask {
                project_id: project.id,
                title: format!("task {i}"),
                ..Default::default()
            })
            .unwrap();
    }
    store
}

fn at(s: &str) -> DateTime<Utc> {
    s.parse().unwrap()
}

/// Creates an empty file named like a snapshot taken at `when`.
fn fake_snapshot(dir: &Path, when: &str) {
    std::fs::write(dir.join(backup::file_name(at(when))), b"").unwrap();
}

fn names(dir: &Path) -> Vec<String> {
    backup::list(dir)
        .unwrap()
        .iter()
        .map(|s| s.taken_at.format("%m-%d %H:%M").to_string())
        .collect()
}

#[test]
fn snapshot_is_a_verified_standalone_copy() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 3);
    let dir = tmp.path().join("backups/nested");

    let snapshot = store.snapshot(&dir).unwrap();
    assert!(snapshot.path.starts_with(&dir));
    assert!(snapshot.size > 0);
    assert_eq!(backup::verify(&snapshot.path).unwrap(), 3);

    // Only the final file is left: no partial or WAL files next to it.
    let files: Vec<_> = std::fs::read_dir(&dir).unwrap().collect();
    assert_eq!(files.len(), 1);
    assert_eq!(backup::list(&dir).unwrap(), [snapshot]);
}

#[test]
fn a_snapshot_is_verified_and_finished_without_the_store() {
    let tmp = TempDir::new().unwrap();
    let mut store = store_with_tasks(tmp.path(), 3);
    let dir = tmp.path().join("backups");

    let pending = store.start_snapshot(&dir).unwrap();
    // The store is free again: a write after the copy is not in the snapshot.
    let project = store.list_projects(None).unwrap()[0].project.id;
    store
        .add_task(&NewTask {
            project_id: project,
            title: "after the copy".into(),
            ..Default::default()
        })
        .unwrap();
    assert!(!pending.verify().unwrap(), "nothing to rebuild");
    let snapshot = pending.finish(false).unwrap();
    assert_eq!(backup::verify(&snapshot.path).unwrap(), 3);
    assert_eq!(store.list_tasks(&TaskFilter::default()).unwrap().len(), 4);
    assert_eq!(backup::list(&dir).unwrap(), [snapshot]);

    // A snapshot dropped before it is finished leaves nothing behind.
    let pending = store.start_snapshot(&dir).unwrap();
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
    drop(pending);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
}

#[test]
fn snapshots_can_be_opened_as_a_store() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 2);
    let snapshot = store.snapshot(&tmp.path().join("backups")).unwrap();

    let restored = Store::open(&snapshot.path).unwrap();
    assert_eq!(
        restored.list_tasks(&TaskFilter::default()).unwrap().len(),
        2
    );
}

#[test]
fn verify_rejects_garbage() {
    let tmp = TempDir::new().unwrap();
    let bogus = tmp.path().join("nudo-bogus.db");
    std::fs::write(&bogus, b"this is not sqlite").unwrap();
    assert!(matches!(backup::verify(&bogus), Err(Error::Db(_))));
}

#[test]
fn verify_leaves_the_snapshot_untouched() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 2);
    let dir = tmp.path().join("backups");
    let snapshot = store.snapshot(&dir).unwrap();
    let before = std::fs::read(&snapshot.path).unwrap();

    backup::verify(&snapshot.path).unwrap();
    assert_eq!(std::fs::read(&snapshot.path).unwrap(), before);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
}

#[test]
fn verify_rejects_a_search_index_out_of_sync() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 2);
    let snapshot = store.snapshot(&tmp.path().join("backups")).unwrap();

    // Renumbering rowids skips the triggers, as a VACUUM that didn't keep them would.
    let conn = rusqlite::Connection::open(&snapshot.path).unwrap();
    conn.execute("UPDATE tasks SET rowid = rowid + 100", [])
        .unwrap();
    drop(conn);
    assert!(matches!(
        backup::verify(&snapshot.path),
        Err(Error::SearchIndex(_))
    ));
}

#[test]
fn verify_doesnt_blame_the_search_index_for_damaged_tasks() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 2);
    let snapshot = store.snapshot(&tmp.path().join("backups")).unwrap();

    let conn = rusqlite::Connection::open(&snapshot.path).unwrap();
    let (root, page_size): (usize, usize) = conn
        .query_row(
            "SELECT rootpage, page_size FROM sqlite_master, pragma_page_size
             WHERE name = 'tasks'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    drop(conn);
    let mut bytes = std::fs::read(&snapshot.path).unwrap();
    let start = (root - 1) * page_size;
    bytes[start + 100..start + page_size].fill(0xA5);
    std::fs::write(&snapshot.path, bytes).unwrap();

    assert!(matches!(
        backup::verify(&snapshot.path),
        Err(Error::Corrupt(_))
    ));
}

#[test]
fn snapshot_rebuilds_a_search_index_out_of_sync() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 2);
    // Renumbering rowids skips the triggers, which desyncs the live index.
    let live = rusqlite::Connection::open(tmp.path().join("nudo.db")).unwrap();
    live.execute("UPDATE tasks SET rowid = rowid + 100", [])
        .unwrap();
    drop(live);

    let snapshot = store.snapshot(&tmp.path().join("backups")).unwrap();
    assert!(snapshot.search_index_rebuilt);
    assert_eq!(backup::verify(&snapshot.path).unwrap(), 2);
    let filter = nudo_core::model::TaskFilter::default();
    let restored = Store::open(&snapshot.path).unwrap();
    assert_eq!(restored.search("task", &filter).unwrap().len(), 2);
    assert_eq!(store.search("task", &filter).unwrap().len(), 2);

    let next = store.snapshot(&tmp.path().join("backups")).unwrap();
    assert!(!next.search_index_rebuilt, "the live index was repaired");
}

#[test]
fn snapshot_rebuilds_a_broken_search_index() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 2);
    let live = rusqlite::Connection::open(tmp.path().join("nudo.db")).unwrap();
    live.execute("DELETE FROM tasks_fts_data", []).unwrap();
    drop(live);

    let snapshot = store.snapshot(&tmp.path().join("backups")).unwrap();
    assert!(snapshot.search_index_rebuilt);
    let filter = nudo_core::model::TaskFilter::default();
    assert_eq!(store.search("task", &filter).unwrap().len(), 2);
}

#[test]
fn snapshot_of_a_healthy_database_rebuilds_nothing() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 2);
    let snapshot = store.snapshot(&tmp.path().join("backups")).unwrap();
    assert!(!snapshot.search_index_rebuilt);
}

#[test]
fn verify_tells_an_unwritable_snapshot_from_a_corrupt_one() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 2);
    let snapshot = store.snapshot(&tmp.path().join("backups")).unwrap();
    let mut permissions = std::fs::metadata(&snapshot.path).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&snapshot.path, permissions).unwrap();

    // Root can write to it anyway, and then there is nothing to tell apart.
    if std::fs::OpenOptions::new()
        .write(true)
        .open(&snapshot.path)
        .is_err()
    {
        assert!(matches!(backup::verify(&snapshot.path), Err(Error::Db(_))));
    }
}

#[test]
fn change_counter_moves_only_on_writes() {
    let tmp = TempDir::new().unwrap();
    let mut store = store_with_tasks(tmp.path(), 1);
    let before = store.change_counter();

    store.list_tasks(&TaskFilter::default()).unwrap();
    store.snapshot(&tmp.path().join("backups")).unwrap();
    assert_eq!(store.change_counter(), before);

    let project = store.list_projects(None).unwrap()[0].project.id;
    store
        .add_task(&NewTask {
            project_id: project,
            title: "new".into(),
            ..Default::default()
        })
        .unwrap();
    assert!(store.change_counter() > before);
}

#[test]
fn resolving_a_known_project_is_not_a_change() {
    let tmp = TempDir::new().unwrap();
    let mut store = store_with_tasks(tmp.path(), 0);
    let identity = git_identity("example.com/me/foo", "/src/foo");
    let before = store.change_counter();

    let project = store.resolve_project(&identity, MACHINE).unwrap();
    store.link_path(project.id, MACHINE, "/src/foo").unwrap();
    assert_eq!(store.change_counter(), before);
}

#[test]
fn list_ignores_other_files_and_sorts_newest_first() {
    let tmp = TempDir::new().unwrap();
    fake_snapshot(tmp.path(), "2026-10-18T10:00:00Z");
    fake_snapshot(tmp.path(), "2026-10-19T09:00:00Z");
    std::fs::write(tmp.path().join("notes.txt"), b"").unwrap();
    std::fs::write(tmp.path().join(".nudo-x.db.partial"), b"").unwrap();

    assert_eq!(names(tmp.path()), ["10-19 09:00", "10-18 10:00"]);
    assert_eq!(backup::list(&tmp.path().join("missing")).unwrap(), []);
}

#[test]
fn prune_keeps_recent_ones_and_one_per_day() {
    let tmp = TempDir::new().unwrap();
    for when in [
        "2026-10-19T12:00:00Z",
        "2026-10-19T11:00:00Z",
        "2026-10-19T10:00:00Z",
        "2026-10-18T20:00:00Z",
        "2026-10-18T08:00:00Z",
        "2026-10-15T08:00:00Z",
        "2026-09-01T08:00:00Z", // older than `days`
    ] {
        fake_snapshot(tmp.path(), when);
    }
    std::fs::write(tmp.path().join("unrelated.db"), b"").unwrap();

    let deleted = backup::prune(tmp.path(), 2, 7, at("2026-10-19T13:00:00Z"))
        .unwrap()
        .deleted;
    assert_eq!(deleted.len(), 3);
    // The 2 most recent, then the newest of each other day within 7 days.
    assert_eq!(
        names(tmp.path()),
        ["10-19 12:00", "10-19 11:00", "10-18 20:00", "10-15 08:00"]
    );
    assert!(tmp.path().join("unrelated.db").exists());
}

#[test]
fn prune_always_keeps_at_least_one() {
    let tmp = TempDir::new().unwrap();
    fake_snapshot(tmp.path(), "2026-01-01T00:00:00Z");
    backup::prune(tmp.path(), 0, 0, at("2026-10-19T00:00:00Z")).unwrap();
    assert_eq!(backup::list(tmp.path()).unwrap().len(), 1);
}

#[test]
fn snapshot_into_an_unwritable_place_fails_cleanly() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 1);
    let file = tmp.path().join("a-file");
    std::fs::write(&file, b"").unwrap();
    // A directory cannot be created under a regular file.
    let err = store.snapshot(&file.join("backups")).unwrap_err();
    let Error::Io { path, .. } = &err else {
        panic!("{err}");
    };
    assert_eq!(path, &file.join("backups"));
    assert!(err.to_string().contains("a-file"), "{err}");
}

#[cfg(unix)]
#[test]
fn start_snapshot_refuses_a_non_utf8_dir() {
    use std::os::unix::ffi::OsStrExt;

    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 1);
    let dir = tmp
        .path()
        .join(std::ffi::OsStr::from_bytes(b"backups-\xff"));
    let err = store.start_snapshot(&dir).unwrap_err();
    assert!(
        matches!(&err, Error::Io { path, .. } if path == &dir),
        "{err}"
    );
    assert!(!dir.exists());
}

#[test]
fn backup_status_round_trips_through_json() {
    let status = backup::BackupStatus {
        enabled: true,
        dir: Some(PathBuf::from("/backups")),
        keep: 10,
        days: 30,
        delay_secs: 60,
        count: 3,
        latest: Some(backup::Snapshot {
            path: PathBuf::from("/backups/nudo-20261019T024553.123Z.db"),
            taken_at: at("2026-10-19T02:45:53.123Z"),
            size: 4096,
            search_index_rebuilt: false,
        }),
        pending: true,
        last_error: Some("disk full".into()),
        search_index_rebuilt_at: Some(at("2026-10-19T02:45:53.123Z")),
    };
    let json = serde_json::to_value(&status).unwrap();
    // The CLI reads these names; renaming one must show up here.
    assert_eq!(json["dir"], "/backups");
    assert_eq!(json["count"], 3);
    assert_eq!(json["latest"]["taken_at"], "2026-10-19T02:45:53.123Z");
    assert_eq!(json["last_error"], "disk full");
    let back: backup::BackupStatus = serde_json::from_value(json).unwrap();
    assert_eq!(back, status);
}
