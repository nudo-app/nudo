use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The id of a task: a `UUIDv7`, written as the hyphenated lowercase text of the UUID on the
/// wire, in `--json` output and in the database. It is a different type from
/// [`ProjectId`], so one can't be passed where the other is expected:
///
/// ```
/// use nudo_core::model::TaskId;
///
/// fn takes_task(_: TaskId) {}
/// takes_task(TaskId::now_v7());
/// ```
///
/// ```compile_fail,E0308
/// use nudo_core::model::{ProjectId, TaskId};
///
/// fn takes_task(_: TaskId) {}
/// takes_task(ProjectId::now_v7());
/// ```
///
/// `Default` is the nil UUID, which names no task.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct TaskId(Uuid);

impl TaskId {
    /// A new id, ordered after the ones made before it.
    pub fn now_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// The id that is this UUID. Nothing checks that a task has it.
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Parses what [`Uuid::parse_str`] does: hyphenated or not, in either case.
impl FromStr for TaskId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(TaskId)
    }
}

/// The id of a project: a `UUIDv7`, written like a [`TaskId`], and a different type from it,
/// so one can't be passed where the other is expected:
///
/// ```
/// use nudo_core::model::ProjectId;
///
/// fn takes_project(_: ProjectId) {}
/// takes_project(ProjectId::now_v7());
/// ```
///
/// ```compile_fail,E0308
/// use nudo_core::model::{ProjectId, TaskId};
///
/// fn takes_project(_: ProjectId) {}
/// takes_project(TaskId::now_v7());
/// ```
///
/// `Default` is the nil UUID, which names no project.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct ProjectId(Uuid);

impl ProjectId {
    /// A new id, ordered after the ones made before it.
    pub fn now_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// The id that is this UUID. Nothing checks that a project has it.
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Parses what [`Uuid::parse_str`] does: hyphenated or not, in either case.
impl FromStr for ProjectId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(ProjectId)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectKind {
    Git,
    Dir,
    Inbox,
}

impl ProjectKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Git => "git",
            Self::Dir => "dir",
            Self::Inbox => "inbox",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "git" => Some(Self::Git),
            "dir" => Some(Self::Dir),
            "inbox" => Some(Self::Inbox),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub key: String,
    pub name: String,
    pub kind: ProjectKind,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
}

/// A project with its number of open tasks, for listings. `overdue_tasks` counts the open
/// ones due before the `today` the listing was asked for, and is 0 when none was given.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectSummary {
    #[serde(flatten)]
    pub project: Project,
    pub open_tasks: u64,
    #[serde(default)]
    pub overdue_tasks: u64,
}

/// A path of a project on one machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPath {
    pub project_id: ProjectId,
    pub path: String,
}

/// Result of initializing a directory as a project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InitOutcome {
    pub project: Project,
    /// Paths of other projects inside this one, which keep their own tasks. For a git repo,
    /// only directory projects: a repo inside a repo is a project on its own.
    pub nested_paths: Vec<String>,
    /// Nearest project around it, whose tasks stay there.
    #[serde(default)]
    pub parent: Option<Project>,
}

/// Length of the short IDs shown to users.
pub const SHORT_ID_LEN: usize = 6;

/// Shortest ID fragment accepted when looking a task up.
pub const MIN_ID_FRAGMENT_LEN: usize = 4;

/// Longest title a task can be given, in characters; details belong in the notes.
pub const MAX_TITLE_CHARS: usize = 230;

/// Longest name a project can be given, in characters.
pub const MAX_PROJECT_NAME_CHARS: usize = 180;

/// Short form of a task ID: its last characters. A `UUIDv7` starts with a timestamp and
/// ends with random bits, so the tail is what tells tasks apart.
pub fn short_id(id: &TaskId) -> String {
    let id = id.to_string();
    id[id.len() - SHORT_ID_LEN..].to_string()
}

/// Serializes with an extra `short_id` after `id`, so every client gets it without
/// computing it; deserializing ignores it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub parent_id: Option<TaskId>,
    pub title: String,
    pub notes_md: String,
    pub due_date: Option<NaiveDate>,
    pub completed_at: Option<DateTime<Utc>>,
    pub position: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Task {
    pub fn is_completed(&self) -> bool {
        self.completed_at.is_some()
    }

    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }
}

