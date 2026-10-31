use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::Utc;
use nudo_core::model::{InitOutcome, Project, ProjectKind, ProjectPath, ProjectSummary, Task};
use nudo_core::project::ProjectIdentity;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use super::{Ctx, keyed_by_path};
use crate::failure::{Failure, Result};

/// A project in `nudo projects`.
#[derive(Serialize)]
struct ProjectRow<'a> {
    #[serde(flatten)]
    summary: &'a ProjectSummary,
    /// It has paths on this machine, and none of them exists.
    missing_path: bool,
}

/// Only a path known to be gone counts: one that can't be checked may still be there.
fn is_gone(path: &str) -> bool {
    matches!(Path::new(path).try_exists(), Ok(false))
}

/// Quotes a project name for a command line, if it needs it.
fn shell_word(name: &str) -> String {
    if name.contains(char::is_whitespace) {
        format!("\"{name}\"")
    } else {
        name.to_string()
    }
}

impl Ctx<'_> {
    pub(crate) fn init(&self, new: bool) -> Result<()> {
        let (identity, body) = self.identity_request()?;
        if !new && let Some(hint) = self.moved_hint(&identity) {
            let message = format!(
                "'{}' looks like a project that moved",
                identity.root.display()
            );
            return Err(Failure::new("project_moved", message).with_hint(hint));
        }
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

    /// Moves a project to the current directory, from a path of its that no longer exists.
    pub(crate) fn link(&self, wanted: &str, from: Option<PathBuf>) -> Result<()> {
        let (identity, _) = self.identity_request()?;
        if !keyed_by_path(&identity) {
            let message = format!(
                "'{}' has a remote: it finds its project on its own",
                identity.root.display()
            );
            return Err(Failure::new("invalid", message));
        }
        let project = self.find_project(wanted)?;
        let machine = nudo_core::machine_name();
        let own: Vec<String> = self
            .project_paths()?
            .into_iter()
            .filter(|p| p.project_id == project.id)
            .map(|p| p.path)
            .collect();
        let from = pick_old_path(&project, &own, from)?;

        let moved: Project = self.client.post(
            &format!("/projects/{}/move", project.id),
            &json!({ "machine": machine, "from": from, "to": identity.root }),
        )?;
        self.emit(&moved, || {
            format!(
                "Project {} is now at {}",
                self.style.bold(&moved.name),
                identity.root.display()
            )
        });
        Ok(())
    }

    fn find_project(&self, wanted: &str) -> Result<Project> {
        let projects: Vec<ProjectSummary> = self.client.get("/projects", &[])?;
        let id = Uuid::parse_str(wanted).ok();
        let name = wanted.to_lowercase();
        let mut found: Vec<Project> = projects
            .into_iter()
            .map(|p| p.project)
            .filter(|p| id == Some(p.id) || p.name.to_lowercase() == name)
            .collect();
        match found.len() {
            0 => Err(
                Failure::new("not_found", format!("no project named '{wanted}'"))
                    .with_hint("see `nudo projects`"),
            ),
            1 => Ok(found.remove(0)),
            _ => {
                let matches: Vec<String> = found
                    .iter()
                    .map(|p| format!("{}  {}", p.id, p.key))
                    .collect();
                Err(Failure::new(
                    "ambiguous",
                    format!("several projects are named '{wanted}'"),
                )
                .with_hint(format!("use its id:\n  {}", matches.join("\n  "))))
            }
        }
    }

    fn project_paths(&self) -> Result<Vec<ProjectPath>> {
        let machine = nudo_core::machine_name();
        Ok(self
            .client
            .get("/projects/paths", &[("machine", machine)])?)
    }

    /// What to do if `identity` may be a project that moved: one with a path on this machine
    /// that no longer exists and has the same directory name. Only a hint: a missing path
    /// may also be an unmounted disk. It is a nicety too, so a server that can't answer
    /// (one older than this client) just means no hint.
    pub(super) fn moved_hint(&self, identity: &ProjectIdentity) -> Option<String> {
        if !keyed_by_path(identity) {
            return None;
        }
        let paths = self.project_paths().ok()?;
        let known = paths.iter().any(|p| {
            let path = Path::new(&p.path);
            if identity.kind == ProjectKind::Git {
                path == identity.root
            } else {
                identity.root.starts_with(path)
            }
        });
        if known {
            return None;
        }
        let names: HashMap<Uuid, String> = self.project_names().ok()?;
        let mut commands: Vec<String> = paths
            .iter()
            .filter(|p| Path::new(&p.path).file_name() == identity.root.file_name())
            .filter(|p| is_gone(&p.path))
            .filter_map(|p| names.get(&p.project_id))
            .map(|name| format!("`nudo link {}`", shell_word(name)))
            .collect();
        commands.sort();
        commands.dedup();
        (!commands.is_empty()).then(|| {
            format!(
                "if the project moved here, run {}; if it is new, run `nudo init --new`",
                commands.join(" or ")
            )
        })
    }

    pub(crate) fn projects(&self) -> Result<()> {
        let projects: Vec<ProjectSummary> = self.client.get("/projects", &[])?;
        // A nicety: a server older than this client has no paths to give.
        let paths = self.project_paths().unwrap_or_default();
        let missing = |id: Uuid| {
            let mut own = paths.iter().filter(|p| p.project_id == id).peekable();
            own.peek().is_some() && own.all(|p| is_gone(&p.path))
        };
        let rows: Vec<ProjectRow> = projects
            .iter()
            .map(|summary| ProjectRow {
                summary,
                missing_path: missing(summary.project.id),
            })
            .collect();
        self.emit(&rows, || {
            if projects.is_empty() {
                return self.style.dim("No projects.");
            }
            let width = projects
                .iter()
                .map(|p| p.project.name.chars().count())
                .max()
                .unwrap_or(0);
            rows.iter()
                .map(|row| {
                    let p = row.summary;
                    let line = format!(
                        "{:<width$}  {:>3}  {}",
                        p.project.name,
                        p.open_tasks,
                        self.style.dim(&p.project.key)
                    );
                    if row.missing_path {
                        format!("{line}  (path missing, see `nudo link`)")
                    } else {
                        line
                    }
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

/// The path of `project` to replace: `from` if given, otherwise the only one that is gone.
/// Never one that exists, which would take the project away from a live directory.
fn pick_old_path(project: &Project, own: &[String], from: Option<PathBuf>) -> Result<String> {
    let invalid = |message: String| Failure::new("invalid", message);
    let gone: Vec<&String> = own.iter().filter(|p| is_gone(p)).collect();
    if let Some(from) = from {
        // Without what a trailing slash would add.
        let from = from.components().collect::<PathBuf>();
        let from = from.to_string_lossy();
        return if gone.iter().any(|p| **p == from) {
            Ok(from.into_owned())
        } else if own.iter().any(|p| *p == from) {
            Err(invalid(format!("'{from}' still exists")))
        } else {
            Err(invalid(format!(
                "'{from}' is not a path of project '{}'",
                project.name
            )))
        };
    }
    match gone.as_slice() {
        [] => Err(invalid(format!(
            "project '{}' has no missing path on this machine",
            project.name
        ))),
        [only] => Ok(only.to_string()),
        several => {
            let paths: Vec<&str> = several.iter().map(|p| p.as_str()).collect();
            Err(invalid(format!(
                "project '{}' has several missing paths",
                project.name
            ))
            .with_hint(format!("choose one with --from:\n  {}", paths.join("\n  "))))
        }
    }
}
