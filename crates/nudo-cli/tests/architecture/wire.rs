//! New wire fields carry `#[serde(default)]` (AGENTS.md): what an older client or server
//! sends must keep deserializing.

use std::collections::BTreeSet;

use nudo_core::api::{
    AcceptInvitation, AddComment, AddDependency, AddLink, AddMember, CompletionHistory,
    CompletionSlot, CompletionsQuery, CreateInvitation, CreatePairing, CreateProject, Device,
    EditComment, ErrorBody, Event, EventEnvelope, Health, LabelsQuery, LinkPathRequest, LinkQuery,
    MoveProjectRequest, PairRequest, Paired, Pairing, ProjectInvitation, ProjectMember,
    ProjectPathsQuery, ProjectsQuery, RekeyProjectRequest, RenameProjectRequest, ReorderRequest,
    ResolveRequest, SearchQuery, SetStages, UpdateLabel, User,
};
use nudo_core::backup::{BackupStatus, Snapshot};
use nudo_core::model::{
    Comment, Completion, InitOutcome, Label, LabelSummary, NewTask, NotesVersion, Project,
    ProjectPath, ProjectSummary, SearchHit, StageDef, Task, TaskCount, TaskFilter, TaskLink,
    TaskPatch, TaskRef,
};
use nudo_core::project::ProjectIdentity;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::scan::{code_lines, identifiers};
use crate::{assert_no_violations, read};

/// The files that hold the wire types (AGENTS.md).
const WIRE_FILES: &[&str] = &[
    "crates/nudo-core/src/api.rs",
    "crates/nudo-core/src/model.rs",
    "crates/nudo-core/src/model/comment.rs",
    "crates/nudo-core/src/model/dependencies.rs",
    "crates/nudo-core/src/model/ids.rs",
    "crates/nudo-core/src/model/link_kind.rs",
    "crates/nudo-core/src/model/notes.rs",
    "crates/nudo-core/src/model/stage.rs",
    "crates/nudo-core/src/backup.rs",
    "crates/nudo-core/src/project.rs",
];

/// Wire types with no fields to default: unit enums, and newtypes such as an ID.
const FIELDLESS: &[&str] = &[
    "ProjectKind",
    "Role",
    "StatusFilter",
    "DueFilter",
    "TaskId",
    "ProjectId",
    "LabelId",
    "CommentId",
    "LinkId",
    "LinkKind",
    "LinkState",
    "CommentKind",
    "StageTone",
];

/// A frozen payload of a wire type, and whether it still deserializes.
struct Payload {
    type_name: &'static str,
    text: String,
    result: Result<(), String>,
}

fn short_type_name<T>() -> &'static str {
    let name = std::any::type_name::<T>();
    name.rsplit("::").next().unwrap_or(name)
}

/// A JSON body or event.
fn from_json<T: DeserializeOwned>(payload: Value) -> Payload {
    Payload {
        type_name: short_type_name::<T>(),
        text: payload.to_string(),
        result: serde_json::from_value::<T>(payload)
            .map(drop)
            .map_err(|e| e.to_string()),
    }
}

/// A query string, decoded as axum's `Query` does.
fn from_query<T: DeserializeOwned>(payload: &str) -> Payload {
    Payload {
        type_name: short_type_name::<T>(),
        text: format!("?{payload}"),
        result: serde_urlencoded::from_str::<T>(payload)
            .map(drop)
            .map_err(|e| e.to_string()),
    }
}

/// `base` with the fields of `extra` added.
fn merged(base: &Value, extra: &Value) -> Value {
    let mut merged = base.clone();
    let fields = merged.as_object_mut().unwrap();
    fields.extend(extra.as_object().unwrap().clone());
    merged
}

