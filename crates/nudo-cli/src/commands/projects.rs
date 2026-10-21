use chrono::Utc;
use nudo_core::model::{InitOutcome, ProjectKind, ProjectSummary, Task};
use serde_json::json;

use super::Ctx;
use crate::failure::Result;

impl Ctx<'_> {
    pub(crate) fn init(&self) -> Result<()> {
        let (identity, body) = self.identity_request()?;
        let outcome: InitOutcome = self.client.post("/projects/init", &body)?;
        self.emit(&outcome, || {
            let mut out = vec![if identity.kind == ProjectKind::Git {
                format!(
                    "{} is a git repo: it is a project already.",
                    self.style.bold(&outcome.project.name)
                )
            } else {
                format!(
                    "Project {} at {}",
                    self.style.bold(&outcome.project.name),
                    identity.root.display()
                )
            }];
            if !outcome.nested_paths.is_empty() {
                out.push("These projects inside it keep their own tasks:".into());
                out.extend(outcome.nested_paths.iter().map(|p| format!("  {p}")));
            }
            out.join("\n")
        });
        Ok(())
    }

    pub(crate) fn projects(&self) -> Result<()> {
        let projects: Vec<ProjectSummary> = self.client.get("/projects", &[])?;
        self.emit(&projects, || {
            if projects.is_empty() {
                return self.style.dim("No projects.");
            }
            let width = projects
                .iter()
                .map(|p| p.project.name.chars().count())
                .max()
                .unwrap_or(0);
            projects
                .iter()
                .map(|p| {
                    format!(
                        "{:<width$}  {:>3}  {}",
                        p.project.name,
                        p.open_tasks,
                        self.style.dim(&p.project.key)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        });
        Ok(())
    }

    pub(crate) fn export(&self) -> Result<()> {
        let projects: Vec<ProjectSummary> = self.client.get("/projects", &[])?;
        let tasks: Vec<Task> = self
            .client
            .get("/tasks", &[("status", "all".to_string())])?;
        let dump = json!({
            "exported_at": Utc::now(),
            "projects": projects.into_iter().map(|p| p.project).collect::<Vec<_>>(),
            "tasks": tasks,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&dump).expect("export serializes")
        );
        Ok(())
    }
}