impl Serialize for Task {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        /// Wire form of `Task`: keep its fields in sync.
        #[derive(Serialize)]
        struct TaskWire<'a> {
            id: &'a TaskId,
            short_id: String,
            project_id: &'a ProjectId,
            parent_id: &'a Option<TaskId>,
            title: &'a str,
            notes_md: &'a str,
            due_date: &'a Option<NaiveDate>,
            completed_at: &'a Option<DateTime<Utc>>,
            position: f64,
            created_at: &'a DateTime<Utc>,
            updated_at: &'a DateTime<Utc>,
            deleted_at: &'a Option<DateTime<Utc>>,
        }
        TaskWire {
            id: &self.id,
            short_id: self.short_id(),
            project_id: &self.project_id,
            parent_id: &self.parent_id,
            title: &self.title,
            notes_md: &self.notes_md,
            due_date: &self.due_date,
            completed_at: &self.completed_at,
            position: self.position,
            created_at: &self.created_at,
            updated_at: &self.updated_at,
            deleted_at: &self.deleted_at,
        }
        .serialize(serializer)
    }
}

/// A search result: the task, plus an excerpt of its notes when the match is there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchHit {
    #[serde(flatten)]
    pub task: Task,
    /// A one-line excerpt of the notes with the matched words in `**bold**`, as in
    /// Markdown. The notes' own emphasis is removed, so `**` only ever marks a match.
    /// `None` when the notes don't match.
    #[serde(default)]
    pub snippet: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NewTask {
    pub project_id: ProjectId,
    pub parent_id: Option<TaskId>,
    pub title: String,
    #[serde(default)]
    pub notes_md: String,
    pub due_date: Option<NaiveDate>,
}

/// Partial update of a task. `None` leaves a field unchanged;
/// for `due_date`, `Some(None)` clears the date. A new `project_id` moves the task to the
/// end of that project, with its subtasks; a subtask cannot leave its parent's project.
/// A new `parent_id` moves the task to the end of that parent's subtasks, and
/// `Some(None)` moves it to the end of the top level; the parent must be a top-level
/// task of the same project, and a task with subtasks cannot become a subtask.
///
/// Unchanged fields are left out of the JSON: for `due_date` and `parent_id`, `null`
/// means "clear".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaskPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_md: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "double_option"
    )]
    pub due_date: Option<Option<NaiveDate>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<ProjectId>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "double_option"
    )]
    pub parent_id: Option<Option<TaskId>>,
}

/// Body of a completion. Without `completed_at`, the task is completed now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Completion {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusFilter {
    #[default]
    Open,
    Completed,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DueFilter {
    /// Due today.
    Today,
    /// Due before today.
    Overdue,
    /// Due after today.
    Upcoming,
    /// No due date.
    NoDate,
}

/// Listing filter. `today` comes from the client: "today" depends on its time zone,
/// not the server's.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskFilter {
    /// `None` means every project (global view).
    #[serde(default)]
    pub project_id: Option<ProjectId>,
    /// Only subtasks of this task.
    #[serde(default)]
    pub parent_id: Option<TaskId>,
    #[serde(default)]
    pub status: StatusFilter,
    #[serde(default)]
    pub due: Option<DueFilter>,
    #[serde(default)]
    pub today: Option<NaiveDate>,
    /// Leaves out tasks completed before this instant; open tasks are unaffected.
    #[serde(default)]
    pub completed_since: Option<DateTime<Utc>>,
    /// Leaves out tasks completed at or after this instant; open tasks are unaffected.
    #[serde(default)]
    pub completed_before: Option<DateTime<Utc>>,
    /// At most this many tasks. With `status=completed` the most recently completed come
    /// first, so a growing limit pages back in time.
    #[serde(default)]
    pub limit: Option<u64>,
}

/// How many tasks match a filter, in total and per project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskCount {
    pub total: u64,
    pub by_project: BTreeMap<ProjectId, u64>,
}