/// What an older client or server sends for each wire type: only the fields that had no
/// default when this test was written. Never add a field here; a field added to a type
/// later needs `#[serde(default)]` so that these payloads keep deserializing. A new type
/// gets its payload with its fields that have no default.
fn minimal_payloads() -> Vec<Payload> {
    let id = "0190a8a0-0000-7000-8000-000000000001";
    let time = "2026-11-09T00:00:00Z";
    let project = json!({
        "id": id, "key": "k", "name": "n", "kind": "dir", "created_at": time, "updated_at": time,
    });
    let task = json!({
        "id": id, "project_id": id, "title": "t", "notes_md": "", "position": 1.0,
        "created_at": time, "updated_at": time,
    });
    let identity = json!({ "key": "k", "name": "n", "kind": "dir", "root": "/r" });
    let label = json!({ "id": id, "project_id": id, "name": "n", "color": "d93f0b" });
    vec![
        // api
        // A server older than the API level has no `api_version`.
        from_json::<Health>(json!({ "status": "ok", "version": "0" })),
        from_json::<ErrorBody>(json!({ "error": "e", "code": "c" })),
        from_json::<ResolveRequest>(merged(&identity, &json!({ "machine": "m" }))),
        from_json::<LinkPathRequest>(json!({ "machine": "m", "path": "/p" })),
        from_json::<MoveProjectRequest>(json!({ "machine": "m", "from": "/a", "to": "/b" })),
        from_json::<RekeyProjectRequest>(merged(&identity, &json!({ "machine": "m" }))),
        from_json::<CreateProject>(json!({ "id": id, "name": "n" })),
        from_json::<RenameProjectRequest>(json!({ "name": "n" })),
        from_json::<SetStages>(json!({ "stages": [] })),
        from_json::<UpdateLabel>(json!({})),
        from_json::<ReorderRequest>(json!({})),
        from_query::<ProjectsQuery>(""),
        from_query::<ProjectPathsQuery>("machine=m"),
        from_query::<CompletionsQuery>(""),
        from_json::<CompletionHistory>(json!({})),
        from_json::<CompletionSlot>(json!({ "start": time })),
        from_query::<SearchQuery>("q=x"),
        from_query::<LabelsQuery>(&format!("project={id}")),
        from_json::<AddComment>(json!({})),
        from_json::<EditComment>(json!({})),
        from_json::<AddLink>(json!({})),
        from_json::<TaskLink>(json!({
            "id": id, "source": "github:github.com/o/r", "kind": "issue", "remote_id": "1",
            "url": "https://github.com/o/r/issues/1", "title": "", "state": "unknown"
        })),
        from_json::<AddDependency>(json!({})),
        from_json::<CreatePairing>(json!({ "device_name": "phone" })),
        from_json::<Pairing>(json!({ "code": "ABCD-EFGH", "expires_at": time })),
        from_json::<PairRequest>(json!({ "code": "ABCD-EFGH" })),
        from_json::<CreateInvitation>(json!({ "name": "ana" })),
        from_json::<User>(json!({ "id": id, "name": "ana" })),
        from_json::<AddMember>(json!({ "user_id": id })),
        from_json::<ProjectMember>(
            json!({ "user_id": id, "name": "ana", "role": "editor", "added_at": time }),
        ),
        from_json::<ProjectInvitation>(json!({
            "project_id": id, "name": "app", "role": "editor", "invited_by": "ana",
            "invited_at": time,
        })),
        from_json::<AcceptInvitation>(json!({})),
        from_json::<Paired>(json!({ "token": "nudo_x", "device": "phone" })),
        from_json::<Device>(json!({ "id": id, "device_name": "phone", "created_at": time })),
        from_query::<LinkQuery>("url=https%3A%2F%2Fgithub.com%2Fo%2Fr%2Fissues%2F1"),
        from_json::<Event>(json!({ "type": "task_created", "task": task })),
        from_json::<Event>(json!({ "type": "task_updated", "task": task })),
        from_json::<Event>(json!({ "type": "task_deleted", "id": id, "project_id": id })),
        from_json::<Event>(json!({ "type": "project_updated", "project": project })),
        from_json::<Event>(json!({ "type": "project_deleted", "id": id })),
        from_json::<Event>(json!({ "type": "resync" })),
        from_json::<EventEnvelope>(json!({ "type": "task_created", "task": task })),
        from_json::<EventEnvelope>(json!({ "type": "task_updated", "task": task })),
        from_json::<EventEnvelope>(json!({ "type": "task_deleted", "id": id, "project_id": id })),
        from_json::<EventEnvelope>(json!({ "type": "project_updated", "project": project })),
        from_json::<EventEnvelope>(json!({ "type": "project_deleted", "id": id })),
        from_json::<EventEnvelope>(json!({ "type": "resync" })),
        // model
        from_json::<Project>(project.clone()),
        from_json::<ProjectSummary>(merged(&project, &json!({ "open_tasks": 0 }))),
        from_json::<StageDef>(json!({ "id": "open", "color": "5fffff" })),
        from_json::<ProjectPath>(json!({ "project_id": id, "path": "/p" })),
        from_json::<InitOutcome>(json!({ "project": project, "nested_paths": [] })),
        from_json::<Task>(task.clone()),
        from_json::<SearchHit>(task),
        from_json::<NewTask>(json!({ "project_id": id, "title": "t" })),
        from_json::<TaskPatch>(json!({})),
        from_json::<Completion>(json!({})),
        from_query::<TaskFilter>(""),
        from_json::<TaskCount>(json!({ "total": 0, "by_project": {} })),
        from_json::<Label>(label.clone()),
        from_json::<LabelSummary>(merged(&label, &json!({ "open_tasks": 0 }))),
        from_json::<Comment>(json!({
            "id": id, "task_id": id, "body_md": "c", "created_at": time,
        })),
        from_json::<TaskLink>(json!({
            "id": id, "source": "github:github.com/o/r", "kind": "issue", "remote_id": "1",
            "url": "https://github.com/o/r/issues/1", "title": "", "state": "",
        })),
        from_json::<TaskRef>(json!({ "id": id, "project_id": id, "title": "t" })),
        from_json::<NotesVersion>(json!({ "seq": 1, "notes_md": "n", "replaced_at": time })),
        // backup
        from_json::<Snapshot>(json!({ "path": "/s", "taken_at": time, "size": 0 })),
        from_json::<BackupStatus>(json!({
            "enabled": false, "keep": 0, "days": 0, "delay_secs": 0, "count": 0, "pending": false,
        })),
        // project
        from_json::<ProjectIdentity>(identity),
    ]
}

