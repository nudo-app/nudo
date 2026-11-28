//! The task at the other end of a dependency (ADR 0059).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{ProjectId, TaskId, short_id};

/// A live task that another task depends on, or that depends on it: enough to show it as a
/// link and to tell whether it is still open. Serializes with an extra `short_id` after
/// `id`, as [`super::Task`] does; deserializing ignores it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TaskRef {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub title: String,
    #[serde(default)]
    pub completed_at: Option<DateTime<Utc>>,
}

impl TaskRef {
    pub fn is_completed(&self) -> bool {
        self.completed_at.is_some()
    }

    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }
}

/// Wire form of `TaskRef`: keep its fields in sync.
#[derive(Serialize)]
#[cfg_attr(
    feature = "json-schema",
    derive(schemars::JsonSchema),
    schemars(rename = "TaskRef")
)]
struct TaskRefWire<'a> {
    id: &'a TaskId,
    short_id: String,
    project_id: &'a ProjectId,
    title: &'a str,
    completed_at: &'a Option<DateTime<Utc>>,
}

impl Serialize for TaskRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        TaskRefWire {
            id: &self.id,
            short_id: self.short_id(),
            project_id: &self.project_id,
            title: &self.title,
            completed_at: &self.completed_at,
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "json-schema")]
crate::schema::delegate_json_schema!(TaskRef => TaskRefWire<'static>);

/// What [`crate::store::Store::add_dependency`] did: whether the dependency is new (`false`
/// when the task already had it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyAdded {
    pub created: bool,
}
