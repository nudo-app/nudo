//! `nudo dep add|rm`: what a task waits for (ADR 0059). Both name the tasks as the user
//! typed them, and the server resolves them; `--json` prints the task that waits for
//! `add`, and the pair of full IDs for `rm`.

use nudo_core::api::API_VERSION_DEPENDENCIES;
use nudo_core::model::{Task, TaskId};
use serde::Serialize;

use super::Ctx;
use crate::cli::{DepAction, DepArgs};
use crate::error::{Error, Result};
use crate::output::{JsonLayout, JsonOutput};
use crate::output_deps;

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
        let updated = self
            .client
            .add_dependency(&waiting.id.to_string(), &awaited.id.to_string())
            .map_err(|err| cycle_error(err, &waiting, &awaited))?;
        self.emit(&updated, || {
            output_deps::dependency_added(&waiting, &awaited, &self.style)
        })
    }

    fn dep_rm(&self, task: &str, depends_on: &str) -> Result<()> {
        let (waiting, awaited) = self.dep_pair(task, depends_on)?;
        self.client
            .remove_dependency(&waiting.id.to_string(), &awaited.id.to_string())?;
        let removed = DependencyRemoved {
            task: waiting.id,
            depends_on: awaited.id,
        };
        self.emit(&removed, || {
            output_deps::dependency_removed(&waiting, &awaited, &self.style)
        })
    }

    fn dep_pair(&self, task: &str, depends_on: &str) -> Result<(Task, Task)> {
        let waiting = self.client.task(task)?;
        let awaited = self.client.task(depends_on)?;
        if waiting.id == awaited.id {
            return Err(Error::Refused {
                code: "invalid",
                message: output_deps::depends_on_itself(&waiting),
            });
        }
        Ok((waiting, awaited))
    }
}

/// `err`, in the user's language when it is a cycle: the server's text is English.
fn cycle_error(err: Error, waiting: &Task, awaited: &Task) -> Error {
    if err.code() != "dependency_cycle" {
        return err;
    }
    Error::Refused {
        code: "dependency_cycle",
        message: output_deps::dependency_cycle(waiting, awaited),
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
    fn a_cycle_is_told_in_the_catalog_and_other_errors_pass() {
        let api = |code: &str| Error::Api {
            code: code.into(),
            message: "server text".into(),
            subject: None,
        };
        let err = cycle_error(api("dependency_cycle"), &task(1), &task(2));
        assert_eq!(err.code(), "dependency_cycle");
        assert!(!err.to_string().contains("server text"), "{err}");
        let other = cycle_error(api("not_found"), &task(1), &task(2));
        assert_eq!(other.to_string(), "server text");
    }
}