#[test]
fn wire_types_accept_their_minimal_payloads() {
    let violations: Vec<String> = minimal_payloads()
        .into_iter()
        .filter_map(|p| {
            let error = p.result.err()?;
            Some(format!(
                "{} no longer deserializes what an older client or server sends, {}: {error}. \
                 Give the new field #[serde(default)]",
                p.type_name, p.text
            ))
        })
        .collect();
    assert_no_violations("wire types that broke old payloads", &violations);
}

/// The `pub` types in `src` that derive `Deserialize`, outside `#[cfg(test)]` modules.
fn deserialize_types(src: &str) -> Vec<String> {
    let mut types = Vec::new();
    // The attributes above the current line, joined, and how many of their `[` are open.
    let mut attributes = String::new();
    let mut open = 0_usize;
    for (_, line) in code_lines(src) {
        let line = line.trim();
        if open > 0 || line.starts_with("#[") {
            attributes.push_str(line);
            open = (open + line.matches('[').count()).saturating_sub(line.matches(']').count());
            continue;
        }
        // `pub struct $name` inside a macro is a template: the `uuid_id!` calls name the types.
        if let Some(name) =
            pub_type_name(line).filter(|_| derives_deserialize(&attributes) && !line.contains('$'))
        {
            types.push(name.to_string());
        }
        if let Some(name) = uuid_id_name(line) {
            types.push(name.to_string());
        }
        attributes.clear();
    }
    types
}

