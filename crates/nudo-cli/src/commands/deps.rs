//! `nudo dep add|rm`: what a task waits for (ADR 0059). Both name the tasks as the user
//! typed them, and the server resolves them; `--json` prints the task that waits for
//! `add`, and the pair of full IDs for `rm`.

use nudo_core::api::API_VERSION_DEPENDENCIES;
use nudo_core::model::{Task, TaskId};
use serde::Serialize;

use super::Ctx;
use crate::cli::{DepAction, DepArgs};
use crate::error::{Error, Result};
use crate::output::deps;
use crate::output::{JsonLayout, JsonOutput};

/// `nudo dep add`: the task that waits, as `--json` prints any task, plus whether the
/// dependency is new.
#[derive(Serialize)]
pub(crate) struct DependencyAdded<'a> {
    #[serde(flatten)]
    pub(crate) task: &'a Task,
    pub(crate) created: bool,
}

impl JsonOutput for DependencyAdded<'_> {}

/// `nudo dep rm`: the task that stopped waiting and the one it no longer waits for.
#[derive(Serialize)]
pub(crate) struct DependencyRemoved {
    pub(crate) task: TaskId,
    pub(crate) depends_on: TaskId,
}

impl JsonOutput for DependencyRemoved {
    const LAYOUT: JsonLayout = JsonLayout::PrettySorted;
}

impl Ctx<'_> {
    pub(crate) fn dep(&self, args: &DepArgs) -> Result<()> {
        // A server without dependencies would answer 404, which looks like a task that
        // does not exist.
        self.client.require_api_version(API_VERSION_DEPENDENCIES)?;
        match &args.action {
            DepAction::Add { task, depends_on } => self.dep_add(task, depends_on),
            DepAction::Rm { task, depends_on } => self.dep_rm(task, depends_on),
        }
    }

    fn dep_add(&self, task: &str, depends_on: &str) -> Result<()> {
        // Asked for first, for their titles, and so that a task is never its own dependency.
        let (waiting, awaited) = self.dep_pair(task, depends_on)?;
        // Known from the task asked for first; a race with another client only changes
        // the text, not the data.
        let created = !waiting.depends_on.iter().any(|d| d.id == awaited.id);
        let updated = self
            .client
            .add_dependency(&waiting.id.to_string(), &awaited.id.to_string())
            .map_err(|err| dep_error(err, &waiting, &awaited))?;
        let added = DependencyAdded {
            task: &updated,
            created,
        };
        self.confirmed(&added, || {
            deps::dependency_added(&waiting, &awaited, created, &self.style)
        })
    }

    fn dep_rm(&self, task: &str, depends_on: &str) -> Result<()> {
        let (waiting, awaited) = self.dep_pair(task, depends_on)?;
        self.client
            .remove_dependency(&waiting.id.to_string(), &awaited.id.to_string())
            .map_err(|err| dep_error(err, &waiting, &awaited))?;
        let removed = DependencyRemoved {
            task: waiting.id,
            depends_on: awaited.id,
        };
        self.confirmed(&removed, || {
            deps::dependency_removed(&waiting, &awaited, &self.style)
        })
    }

    fn dep_pair(&self, task: &str, depends_on: &str) -> Result<(Task, Task)> {
        let waiting = self.client.task(task)?;
        let awaited = self.client.task(depends_on)?;
        if waiting.id == awaited.id {
            return Err(Error::Refused {
                code: "invalid",
                message: deps::depends_on_itself(&waiting),
            });
        }
        Ok((waiting, awaited))
    }
}

/// `err`, in the user's language when it is a cycle or a dependency that does not exist:
/// the server's text is English and names full IDs.
fn dep_error(err: Error, waiting: &Task, awaited: &Task) -> Error {
    match err.code() {
        "dependency_cycle" => Error::Refused {
            code: "dependency_cycle",
            message: deps::dependency_cycle(waiting, awaited),
        },
        "not_found" if err.subject().is_some_and(|s| s.entity == "dependency") => Error::Refused {
            code: "not_found",
            message: deps::dependency_missing(waiting, awaited),
        },
        _ => err,
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::ProjectId;
    use uuid::Uuid;

    use super::*;

    fn task(n: u128) -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::from_uuid(Uuid::from_u128(n)),
            project_id: ProjectId::from_uuid(Uuid::nil()),
            parent_id: None,
            title: format!("task {n}"),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    #[test]
    fn dep_errors_are_told_in_the_catalog_and_others_pass() {
        let api = |code: &str, entity: Option<&str>| Error::Api {
            code: code.into(),
            message: "server text".into(),
            subject: entity.map(|entity| crate::error::Subject {
                entity: entity.into(),
                reference: "full-uuid -> other-uuid".into(),
            }),
            reason: None,
        };
        let err = dep_error(api("dependency_cycle", None), &task(1), &task(2));
        assert_eq!(err.code(), "dependency_cycle");
        assert!(!err.to_string().contains("server text"), "{err}");
        let missing = dep_error(api("not_found", Some("dependency")), &task(1), &task(2));
        assert_eq!(missing.code(), "not_found");
        let text = missing.to_string();
        assert!(text.contains(&task(1).short_id()), "{text}");
        assert!(!text.contains("full-uuid"), "{text}");
        let other = dep_error(api("not_found", Some("task")), &task(1), &task(2));
        assert_eq!(other.to_string(), "server text");
    }
}
