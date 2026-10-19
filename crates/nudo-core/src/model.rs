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

/// A project with its number of open tasks, for listings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectSummary {
    #[serde(flatten)]
    pub project: Project,
    pub open_tasks: u64,
}

/// Result of initializing a directory as a project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InitOutcome {
    pub project: Project,
    /// Paths of existing projects inside the new one (they keep their own tasks).
    pub nested_paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
/// for `due_date`, `Some(None)` clears the date.
///
/// Unchanged fields are left out of the JSON: for `due_date`, `null` means "clear".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaskPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_md: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "double_option")]
    pub due_date: Option<Option<NaiveDate>>,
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
    pub project_id: Option<Uuid>,
    #[serde(default)]
    pub status: StatusFilter,
    pub due: Option<DueFilter>,
    pub today: Option<NaiveDate>,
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
    }
}