/// The id type that a `uuid_id!` call defines, from its `Name, "word"` line (`model/ids.rs`).
/// Every id derives `Deserialize` there.
fn uuid_id_name(line: &str) -> Option<&str> {
    let (name, word) = line.split_once(", ")?;
    let is_word = word.starts_with('"') && word.ends_with('"');
    (is_word && name.chars().all(|c| c.is_ascii_alphanumeric())).then_some(name)
}

/// The name of the `pub struct` or `pub enum` that `line` declares.
fn pub_type_name(line: &str) -> Option<&str> {
    let item = line.strip_prefix("pub ")?;
    let rest = item
        .strip_prefix("struct ")
        .or_else(|| item.strip_prefix("enum "))?;
    identifiers(rest).next()
}

fn derives_deserialize(attributes: &str) -> bool {
    let mut derives = attributes
        .split("#[")
        .filter(|attribute| attribute.starts_with("derive("));
    derives.any(|derive| identifiers(derive).any(|id| id == "Deserialize"))
}

/// Wire types without a payload, and payloads of types that are not wire types any more.
fn coverage_violations(scanned: &BTreeSet<String>, covered: &BTreeSet<&str>) -> Vec<String> {
    let uncovered = scanned
        .iter()
        .filter(|name| !covered.contains(name.as_str()));
    let stale = covered.iter().filter(|&&name| !scanned.contains(name));
    let mut violations: Vec<String> = uncovered
        .map(|name| {
            format!(
                "{name} derives Deserialize but has no minimal payload: add one to \
                 minimal_payloads with its fields that have no default, or add it to \
                 FIELDLESS if it is a unit enum or a newtype"
            )
        })
        .collect();
    violations.extend(stale.map(|name| {
        format!(
            "{name} has a minimal payload but is not a wire type in WIRE_FILES any more: \
             remove it"
        )
    }));
    violations
}

#[test]
fn every_wire_type_has_a_minimal_payload() {
    let scanned: BTreeSet<String> = WIRE_FILES
        .iter()
        .flat_map(|&path| {
            let src = read(path).unwrap_or_else(|| panic!("{path} is gone: update WIRE_FILES"));
            deserialize_types(&src)
        })
        .collect();
    let covered: BTreeSet<&str> = minimal_payloads()
        .iter()
        .map(|p| p.type_name)
        .chain(FIELDLESS.iter().copied())
        .collect();
    assert_no_violations(
        "wire types without a minimal payload",
        &coverage_violations(&scanned, &covered),
    );
}

#[test]
fn coverage_catches_missing_and_stale_payloads() {
    let scanned: BTreeSet<String> = ["Kept", "New"].map(String::from).into();
    let covered: BTreeSet<&str> = ["Kept", "Removed"].into();
    let violations = coverage_violations(&scanned, &covered);
    assert_eq!(violations.len(), 2, "{violations:#?}");
    assert!(violations[0].starts_with("New derives Deserialize"));
    assert!(violations[1].starts_with("Removed has a minimal payload"));
}

#[test]
fn deserialize_scan_reads_derives_across_lines_and_skips_tests() {
    let src = "\
#[derive(Debug, Deserialize)]
#[serde(rename_all = \"lowercase\")]
pub enum One {
    A,
}

/// Docs.
#[derive(
    Debug,
    serde::Deserialize,
)]
#[serde(
    tag = \"type\",
)]
pub struct Two {
    pub x: u8,
}

#[derive(Serialize)]
pub struct SerializeOnly;

#[derive(Deserialize)]
struct Private;

#[derive(Deserialize)]
pub(crate) struct CrateOnly;

#[derive(Deserialize)]
fn not_a_type() {}
pub struct AfterAFunction;

#[cfg(test)]
mod tests {
    #[derive(Deserialize)]
    pub struct InTests;
}
";
    assert_eq!(deserialize_types(src), ["One", "Two"]);
}
