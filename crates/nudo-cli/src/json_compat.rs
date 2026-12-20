//! `--json` output, typed, against the builders it replaced: each `legacy_*` below is the
//! code a command used before its output had a type of its own (`json!` objects and
//! `to_string_pretty`), copied as it was. Every output type must print the same bytes,
//! since scripts and agents may compare them. The fixtures are fixed (IDs, times, paths),
//! so the comparison is exact; the literal goldens at the end also hold if `serde_json`
//! ever changes how it orders keys.

use std::collections::HashMap;
use std::path::PathBuf;

use chrono::{DateTime, NaiveDate, Utc};
use nudo_core::backup::{BackupStatus, Snapshot};
use nudo_core::config::Source;
use nudo_core::model::{
    InitOutcome, Project, ProjectId, ProjectKind, ProjectSummary, SearchHit, Task, TaskId, TaskRef,
};
use serde::Serialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::cloud::CloudFolder;
use crate::commands::Stopped;
use crate::commands::backup::BackupReport;
use crate::commands::config::{ConfigChanged, ConfigFile, ConfigValue};
use crate::commands::deps::{DependencyAdded, DependencyRemoved};
use crate::commands::projects::{Export, ProjectRow};
use crate::commands::standup::{Standup, Today, Tomorrow, Weekend, Yesterday};
use crate::commands::tasks::{Deleted, Shown};
use crate::error::Error;
use crate::output::render_json;
use crate::report::Report;

/// `Ctx::emit` before: every value pretty, as it serializes.
fn legacy_emit<T: Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).expect("API values always serialize")
}

/// `nudo backup --json` before.
fn legacy_backup(
    snapshot: Option<&Snapshot>,
    status: &BackupStatus,
    synced: Option<bool>,
    folders: &[CloudFolder],
) -> String {
    let cloud_folders: Vec<_> = folders
        .iter()
        .map(|f| json!({ "path": f.path, "label": f.label }))
        .collect();
    legacy_emit(
        &json!({ "snapshot": snapshot, "status": status, "synced": synced, "cloud_folders": cloud_folders }),
    )
}

/// `Failure::to_json` before, as `main` printed it.
fn legacy_error(message: &str, code: &str, hint: Option<&str>, applied: &[Task]) -> String {
    let mut body = json!({ "error": message, "code": code, "hint": hint });
    if !applied.is_empty() {
        body["applied"] = serde_json::to_value(applied).expect("tasks serialize");
    }
    body.to_string()
}

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text).unwrap().to_utc()
}

