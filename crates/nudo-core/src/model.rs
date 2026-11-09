use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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
            ProjectKind::Git => "git",
            ProjectKind::Dir => "dir",
            ProjectKind::Inbox => "inbox",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "git" => Some(ProjectKind::Git),
            "dir" => Some(ProjectKind::Dir),
            "inbox" => Some(ProjectKind::Inbox),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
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
    pub project_id: Uuid,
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

/// Short form of a task ID: its last characters. A UUIDv7 starts with a timestamp and
/// ends with random bits, so the tail is what tells tasks apart.
pub fn short_id(id: &Uuid) -> String {
    let id = id.to_string();
    id[id.len() - SHORT_ID_LEN..].to_string()
}

/// Serializes with an extra `short_id` after `id`, so every client gets it without
/// computing it; deserializing ignores it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub project_id: Uuid,
    pub parent_id: Option<Uuid>,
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
            id: &'a Uuid,
            short_id: String,
            project_id: &'a Uuid,
            parent_id: &'a Option<Uuid>,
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
    pub project_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub title: String,
    #[serde(default)]
    pub notes_md: String,
    pub due_date: Option<NaiveDate>,
}

/// Partial update of a task. `None` leaves a field unchanged;
/// for `due_date`, `Some(None)` clears the date. A new `project_id` moves the task to the
/// end of that project, with its subtasks; a subtask cannot leave its parent's project.
///
/// Unchanged fields are left out of the JSON: for `due_date`, `null` means "clear".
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
    pub project_id: Option<Uuid>,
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
    pub project_id: Option<Uuid>,
    /// Only subtasks of this task.
    #[serde(default)]
    pub parent_id: Option<Uuid>,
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
    pub by_project: BTreeMap<Uuid, u64>,
}

/// Serde for `Option<Option<T>>`: missing field → `None`, `null` → `Some(None)`.
mod double_option {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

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
    use super::*;

    #[test]
    fn a_summary_from_an_older_server_has_no_overdue_tasks() {
        let json = serde_json::json!({
            "id": Uuid::now_v7(),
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
            id: Uuid::now_v7(),
            project_id: Uuid::now_v7(),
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
}
