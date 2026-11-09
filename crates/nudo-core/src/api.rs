//! Types that exist only because of the HTTP API, shared by nudod and its clients. Tasks,
//! projects and backups keep their own types in [`crate::model`] and [`crate::backup`].

use std::path::PathBuf;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::{Project, Task};
use crate::project::ProjectIdentity;

/// Request header that nudo clients send on every request, with a value such as
/// `nudo/0.1.0+4485354`. A nudod without a token refuses writes that lack it (403
/// `cross_site`): a web page can only add a custom header to a cross-site request after a
/// CORS preflight, and nudod answers no preflight, so a page cannot write to it. Any
/// value is accepted. Lowercase, as `HeaderName` wants it; header names are
/// case-insensitive on the wire.
pub const CLIENT_HEADER: &str = "nudo-client";

/// Answer of `GET /health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    pub status: String,
    pub version: String,
}

/// Body of every error response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    /// For people.
    pub error: String,
    /// For programs: it doesn't change when the wording does.
    pub code: String,
}

/// Body of `POST /projects/resolve` and `POST /projects/init`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolveRequest {
    #[serde(flatten)]
    pub identity: ProjectIdentity,
    pub machine: String,
    /// `false` leaves a git repo with no project as 404 `no_project` instead of creating one.
    #[serde(default = "default_create")]
    pub create: bool,
}

fn default_create() -> bool {
    true
}

/// Body of `POST /projects/{id}/paths`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkPathRequest {
    pub machine: String,
    pub path: PathBuf,
}

/// Body of `POST /projects/{id}/move`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveProjectRequest {
    pub machine: String,
    pub from: PathBuf,
    pub to: PathBuf,
}

/// Body of `PATCH /projects/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameProjectRequest {
    pub name: String,
}

/// Where to put a task relative to one of its siblings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    After(Uuid),
    Before(Uuid),
}

/// Body of `POST /tasks/{task}/reorder`: the sibling to sit next to. Exactly one of the two
/// must be set.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReorderRequest {
    /// Place the task right after this sibling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Uuid>,
    /// Place the task right before this sibling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Uuid>,
}

impl ReorderRequest {
    pub fn after(id: Uuid) -> Self {
        Self {
            after: Some(id),
            before: None,
        }
    }

    pub fn before(id: Uuid) -> Self {
        Self {
            after: None,
            before: Some(id),
        }
    }

    /// The placement asked for, or an error unless exactly one neighbour is set.
    pub fn anchor(&self) -> crate::Result<Anchor> {
        match (self.after, self.before) {
            (Some(id), None) => Ok(Anchor::After(id)),
            (None, Some(id)) => Ok(Anchor::Before(id)),
            _ => Err(crate::Error::Invalid(
                "give exactly one of 'after' and 'before'".into(),
            )),
        }
    }
}

/// Query of `GET /projects`: the client's "today", for the overdue counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectsQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub today: Option<NaiveDate>,
}

/// Query of `GET /projects/paths`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPathsQuery {
    pub machine: String,
}

/// Query of `GET /search`, next to a [`TaskFilter`](crate::model::TaskFilter).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

/// A change pushed to `/events` subscribers so clients can refresh live.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    TaskCreated {
        task: Task,
    },
    TaskUpdated {
        task: Task,
    },
    TaskDeleted {
        id: Uuid,
        project_id: Uuid,
    },
    ProjectUpdated {
        project: Project,
    },
    ProjectDeleted {
        id: Uuid,
    },
    /// The subscriber fell behind and missed events: it should reload everything.
    Resync,
}

impl Event {
    /// The SSE event name, which is also the `type` in the JSON.
    pub fn name(&self) -> &'static str {
        match self {
            Event::TaskCreated { .. } => "task_created",
            Event::TaskUpdated { .. } => "task_updated",
            Event::TaskDeleted { .. } => "task_deleted",
            Event::ProjectUpdated { .. } => "project_updated",
            Event::ProjectDeleted { .. } => "project_deleted",
            Event::Resync => "resync",
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use serde_json::json;

    use super::*;
    use crate::model::ProjectKind;

    fn task() -> Task {
        Task {
            id: Uuid::now_v7(),
            project_id: Uuid::now_v7(),
            parent_id: None,
            title: "a task".into(),
            notes_md: String::new(),
            due_date: None,
            completed_at: None,
            position: 1.5,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        }
    }

    fn project() -> Project {
        Project {
            id: Uuid::now_v7(),
            key: "/tmp/a".into(),
            name: "a".into(),
            kind: ProjectKind::Dir,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            archived_at: None,
        }
    }

    #[test]
    fn events_round_trip_with_their_name_as_type() {
        let events = [
            Event::TaskCreated { task: task() },
            Event::TaskUpdated { task: task() },
            Event::TaskDeleted {
                id: Uuid::now_v7(),
                project_id: Uuid::now_v7(),
            },
            Event::ProjectUpdated { project: project() },
            Event::ProjectDeleted { id: Uuid::now_v7() },
            Event::Resync,
        ];
        for event in events {
            let json = serde_json::to_value(&event).unwrap();
            assert_eq!(json["type"], event.name());
            assert_eq!(serde_json::from_value::<Event>(json).unwrap(), event);
        }
    }

    #[test]
    fn resolve_request_is_flat_and_creates_by_default() {
        let wire = json!({
            "key": "/tmp/a",
            "name": "a",
            "kind": "dir",
            "root": "/tmp/a",
            "machine": "laptop",
        });
        let request: ResolveRequest = serde_json::from_value(wire.clone()).unwrap();
        assert!(request.create);
        assert_eq!(request.identity.root, PathBuf::from("/tmp/a"));

        let mut expected = wire;
        expected["create"] = json!(true);
        assert_eq!(serde_json::to_value(&request).unwrap(), expected);
    }
}