fn date(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

fn project(n: u128, name: &str, kind: ProjectKind) -> Project {
    Project {
        id: ProjectId::from_uuid(Uuid::from_u128(
            0x0190_0000_0000_7000_8000_0000_0000_0000 + n,
        )),
        key: format!("forgejo.example.com/xleon/{name}"),
        name: name.into(),
        kind,
        created_at: at("2026-11-01T08:00:00Z"),
        updated_at: at("2026-11-02T09:30:00.5Z"),
        archived_at: None,
        stages: Vec::new(),
        role: nudo_core::model::Role::Owner,
        shared: false,
    }
}

fn task(n: u128, title: &str) -> Task {
    Task {
        stage: None,
        completed_from: None,
        stage_entered_at: None,
        created_by: None,
        completed_by: None,
        id: TaskId::from_uuid(Uuid::from_u128(
            0x0191_0000_0000_7000_8000_0000_0000_0000 + n,
        )),
        project_id: project(1, "nudo", ProjectKind::Git).id,
        parent_id: None,
        title: title.into(),
        notes_md: "notes with **bold**,\n\"quotes\" and a\ttab".into(),
        due_date: Some(date("2026-11-09")),
        due_time: None,
        completed_at: None,
        position: 1.5,
        created_at: at("2026-11-08T10:00:00Z"),
        updated_at: at("2026-11-08T10:00:00.123456Z"),
        deleted_at: None,
        labels: Vec::new(),
        comments: Vec::new(),
        links: Vec::new(),
        depends_on: Vec::new(),
        blocks: Vec::new(),
    }
}

fn tasks() -> Vec<Task> {
    let parent = task(1, "release");
    let child = Task {
        parent_id: Some(parent.id),
        completed_at: Some(at("2026-11-09T07:15:00Z")),
        due_date: None,
        position: -2.0,
        ..task(2, "write the changelog")
    };
    vec![parent, child]
}

fn status() -> BackupStatus {
    BackupStatus {
        enabled: true,
        dir: Some("/home/me/Dropbox/nudo".into()),
        keep: 10,
        days: 30,
        delay_secs: 60,
        count: 3,
        latest: Some(snapshot()),
        pending: false,
        last_error: Some("disk full".into()),
        search_index_rebuilt_at: Some(at("2026-11-07T12:00:00Z")),
    }
}

fn snapshot() -> Snapshot {
    Snapshot {
        path: "/home/me/Dropbox/nudo/nudo-20261109.db".into(),
        taken_at: at("2026-11-09T06:00:00Z"),
        size: 4096,
        search_index_rebuilt: false,
    }
}

#[test]
fn pretty_outputs_keep_their_bytes() {
    let tasks = tasks();
    let one = tasks[0].clone();
    assert_eq!(render_json(&one), legacy_emit(&one));
    assert_eq!(render_json(&tasks), legacy_emit(&tasks));
    assert_eq!(
        render_json(&Vec::<Task>::new()),
        legacy_emit(&Vec::<Task>::new())
    );

    let hits = vec![
        SearchHit {
            task: tasks[0].clone(),
            snippet: Some("notes with **bold**".into()),
        },
        SearchHit {
            task: tasks[1].clone(),
            snippet: None,
        },
    ];
    assert_eq!(render_json(&hits), legacy_emit(&hits));

    let outcome = InitOutcome {
        project: project(2, "notes", ProjectKind::Dir),
        nested_paths: vec!["/home/me/notes/old".into()],
        parent: Some(project(3, "home", ProjectKind::Dir)),
    };
    assert_eq!(render_json(&outcome), legacy_emit(&outcome));
    let alone = InitOutcome {
        nested_paths: Vec::new(),
        parent: None,
        ..outcome
    };
    assert_eq!(render_json(&alone), legacy_emit(&alone));
    let project = project(4, "Inbox", ProjectKind::Inbox);
    assert_eq!(render_json(&project), legacy_emit(&project));

    let summaries = [
        ProjectSummary {
            project: project.clone(),
            open_tasks: 2,
            overdue_tasks: 1,
        },
        ProjectSummary {
            project: self::project(5, "gone", ProjectKind::Dir),
            open_tasks: 0,
            overdue_tasks: 0,
        },
    ];
    let rows = vec![
        ProjectRow {
            summary: &summaries[0],
            paths: Vec::new(),
            missing_path: false,
        },
        ProjectRow {
            summary: &summaries[1],
            paths: vec!["/home/me/gone", "/mnt/gone"],
            missing_path: true,
        },
    ];
    assert_eq!(render_json(&rows), legacy_emit(&rows));

    let standup = Standup {
        yesterday: Yesterday {
            date: date("2026-11-08"),
            completed: vec![tasks[1].clone()],
        },
        weekend: None,
        today: Today {
            date: date("2026-11-09"),
            completed: Vec::new(),
            overdue: vec![tasks[0].clone()],
            due: tasks.clone(),
        },
        tomorrow: Tomorrow {
            date: date("2026-11-10"),
            due: Vec::new(),
        },
        titles: HashMap::from([(tasks[0].id, tasks[0].title.clone())]),
    };
    assert_eq!(render_json(&standup), legacy_emit(&standup));

    let monday = Standup {
        weekend: Some(Weekend {
            from: date("2026-11-06"),
            to: date("2026-11-07"),
            completed: vec![tasks[0].clone()],
        }),
        ..standup
    };
    assert_eq!(render_json(&monday), legacy_emit(&monday));
}

#[test]
fn sorted_outputs_keep_their_bytes() {
    let tasks = tasks();
    let (task, subtasks) = (tasks[0].clone(), vec![tasks[1].clone()]);
    let shown = Shown {
        task: task.clone(),
        subtasks: subtasks.clone(),
    };
    assert_eq!(
        render_json(&shown),
        legacy_emit(&json!({ "task": task, "subtasks": subtasks }))
    );
    let lone = Shown {
        task: task.clone(),
        subtasks: Vec::new(),
    };
    let none: Vec<Task> = Vec::new();
    assert_eq!(
        render_json(&lone),
        legacy_emit(&json!({ "task": task, "subtasks": none }))
    );

    let deleted = Deleted::from(tasks.clone());
    assert_eq!(
        render_json(&deleted),
        legacy_emit(&json!({ "deleted": tasks }))
    );

    let summaries = [
        project(1, "nudo", ProjectKind::Git),
        project(4, "Inbox", ProjectKind::Inbox),
    ];
    let exported_at = at("2026-11-09T06:31:18.987654Z");
    let export = Export {
        exported_at,
        projects: summaries.to_vec(),
        tasks: tasks.clone(),
    };
    let legacy = legacy_emit(&json!({
        "exported_at": exported_at,
        "projects": summaries.to_vec(),
        "tasks": tasks,
    }));
    assert_eq!(render_json(&export), legacy);

    let folders = vec![
        CloudFolder {
            path: "/home/me/Dropbox".into(),
            label: "Dropbox".into(),
        },
        CloudFolder {
            path: "/home/me/Library/CloudStorage/kDrive".into(),
            label: "kDrive".into(),
        },
    ];
    let cases = [
        (Some(snapshot()), status(), Some(true), folders.clone()),
        (None, status(), Some(false), folders),
        (None, status(), Some(false), Vec::new()),
        (None, BackupStatus::disabled(), None, Vec::new()),
    ];
    for (snapshot, status, synced, cloud_folders) in cases {
        let legacy = legacy_backup(snapshot.as_ref(), &status, synced, &cloud_folders);
        let report = BackupReport {
            snapshot,
            status,
            synced,
            cloud_folders,
            local_paths: true,
        };
        assert_eq!(render_json(&report), legacy);
    }
}

#[test]
fn compact_outputs_keep_their_bytes() {
    for stopped in [true, false] {
        assert_eq!(
            render_json(&Stopped { stopped }),
            json!({ "stopped": stopped }).to_string()
        );
    }

    for content in [
        "",
        "# mine\nserver = \"http://host:7878\"\n\n[backup]\nkeep = 5\n",
    ] {
        let path = PathBuf::from("/home/me/.config/nudo/config.toml");
        let legacy = json!({ "path": path, "content": content, "unknown_keys": [] }).to_string();
        let file = ConfigFile {
            content: content.into(),
            path,
            unknown_keys: Vec::new(),
        };
        assert_eq!(render_json(&file), legacy);
    }

    let values = [
        ("server", Some("http://other:7878"), Source::Env),
        ("backup.keep", Some("5"), Source::File),
        ("backup.keep", Some("10"), Source::Default),
        ("backup.dir", None, Source::Default),
    ];
    for (key, value, source) in values {
        let value = value.map(str::to_string);
        let legacy = json!({ "key": key, "value": value, "source": source.as_str() }).to_string();
        let shown = ConfigValue {
            key,
            source: source.as_str(),
            value,
        };
        assert_eq!(render_json(&shown), legacy);
    }

    let notes = [
        None,
        Some("Restarted the local nudod to apply it.".to_string()),
    ];
    for note in notes {
        let key = "backup.dir".to_string();
        let legacy = json!({ "key": key, "note": note }).to_string();
        let changed = ConfigChanged { key: &key, note };
        assert_eq!(render_json(&changed), legacy);
    }
}

#[test]
fn error_objects_keep_their_bytes() {
    let tasks = tasks();
    let api = || Error::Api {
        code: "not_found".into(),
        message: "not found: task 1a2b".into(),
        subject: None,
        reason: None,
    };
    let refused = || Error::Refused {
        code: "no_project",
        message: "'/tmp/x' is not inside a git repo or an initialized project".into(),
    };
    let cases = [
        (
            api(),
            legacy_error("not found: task 1a2b", "not_found", None, &[]),
        ),
        (
            refused().with_hint("run `nudo init`"),
            legacy_error(
                "'/tmp/x' is not inside a git repo or an initialized project",
                "no_project",
                Some("run `nudo init`"),
                &[],
            ),
        ),
        (
            api().with_applied(&tasks),
            legacy_error("not found: task 1a2b", "not_found", None, &tasks),
        ),
        (
            api().with_applied(&tasks).with_hint("see `nudo ls`"),
            legacy_error(
                "not found: task 1a2b",
                "not_found",
                Some("see `nudo ls`"),
                &tasks,
            ),
        ),
        (
            Error::Invalid("bad date 'x'".into()).with_applied(&[]),
            legacy_error("bad date 'x'", "invalid", None, &[]),
        ),
    ];
    for (err, legacy) in cases {
        assert_eq!(
            Report::from(err).render(true, &crate::output::Style::plain()),
            legacy
        );
    }
}

/// Literal bytes, independent of how `serde_json` orders keys.
#[test]
#[expect(clippy::too_many_lines, reason = "the goldens are literal bytes")]
fn outputs_match_their_goldens() {
    assert_eq!(
        render_json(&Stopped { stopped: false }),
        r#"{"stopped":false}"#
    );
    let changed = ConfigChanged {
        key: "lang",
        note: None,
    };
    assert_eq!(render_json(&changed), r#"{"key":"lang","note":null}"#);
    let shown = ConfigValue {
        key: "server",
        source: "env",
        value: Some("http://x".into()),
    };
    assert_eq!(
        render_json(&shown),
        r#"{"key":"server","source":"env","value":"http://x"}"#
    );
    let file = ConfigFile {
        content: "a = 1\n".into(),
        path: "/c/config.toml".into(),
        unknown_keys: vec!["a".into()],
    };
    assert_eq!(
        render_json(&file),
        r#"{"content":"a = 1\n","path":"/c/config.toml","unknown_keys":["a"]}"#
    );
    let err = Error::Refused {
        code: "not_found",
        message: "x".into(),
    };
    assert_eq!(
        Report::from(err).render(true, &crate::output::Style::plain()),
        r#"{"code":"not_found","error":"x","hint":null}"#
    );

    let task = Task {
        notes_md: String::new(),
        ..task(1, "release")
    };
    // In declaration order.
    let pretty = r#"{
  "id": "01910000-0000-7000-8000-000000000001",
  "short_id": "000001",
  "project_id": "01900000-0000-7000-8000-000000000001",
  "parent_id": null,
  "title": "release",
  "notes_md": "",
  "notes_hash": "cbf29ce484222325",
  "due_date": "2026-11-09",
  "due_time": null,
  "stage": null,
  "completed_from": null,
  "stage_entered_at": null,
  "created_by": null,
  "completed_by": null,
  "completed_at": null,
  "position": 1.5,
  "created_at": "2026-11-08T10:00:00Z",
  "updated_at": "2026-11-08T10:00:00.123456Z",
  "deleted_at": null,
  "labels": [],
  "comments": [],
  "links": [],
  "depends_on": [],
  "blocks": [],
  "blocked": false
}"#;
    assert_eq!(render_json(&task), pretty);
    // Sorted, the task inside too.
    let sorted = r#"{
  "deleted": [
    {
      "blocked": false,
      "blocks": [],
      "comments": [],
      "completed_at": null,
      "completed_by": null,
      "completed_from": null,
      "created_at": "2026-11-08T10:00:00Z",
      "created_by": null,
      "deleted_at": null,
      "depends_on": [],
      "due_date": "2026-11-09",
      "due_time": null,
      "id": "01910000-0000-7000-8000-000000000001",
      "labels": [],
      "links": [],
      "notes_hash": "cbf29ce484222325",
      "notes_md": "",
      "parent_id": null,
      "position": 1.5,
      "project_id": "01900000-0000-7000-8000-000000000001",
      "short_id": "000001",
      "stage": null,
      "stage_entered_at": null,
      "title": "release",
      "updated_at": "2026-11-08T10:00:00.123456Z"
    }
  ]
}"#;
    assert_eq!(render_json(&Deleted::from(vec![task])), sorted);

    // The applied tasks come first, sorted the same way.
    let err = Error::Invalid("bad".into()).with_applied(&[self::task(2, "t")]);
    let body = Report::from(err).render(true, &crate::output::Style::plain());
    assert!(
        body.starts_with(
            r#"{"applied":[{"blocked":false,"blocks":[],"comments":[],"completed_at":null,"#
        ),
        "{body}"
    );
    assert!(
        body.ends_with(r#""code":"invalid","error":"bad","hint":null}"#),
        "{body}"
    );
    let _: Value = serde_json::from_str(&body).unwrap();
}

#[test]
fn a_task_that_waits_is_blocked_and_a_removed_dependency_names_both_ids() {
    let awaited = task(2, "build");
    let waiting = Task {
        depends_on: vec![TaskRef {
            id: awaited.id,
            project_id: awaited.project_id,
            title: awaited.title.clone(),
            completed_at: None,
        }],
        ..task(1, "release")
    };
    let value: Value = serde_json::from_str(&render_json(&waiting)).unwrap();
    assert_eq!(value["blocked"], true);
    assert_eq!(
        value["depends_on"],
        json!([{
            "id": "01910000-0000-7000-8000-000000000002",
            "short_id": "000002",
            "project_id": "01900000-0000-7000-8000-000000000001",
            "title": "build",
            "completed_at": null,
        }])
    );
    let removed = DependencyRemoved {
        task: waiting.id,
        depends_on: awaited.id,
    };
    assert_eq!(
        render_json(&removed),
        r#"{
  "depends_on": "01910000-0000-7000-8000-000000000002",
  "task": "01910000-0000-7000-8000-000000000001"
}"#
    );
}

#[test]
fn an_added_dependency_is_the_task_with_created() {
    let task = task(1, "release");
    let plain: Value = serde_json::from_str(&render_json(&task)).unwrap();
    for created in [false, true] {
        let body = render_json(&DependencyAdded {
            task: &task,
            created,
        });
        let added: Value = serde_json::from_str(&body).unwrap();
        let mut expected = plain.as_object().unwrap().clone();
        expected.insert("created".into(), json!(created));
        assert_eq!(added, Value::Object(expected));
        assert!(
            body.ends_with(&format!("\"created\": {created}\n}}")),
            "{body}"
        );
    }
}
