//! Snapshots on real files in temporary directories.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use nudo_core::backup;
use nudo_core::model::{NewTask, ProjectKind};
use nudo_core::project::ProjectIdentity;
use nudo_core::{Error, Store};
use tempfile::TempDir;

fn store_with_tasks(dir: &Path, count: usize) -> Store {
    let mut store = Store::open(dir.join("nudo.db")).unwrap();
    let project = store
        .resolve_project(
            &ProjectIdentity {
                key: "example.com/me/foo".into(),
                name: "foo".into(),
                kind: ProjectKind::Git,
                root: PathBuf::from("/src/foo"),
            },
            "laptop",
        )
        .unwrap();
    for i in 0..count {
        store
            .add_task(NewTask {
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
    let name = format!("nudo-{}.db", at(when).format("%Y%m%dT%H%M%S%.3fZ"));
    std::fs::write(dir.join(name), b"").unwrap();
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
fn snapshots_can_be_opened_as_a_store() {
    let tmp = TempDir::new().unwrap();
    let store = store_with_tasks(tmp.path(), 2);
    let snapshot = store.snapshot(&tmp.path().join("backups")).unwrap();

    let restored = Store::open(&snapshot.path).unwrap();
    assert_eq!(restored.list_tasks(&Default::default()).unwrap().len(), 2);
}

#[test]
fn verify_rejects_garbage() {
    let tmp = TempDir::new().unwrap();
    let bogus = tmp.path().join("nudo-bogus.db");
    std::fs::write(&bogus, b"this is not sqlite").unwrap();
    assert!(backup::verify(&bogus).is_err());
}

#[test]
fn change_counter_moves_only_on_writes() {
    let tmp = TempDir::new().unwrap();
    let mut store = store_with_tasks(tmp.path(), 1);
    let before = store.change_counter();

    store.list_tasks(&Default::default()).unwrap();
    store.snapshot(&tmp.path().join("backups")).unwrap();
    assert_eq!(store.change_counter(), before);

    let project = store.list_projects().unwrap()[0].project.id;
    store
        .add_task(NewTask {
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
    let identity = ProjectIdentity {
        key: "example.com/me/foo".into(),
        name: "foo".into(),
        kind: ProjectKind::Git,
        root: PathBuf::from("/src/foo"),
    };
    let before = store.change_counter();

    let project = store.resolve_project(&identity, "laptop").unwrap();
    store.link_path(project.id, "laptop", "/src/foo").unwrap();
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
    assert!(
        backup::list(&tmp.path().join("missing"))
            .unwrap()
            .is_empty()
    );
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

    let deleted = backup::prune(tmp.path(), 2, 7, at("2026-10-19T13:00:00Z")).unwrap();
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
    assert!(matches!(err, Error::Io(_)), "{err}");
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
        }),
        pending: true,
        last_error: Some("disk full".into()),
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