/// Serde for `Option<Option<T>>`: missing field → `None`, `null` → `Some(None)`.
#[expect(
    clippy::option_option,
    reason = "TaskPatch::due_date and TaskPatch::parent_id tell an absent field from null with Option<Option<T>>"
)]
mod double_option {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[expect(
        clippy::ref_option,
        reason = "serde's serialize_with passes the field by reference"
    )]
    pub fn serialize<T: Serialize, S: Serializer>(
        value: &Option<Option<T>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            None => serializer.serialize_none(),
            Some(inner) => inner.serialize(serializer),
        }
    }

    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Option<T>>, D::Error> {
        Option::<T>::deserialize(deserializer).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn at(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text).unwrap().to_utc()
    }

    #[test]
    fn ids_serialize_as_bare_uuid_strings() {
        let uuid = Uuid::now_v7();
        let task = TaskId::from_uuid(uuid);
        let json = serde_json::to_value(task).unwrap();
        assert_eq!(json, json!(uuid.to_string()));
        assert_eq!(serde_json::from_value::<TaskId>(json).unwrap(), task);

        let project = ProjectId::from_uuid(uuid);
        let json = serde_json::to_value(project).unwrap();
        assert_eq!(json, json!(uuid.to_string()));
        assert_eq!(serde_json::from_value::<ProjectId>(json).unwrap(), project);

        assert!(serde_json::from_value::<TaskId>(json!("junk")).is_err());
        assert!(serde_json::from_value::<ProjectId>(json!(7)).is_err());
    }

    #[test]
    fn ids_print_and_parse_like_uuids() {
        let uuid = Uuid::from_u128(0x0190_a8a0_0000_7000_8000_0000_0000_00ab);
        let text = "0190a8a0-0000-7000-8000-0000000000ab";
        let (task, project) = (TaskId::from_uuid(uuid), ProjectId::from_uuid(uuid));
        assert_eq!(task.to_string(), uuid.to_string());
        assert_eq!(project.to_string(), text);
        assert_eq!((task.as_uuid(), project.as_uuid()), (uuid, uuid));

        // What `Uuid::parse_str` accepts: hyphenated or simple, in either case.
        for written in [
            text,
            "0190a8a0000070008000000000000ab",
            "0190A8A0-0000-7000-8000-0000000000AB",
        ] {
            assert_eq!(
                written.parse::<TaskId>().ok(),
                Uuid::parse_str(written).ok().map(TaskId::from_uuid),
                "{written}"
            );
        }
        assert_eq!(text.parse::<TaskId>().unwrap(), task);
        assert_eq!(
            "0190A8A0-0000-7000-8000-0000000000AB"
                .parse::<ProjectId>()
                .unwrap(),
            project
        );
        for junk in [
            "",
            "0190a8a0",
            "not-a-uuid",
            "0190a8a0-0000-7000-8000-0000000000ag",
        ] {
            assert!(junk.parse::<TaskId>().is_err(), "{junk}");
            assert!(junk.parse::<ProjectId>().is_err(), "{junk}");
        }
        assert_eq!(TaskId::default().as_uuid(), Uuid::nil());
        assert_eq!(ProjectId::default().as_uuid(), Uuid::nil());
    }

    /// A task with fixed ids and times, as a client gets it.
    fn fixed_task() -> Task {
        Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
            parent_id: Some(TaskId::from_uuid(Uuid::from_u128(3))),
            title: "write tests".into(),
            notes_md: "the *notes*".into(),
            due_date: NaiveDate::from_ymd_opt(2026, 11, 9),
            completed_at: Some(at("2026-11-09T07:15:00Z")),
            position: 1.5,
            created_at: at("2026-11-08T10:00:00Z"),
            updated_at: at("2026-11-08T10:00:00.123456Z"),
            deleted_at: None,
        }
    }

    #[test]
    fn a_task_keeps_its_wire_form() {
        let task = fixed_task();
        let json = serde_json::to_value(&task).unwrap();
        assert_eq!(
            json,
            json!({
                "id": "00000000-0000-0000-0000-000000000001",
                "short_id": "000001",
                "project_id": "00000000-0000-0000-0000-000000000002",
                "parent_id": "00000000-0000-0000-0000-000000000003",
                "title": "write tests",
                "notes_md": "the *notes*",
                "due_date": "2026-11-09",
                "completed_at": "2026-11-09T07:15:00Z",
                "position": 1.5,
                "created_at": "2026-11-08T10:00:00Z",
                "updated_at": "2026-11-08T10:00:00.123456Z",
                "deleted_at": null,
            })
        );
        assert_eq!(serde_json::from_value::<Task>(json).unwrap(), task);

        let top = Task {
            parent_id: None,
            ..fixed_task()
        };
        let json = serde_json::to_value(&top).unwrap();
        assert_eq!(json["parent_id"], json!(null));
        assert_eq!(serde_json::from_value::<Task>(json).unwrap(), top);
    }

    #[test]
    fn task_counts_are_keyed_by_uuid_strings() {
        let count = TaskCount {
            total: 5,
            by_project: [
                (ProjectId::from_uuid(Uuid::from_u128(2)), 3),
                (ProjectId::from_uuid(Uuid::from_u128(1)), 2),
            ]
            .into(),
        };
        let json = serde_json::to_string(&count).unwrap();
        assert_eq!(
            json,
            r#"{"total":5,"by_project":{"00000000-0000-0000-0000-000000000001":2,"00000000-0000-0000-0000-000000000002":3}}"#
        );
        assert_eq!(serde_json::from_str::<TaskCount>(&json).unwrap(), count);
    }

    #[test]
    fn a_project_path_and_a_new_task_keep_their_wire_form() {
        let path = ProjectPath {
            project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
            path: "/src/nudo".into(),
        };
        let json = serde_json::to_value(&path).unwrap();
        assert_eq!(
            json,
            json!({ "project_id": "00000000-0000-0000-0000-000000000002", "path": "/src/nudo" })
        );
        assert_eq!(serde_json::from_value::<ProjectPath>(json).unwrap(), path);

        let new = NewTask {
            project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
            parent_id: Some(TaskId::from_uuid(Uuid::from_u128(3))),
            title: "t".into(),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&new).unwrap(),
            json!({
                "project_id": "00000000-0000-0000-0000-000000000002",
                "parent_id": "00000000-0000-0000-0000-000000000003",
                "title": "t",
                "notes_md": "",
                "due_date": null,
            })
        );
        let moved = TaskPatch {
            project_id: Some(ProjectId::from_uuid(Uuid::from_u128(2))),
            ..Default::default()
        };
        let json = serde_json::to_value(&moved).unwrap();
        assert_eq!(
            json,
            json!({ "project_id": "00000000-0000-0000-0000-000000000002" })
        );
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), moved);
    }

    #[test]
    fn a_summary_from_an_older_server_has_no_overdue_tasks() {
        let json = serde_json::json!({
            "id": ProjectId::now_v7(),
            "key": "k",
            "name": "n",
            "kind": "git",
            "created_at": Utc::now(),
            "updated_at": Utc::now(),
            "archived_at": null,
            "open_tasks": 3,
        });
        let summary: ProjectSummary = serde_json::from_value(json).unwrap();
        assert_eq!((summary.open_tasks, summary.overdue_tasks), (3, 0));
    }

    #[test]
    fn tasks_serialize_with_their_short_id() {
        let now = Utc::now();
        let task = Task {
            id: TaskId::now_v7(),
            project_id: ProjectId::now_v7(),
            parent_id: None,
            title: "write tests".into(),
            notes_md: String::new(),
            due_date: NaiveDate::from_ymd_opt(2026, 10, 21),
            completed_at: None,
            position: 1.0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        let json = serde_json::to_value(&task).unwrap();
        let short = json["short_id"].as_str().unwrap();
        assert_eq!(short, short_id(&task.id));
        assert_eq!(short.len(), SHORT_ID_LEN);
        assert!(task.id.to_string().ends_with(short));
        assert_eq!(serde_json::from_value::<Task>(json).unwrap(), task);
    }

    #[test]
    fn task_patch_only_sends_what_changes() {
        let rename = TaskPatch {
            title: Some("new".into()),
            ..Default::default()
        };
        let json = serde_json::to_value(&rename).unwrap();
        assert_eq!(json, serde_json::json!({ "title": "new" }));
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), rename);

        let clear = TaskPatch {
            due_date: Some(None),
            ..Default::default()
        };
        let json = serde_json::to_value(&clear).unwrap();
        assert_eq!(json, serde_json::json!({ "due_date": null }));
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), clear);

        let set = TaskPatch {
            due_date: Some(NaiveDate::from_ymd_opt(2026, 10, 21)),
            ..Default::default()
        };
        let json = serde_json::to_value(&set).unwrap();
        assert_eq!(json, serde_json::json!({ "due_date": "2026-10-21" }));
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), set);
    }

    #[test]
    fn task_patch_tells_a_missing_parent_from_the_top_level() {
        let top = TaskPatch {
            parent_id: Some(None),
            ..Default::default()
        };
        let json = serde_json::to_value(&top).unwrap();
        assert_eq!(json, serde_json::json!({ "parent_id": null }));
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), top);

        let under = TaskPatch {
            parent_id: Some(Some(TaskId::from_uuid(Uuid::from_u128(3)))),
            ..Default::default()
        };
        let json = serde_json::to_value(&under).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "parent_id": "00000000-0000-0000-0000-000000000003" })
        );
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), under);

        let rename = serde_json::from_value::<TaskPatch>(serde_json::json!({ "title": "t" }));
        assert_eq!(rename.unwrap().parent_id, None);
    }
}
