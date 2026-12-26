//! The contract between the Rust types and the Dart ones: JSON that the server writes, one
//! file per case, read back by `test/wire_round_trip_test.dart` (ADR 0067).
//!
//! Every fixture is checked here against the Rust type: it must read, and the type must write
//! it back unchanged, so a fixture is what the server really sends. The `unknown_` ones are
//! what a newer server may send; Rust reads them as its `Unknown` value (or, for an event,
//! cannot read them at all), and Dart must read them without failing. Timestamps keep at most
//! microseconds, which is all Dart has.

use std::collections::BTreeMap;

use nudo_core::api::{
    AcceptInvitation, AddComment, AddDependency, AddLink, AddMember, CompletionHistory,
    CompletionSlot, CreateInvitation, CreatePairing, CreateProject, Device, EditComment, ErrorBody,
    Event, EventEnvelope, Health, PairRequest, Paired, Pairing, ProjectInvitation, ProjectMember,
    RenameProjectRequest, ReorderRequest, SetStages, UpdateLabel, User,
};
use nudo_core::model::{
    Comment, Completion, Label, LabelSummary, NewTask, Project, ProjectSummary, SearchHit,
    StageDef, Task, TaskCount, TaskLink, TaskPatch, TaskRef, notes_hash,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

const T0: &str = "2026-11-09T00:00:00Z";
const T1: &str = "2026-11-09T10:20:30.123456Z";

fn id(n: u32) -> String {
    format!("0190a8a0-0000-7000-8000-{n:012}")
}

/// The last six characters of the id, as the server writes `short_id`.
fn short(n: u32) -> String {
    format!("{n:06}")
}

fn type_name<T>() -> String {
    let name = std::any::type_name::<T>();
    name.rsplit("::").next().unwrap_or(name).to_string()
}

fn entry(type_name: &str, json: Value, unknown: bool) -> Value {
    let mut fixture = serde_json::Map::new();
    fixture.insert("type".to_string(), type_name.into());
    fixture.insert("json".to_string(), json);
    fixture.insert("unknown".to_string(), unknown.into());
    Value::Object(fixture)
}

/// A payload that `T` reads and writes back as it is.
fn exact<T: Serialize + DeserializeOwned>(json: Value) -> Value {
    let name = type_name::<T>();
    let value: T = serde_json::from_value(json.clone())
        .unwrap_or_else(|e| panic!("{name} does not read its fixture {json}: {e}"));
    assert_eq!(
        serde_json::to_value(&value).unwrap(),
        json,
        "{name} does not write its fixture back unchanged"
    );
    entry(&name, json, false)
}

/// A payload that `T` reads, with a value it does not know.
fn unknown<T: DeserializeOwned>(json: Value) -> Value {
    let name = type_name::<T>();
    serde_json::from_value::<T>(json.clone())
        .unwrap_or_else(|e| panic!("{name} does not read its fixture {json}: {e}"));
    entry(&name, json, true)
}

fn project(kind: &str) -> Value {
    json!({
        "id": id(1), "key": "github:github.com/o/nudo", "name": "nudo", "kind": kind,
        "created_at": T0, "updated_at": T1, "archived_at": null,
        "stages": [
            { "id": "open", "name": null, "color": "5fffff", "color_light": "008787", "blink": false },
            { "id": "needs-input", "name": "Waiting", "color": "ff8787", "color_light": null, "blink": true },
        ],
        "role": "owner", "shared": false,
    })
}

fn label() -> Value {
    json!({
        "id": id(2), "project_id": id(1), "name": "bug", "color": "d93f0b",
        "description": "Something is wrong",
    })
}

fn comment() -> Value {
    json!({
        "id": id(3), "short_id": short(3), "task_id": id(10), "body_md": "Seen **twice**",
        "author": "Opus 5.5", "created_at": T1, "kind": "question", "options": ["yes", "no"],
        "reply_to": id(5), "withdrawn_at": T1, "created_by": id(7),
    })
}

fn link(kind: &str, state: &str) -> Value {
    json!({
        "id": id(4), "short_id": short(4), "source": "github:github.com/o/nudo", "kind": kind,
        "remote_id": "12", "url": "https://github.com/o/nudo/issues/12", "title": "A bug",
        "state": state, "name": "",
    })
}

/// A web link (ADR 0094): `link` kind, a `web:` source and no state.
fn web_link() -> Value {
    json!({
        "id": id(5), "short_id": short(5), "source": "web:acme.atlassian.net", "kind": "link",
        "remote_id": "acme.atlassian.net/browse/CB-6015",
        "url": "https://acme.atlassian.net/browse/CB-6015", "title": "", "state": "",
        "name": "8536647b",
    })
}

fn task_ref(n: u32, completed_at: &Value) -> Value {
    json!({
        "id": id(n), "short_id": short(n), "project_id": id(1), "title": "Other",
        "completed_at": completed_at,
    })
}

fn bare_task() -> Value {
    json!({
        "id": id(10), "short_id": short(10), "project_id": id(1), "parent_id": null,
        "title": "Write it", "notes_md": "", "notes_hash": notes_hash(""),"due_date": null, "due_time": null,
        "stage": null, "completed_from": null, "stage_entered_at": null, "created_by": null, "completed_by": null, "completed_at": null, "position": 1.0, "created_at": T0, "updated_at": T0,
        "deleted_at": null, "labels": [], "comments": [], "links": [], "depends_on": [],
        "blocks": [], "blocked": false,
    })
}

fn full_task() -> Value {
    json!({
        "id": id(11), "short_id": short(11), "project_id": id(1), "parent_id": id(10),
        "title": "Ship it", "notes_md": "- one\n- two",
        "notes_hash": notes_hash("- one\n- two"),"due_date": "2026-12-01",
        "due_time": "09:30:00", "stage": "on-review", "completed_from": "ci", "stage_entered_at": T1, "created_by": id(7), "completed_by": id(8), "completed_at": T1, "position": 2.5, "created_at": T0,
        "updated_at": T1, "deleted_at": T1, "labels": [label()], "comments": [comment()],
        "links": [link("pull_request", "merged")], "depends_on": [task_ref(12, &json!(null))],
        "blocks": [task_ref(13, &json!(T1))], "blocked": false,
    })
}

fn blocked_task() -> Value {
    let mut task = bare_task();
    task["depends_on"] = json!([task_ref(12, &json!(null))]);
    task["blocked"] = json!(true);
    task
}

fn tasks() -> Vec<(&'static str, Value)> {
    vec![
        ("task_bare", exact::<Task>(bare_task())),
        ("task_full", exact::<Task>(full_task())),
        ("task_blocked", exact::<Task>(blocked_task())),
        (
            "task_ref_open",
            exact::<TaskRef>(task_ref(12, &json!(null))),
        ),
        (
            "task_ref_completed",
            exact::<TaskRef>(task_ref(13, &json!(T1))),
        ),
        ("comment", exact::<Comment>(comment())),
        ("label", exact::<Label>(label())),
        ("task_link_issue", exact::<TaskLink>(link("issue", "open"))),
        ("task_link_manual", exact::<TaskLink>(link("issue", ""))),
        ("task_link_web", exact::<TaskLink>(web_link())),
        (
            "unknown_task_link",
            unknown::<TaskLink>(link("discussion", "draft")),
        ),
    ]
}

fn merged(base: &Value, extra: &Value) -> Value {
    let mut merged = base.clone();
    merged
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    merged
}

fn projects() -> Vec<(&'static str, Value)> {
    vec![
        ("project_git", exact::<Project>(project("git"))),
        ("project_dir", exact::<Project>(project("dir"))),
        ("project_inbox", exact::<Project>(project("inbox"))),
        (
            "project_shared_editor",
            exact::<Project>(merged(
                &project("git"),
                &json!({ "role": "editor", "shared": true }),
            )),
        ),
        (
            "unknown_project_kind",
            unknown::<Project>(project("folder")),
        ),
        (
            "project_summary",
            exact::<ProjectSummary>(merged(
                &project("git"),
                &json!({ "open_tasks": 4, "overdue_tasks": 1 }),
            )),
        ),
        (
            "label_summary",
            exact::<LabelSummary>(merged(&label(), &json!({ "open_tasks": 2 }))),
        ),
        (
            "search_hit",
            exact::<SearchHit>(merged(
                &bare_task(),
                &json!({ "snippet": "…write <b>it</b>…" }),
            )),
        ),
        (
            "search_hit_no_snippet",
            exact::<SearchHit>(merged(&bare_task(), &json!({ "snippet": null }))),
        ),
        (
            "task_count",
            exact::<TaskCount>(json!({ "total": 5, "by_project": { id(1): 3, id(5): 2 } })),
        ),
    ]
}

fn requests() -> Vec<(&'static str, Value)> {
    vec![
        (
            "new_task_minimal",
            exact::<NewTask>(json!({
                "project_id": id(1), "parent_id": null, "title": "t", "notes_md": "",
                "due_date": null, "due_time": null,
            })),
        ),
        (
            "new_task_full",
            exact::<NewTask>(json!({
                "id": id(20), "project_id": id(1), "parent_id": id(10), "title": "t",
                "notes_md": "n", "due_date": "2026-12-01", "due_time": "18:00:00",
                "stage": "planning", "labels": ["bug", "ui"],
            })),
        ),
        ("completion_now", exact::<Completion>(json!({}))),
        (
            "completion_at",
            exact::<Completion>(json!({ "completed_at": T1 })),
        ),
        (
            "add_comment",
            exact::<AddComment>(json!({
                "body_md": "b", "author": "a", "reply_to": "0190a8a0", "kind": "question",
                "options": ["yes", "no"],
            })),
        ),
        (
            "edit_comment",
            exact::<EditComment>(json!({ "body_md": "b" })),
        ),
        (
            "add_link",
            exact::<AddLink>(json!({
                "url": "https://x/1", "service": "forgejo", "new_remote": true, "name": "n"
            })),
        ),
        (
            "add_dependency",
            exact::<AddDependency>(json!({ "depends_on": "abcd12" })),
        ),
        (
            "reorder_after",
            exact::<ReorderRequest>(json!({ "after": id(10) })),
        ),
        (
            "reorder_before",
            exact::<ReorderRequest>(json!({ "before": id(10) })),
        ),
        (
            "create_project",
            exact::<CreateProject>(json!({ "id": id(1), "name": "new" })),
        ),
        (
            "rename_project",
            exact::<RenameProjectRequest>(json!({ "name": "new" })),
        ),
        (
            "update_label",
            exact::<UpdateLabel>(json!({ "name": "defect", "color": "123abc" })),
        ),
        (
            "update_label_name_only",
            exact::<UpdateLabel>(json!({ "name": "defect" })),
        ),
        (
            "stage_def",
            exact::<StageDef>(json!({
                "id": "in-progress", "name": "Doing", "color": "ffff00", "color_light": "af8700",
                "blink": true, "tone": "warning",
            })),
        ),
        (
            "stage_def_mixed_tone",
            exact::<StageDef>(json!({
                "id": "qa", "name": null, "color": "ffaf5f", "color_light": "af5f00",
                "blink": false, "tone": "orange",
            })),
        ),
        (
            "set_stages",
            exact::<SetStages>(json!({
                "stages": [
                    { "id": "open", "name": null, "color": "5fffff", "color_light": "008787", "blink": false },
                    { "id": "needs-input", "name": null, "color": "ff8787", "color_light": null, "blink": false },
                ],
                "moves": { "planning": "open", "ready": null },
            })),
        ),
    ]
}

fn patches() -> Vec<(&'static str, Value)> {
    vec![
        ("task_patch_empty", exact::<TaskPatch>(json!({}))),
        (
            "task_patch_fields",
            exact::<TaskPatch>(json!({
                "title": "t", "notes_md": "n", "if_notes_hash": notes_hash("old"), "continues_edit": true,
                "project_id": id(2), "add_labels": ["a"], "remove_labels": ["b"],
            })),
        ),
        (
            "task_patch_due_date_clear",
            exact::<TaskPatch>(json!({ "due_date": null })),
        ),
        (
            "task_patch_due_date_set",
            exact::<TaskPatch>(json!({ "due_date": "2026-12-01" })),
        ),
        (
            "task_patch_due_time_clear",
            exact::<TaskPatch>(json!({ "due_time": null })),
        ),
        (
            "task_patch_due_time_set",
            exact::<TaskPatch>(json!({ "due_time": "09:30:00" })),
        ),
        (
            "task_patch_stage_clear",
            exact::<TaskPatch>(json!({ "stage": null })),
        ),
        (
            "task_patch_stage_set",
            exact::<TaskPatch>(json!({ "stage": "needs-input" })),
        ),
        (
            "task_patch_parent_clear",
            exact::<TaskPatch>(json!({ "parent_id": null })),
        ),
        (
            "task_patch_parent_set",
            exact::<TaskPatch>(json!({ "parent_id": id(10) })),
        ),
    ]
}

fn history() -> Vec<(&'static str, Value)> {
    vec![
        (
            "completion_slot",
            exact::<CompletionSlot>(json!({ "start": T0, "count": 3 })),
        ),
        (
            "completion_history",
            exact::<CompletionHistory>(json!({ "slots": [{ "start": T0, "count": 1 }] })),
        ),
    ]
}

fn server() -> Vec<(&'static str, Value)> {
    vec![
        (
            "health",
            exact::<Health>(json!({ "status": "ok", "version": "0.1.0", "api_version": 4 })),
        ),
        (
            "error_body",
            exact::<ErrorBody>(json!({ "error": "e", "code": "c" })),
        ),
        (
            "error_body_full",
            exact::<ErrorBody>(json!({
                "error": "e", "code": "invalid", "entity": "task", "reference": "abcd",
                "reason": "title_too_long", "args": { "max": "230" },
            })),
        ),
        (
            "pairing",
            exact::<Pairing>(json!({ "code": "ABCD-EFGH", "expires_at": T1 })),
        ),
        (
            "create_pairing",
            exact::<CreatePairing>(json!({ "device_name": "phone" })),
        ),
        (
            "pair_request",
            exact::<PairRequest>(json!({ "code": "ABCD-EFGH" })),
        ),
        (
            "pair_request_invited",
            exact::<PairRequest>(json!({ "code": "ABCD-EFGH", "device_name": "Ana's phone" })),
        ),
        (
            "project_member",
            exact::<ProjectMember>(json!({
                "user_id": "0191a2b3-c4d5-7e6f-8a9b-0c1d2e3f4a5b",
                "name": "ana",
                "role": "editor",
                "added_at": T1,
                "pending": true
            })),
        ),
        (
            "project_invitation",
            exact::<ProjectInvitation>(json!({
                "project_id": "0191a2b3-c4d5-7e6f-8a9b-0c1d2e3f4a5c",
                "name": "app",
                "keys": ["forge/ana/app", "forge/ana/old"],
                "role": "editor",
                "invited_by": "ana",
                "invited_at": T1
            })),
        ),
        (
            "accept_invitation",
            exact::<AcceptInvitation>(json!({ "keys": ["forge/ana/app"] })),
        ),
        (
            "add_member",
            exact::<AddMember>(json!({
                "user_id": "0191a2b3-c4d5-7e6f-8a9b-0c1d2e3f4a5b",
                "role": "editor"
            })),
        ),
        (
            "create_invitation",
            exact::<CreateInvitation>(json!({ "name": "ana" })),
        ),
        (
            "user",
            exact::<User>(json!({
                "id": "0191a2b3-c4d5-7e6f-8a9b-0c1d2e3f4a5b",
                "name": "ana",
                "is_admin": false
            })),
        ),
        (
            "paired",
            exact::<Paired>(json!({ "token": "nudo_x", "device": "phone" })),
        ),
        (
            "device_used",
            exact::<Device>(json!({
                "id": id(30), "device_name": "phone", "created_at": T0, "last_used_at": T1,
                "current": true,
            })),
        ),
        (
            "device_unused",
            exact::<Device>(json!({
                "id": id(31), "device_name": "tablet", "created_at": T0, "last_used_at": null,
                "current": false,
            })),
        ),
    ]
}

/// The events, bare and in an envelope with the session that caused them.
fn events() -> Vec<(String, Value)> {
    let session = id(40);
    let bodies = [
        (
            "task_created",
            json!({ "type": "task_created", "task": full_task() }),
        ),
        (
            "task_updated",
            json!({ "type": "task_updated", "task": bare_task() }),
        ),
        (
            "task_deleted",
            json!({ "type": "task_deleted", "id": id(10), "project_id": id(1) }),
        ),
        (
            "project_updated",
            json!({ "type": "project_updated", "project": project("git") }),
        ),
        (
            "project_deleted",
            json!({ "type": "project_deleted", "id": id(1) }),
        ),
        (
            "labels_changed",
            json!({ "type": "labels_changed", "project_id": id(2) }),
        ),
        ("resync", json!({ "type": "resync" })),
    ];
    let mut out = Vec::new();
    for (name, body) in bodies {
        let enveloped = merged(&body, &json!({ "session_id": session, "cursor": "42.7" }));
        out.push((format!("event_{name}"), exact::<Event>(body.clone())));
        out.push((
            format!("event_envelope_{name}"),
            exact::<EventEnvelope>(enveloped),
        ));
        out.push((
            format!("event_envelope_{name}_no_session"),
            exact::<EventEnvelope>(body),
        ));
    }
    // A newer server's event: Rust has no variant for it and cannot read it.
    let mystery = json!({ "type": "mystery", "thing": { "id": id(1) } });
    out.push((
        "unknown_event".to_string(),
        entry("Event", mystery.clone(), true),
    ));
    let enveloped = merged(
        &mystery,
        &json!({ "session_id": session, "cursor": "42.7" }),
    );
    out.push((
        "unknown_event_envelope".to_string(),
        entry("EventEnvelope", enveloped, true),
    ));
    out
}

/// Every fixture by file name, without the extension.
pub fn all() -> BTreeMap<String, Value> {
    let mut all: BTreeMap<String, Value> = BTreeMap::new();
    let groups = [
        tasks(),
        projects(),
        requests(),
        patches(),
        history(),
        server(),
    ];
    for (name, fixture) in groups.into_iter().flatten() {
        all.insert(name.to_string(), fixture);
    }
    all.extend(events());
    all
}
