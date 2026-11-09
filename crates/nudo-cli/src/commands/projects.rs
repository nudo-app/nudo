use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::Utc;
use nudo_core::api::{LinkPathRequest, MoveProjectRequest, RenameProjectRequest};
use nudo_core::config::tilde;
use nudo_core::model::{
    Project, ProjectKind, ProjectPath, ProjectSummary, StatusFilter, TaskFilter,
};
use nudo_core::project::ProjectIdentity;
use nudo_core::text::escape_line;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use super::{Ctx, keyed_by_path};
use crate::failure::{Failure, Result};
use crate::i18n::project_name;
use crate::output::Style;
use crate::width::{display_width, pad_to_width};

/// A project in `nudo projects`.
#[derive(Serialize)]
struct ProjectRow<'a> {
    #[serde(flatten)]
    summary: &'a ProjectSummary,
    /// Its paths on this machine.
    paths: Vec<&'a str>,
    /// It has paths on this machine, and none of them exists.
    missing_path: bool,
}

/// The lines of `nudo projects`, with the name column padded to the display width of the
/// widest name (names are user content and may hold wide characters). With `show_paths`,
/// each project is followed by its paths on this machine.
fn project_table(rows: &[ProjectRow], show_paths: bool, style: &Style) -> String {
    let width = rows
        .iter()
        .map(|row| display_width(&project_name(&row.summary.project)))
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|row| {
            let p = row.summary;
            let line = format!(
                "{}  {:>3}  {}",
                pad_to_width(&project_name(&p.project), width),
                p.open_tasks,
                style.dim(&escape_line(&p.project.key))
            );
            let mut lines = vec![if row.missing_path {
                format!("{line}  {}", fl!("cli-project-path-missing"))
            } else {
                line
            }];
            if show_paths {
                lines.extend(row.paths.iter().map(|path| path_line(path, style)));
            }
            lines.join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A path under its project in `nudo projects --paths`.
fn path_line(path: &str, style: &Style) -> String {
    let line = format!("  {}", style.dim(&escape_line(&tilde(Path::new(path)))));
    if is_gone(path) {
        format!("{line}  {}", fl!("cli-project-path-missing"))
    } else {
        line
    }
}

/// Only a path known to be gone counts: one that can't be checked may still be there.
fn is_gone(path: &str) -> bool {
    matches!(Path::new(path).try_exists(), Ok(false))
}

/// A directory as printed for a person, its control characters escaped.
fn shown_path(path: &Path) -> String {
    escape_line(&path.display().to_string()).into_owned()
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
        let request = self.identity_request()?;
        let identity = &request.identity;
        if !new && let Some(hint) = self.moved_hint(identity) {
            let message = fl!("cli-project-moved", path = shown_path(&identity.root));
            return Err(Failure::new("project_moved", message).with_hint(hint));
        }
        let outcome = match self.client.init(&request) {
            Ok(outcome) => outcome,
            Err(err) if err.code() == "project_exists" => {
                let mut failure = Failure::from(err);
                // The project holding the key, to name it in the hint.
                let holder = self.client.projects(None).ok().and_then(|projects| {
                    projects
                        .into_iter()
                        .find(|p| p.project.key == identity.key)
                        .map(|p| p.project.name)
                });
                if let Some(name) = holder {
                    failure =
                        failure.with_hint(fl!("cli-hint-link-holder", name = shell_word(&name)));
                }
                return Err(failure);
            }
            Err(err) => return Err(err.into()),
        };
        self.emit(&outcome, || {
            let name = self.style.bold(&project_name(&outcome.project));
            let mut out = vec![if identity.kind == ProjectKind::Git {
                fl!("cli-project-git", name = name)
            } else {
                fl!(
                    "cli-project-at",
                    name = name,
                    path = shown_path(&identity.root)
                )
            }];
            if let Some(parent) = &outcome.parent {
                out.push(self.inside_notice(&project_name(parent)));
            }
            if !outcome.nested_paths.is_empty() {
                out.push(if identity.kind == ProjectKind::Git {
                    fl!("cli-project-took-over")
                } else {
                    fl!("cli-project-keeps-nested")
                });
                out.extend(
                    outcome
                        .nested_paths
                        .iter()
                        .map(|p| format!("  {}", escape_line(p))),
                );
            }
            out.join("\n")
        });
        Ok(())
    }

    /// Moves a project to the current directory, from a path of its that no longer exists.
    /// A project with no path on this machine (one made on another) is attached instead.
    pub(crate) fn link(&self, wanted: &str, from: Option<PathBuf>) -> Result<()> {
        let identity = self.identity_request()?.identity;
        if !keyed_by_path(&identity) {
            let message = fl!("cli-project-has-remote", path = shown_path(&identity.root));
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
        if own.is_empty() && from.is_none() {
            // No path here: another machine's project, attached to this directory.
            self.client.link_path(
                project.id,
                &LinkPathRequest {
                    machine,
                    path: identity.root.clone(),
                },
            )?;
            let linked = self.find_project(&project.id.to_string())?;
            let parent = self.enclosing_project(&identity.root, linked.id);
            self.emit(&linked, || {
                let mut out = vec![fl!(
                    "cli-project-now-also-at",
                    name = self.style.bold(&project_name(&linked)),
                    path = shown_path(&identity.root)
                )];
                out.extend(parent.iter().map(|name| self.inside_notice(name)));
                out.join("\n")
            });
            return Ok(());
        }
        let from = pick_old_path(&project, &own, from)?;

        let moved = self.client.move_project(
            project.id,
            &MoveProjectRequest {
                machine,
                from: from.into(),
                to: identity.root.clone(),
            },
        )?;
        let parent = self.enclosing_project(&identity.root, moved.id);
        self.emit(&moved, || {
            let mut out = vec![fl!(
                "cli-project-now-at",
                name = self.style.bold(&project_name(&moved)),
                path = shown_path(&identity.root)
            )];
            out.extend(parent.iter().map(|name| self.inside_notice(name)));
            out.join("\n")
        });
        Ok(())
    }

    /// Renames the project given by name or id, or the current one.
    pub(crate) fn rename(&self, name: &str, wanted: Option<&str>) -> Result<()> {
        let project = match wanted {
            Some(wanted) => self.find_project(wanted)?,
            None => self.current_project()?,
        };
        let renamed = self.client.rename_project(
            project.id,
            &RenameProjectRequest {
                name: name.to_string(),
            },
        )?;
        self.emit(&renamed, || {
            fl!(
                "cli-project-renamed",
                old = project_name(&project).into_owned(),
                new = self.style.bold(&project_name(&renamed))
            )
        });
        Ok(())
    }

    fn inside_notice(&self, parent: &str) -> String {
        fl!("cli-project-inside", parent = self.style.bold(parent))
    }

    /// Name of the nearest other project around `root`. Only a notice, so a server that
    /// can't answer just means no notice.
    fn enclosing_project(&self, root: &Path, id: Uuid) -> Option<String> {
        let paths = self.project_paths().ok()?;
        let nearest = paths
            .iter()
            .filter(|p| p.project_id != id && root.starts_with(&p.path))
            .max_by_key(|p| p.path.len())?;
        self.project_names().ok()?.remove(&nearest.project_id)
    }

    pub(super) fn find_project(&self, wanted: &str) -> Result<Project> {
        let projects = self.client.projects(None)?;
        let id = Uuid::parse_str(wanted).ok();
        let name = wanted.to_lowercase();
        let projects: Vec<Project> = projects.into_iter().map(|p| p.project).collect();
        let by_name = |p: &&Project| id == Some(p.id) || p.name.to_lowercase() == name;
        let mut found: Vec<Project> = projects.iter().filter(by_name).cloned().collect();
        // The stored name wins: the inbox answers to its translated or English name
        // only when nothing else has been given that name.
        if found.is_empty() && crate::i18n::is_inbox_name(wanted) {
            found = projects
                .iter()
                .filter(|p| p.kind == ProjectKind::Inbox)
                .cloned()
                .collect();
        }
        match found.len() {
            0 => Err(
                Failure::new("not_found", fl!("cli-project-not-found", name = wanted))
                    .with_hint(fl!("cli-hint-see-projects")),
            ),
            1 => Ok(found.remove(0)),
            _ => {
                let matches: Vec<String> = found
                    .iter()
                    .map(|p| format!("{}  {}", p.id, p.key))
                    .collect();
                Err(
                    Failure::new("ambiguous", fl!("cli-project-ambiguous", name = wanted))
                        .with_hint(fl!("cli-hint-use-id", ids = matches.join("\n  "))),
                )
            }
        }
    }

    fn project_paths(&self) -> Result<Vec<ProjectPath>> {
        Ok(self.client.project_paths(&nudo_core::machine_name())?)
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
        if paths.iter().any(|p| Path::new(&p.path) == identity.root) {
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
        let mut commands = commands.into_iter();
        let first = commands.next()?;
        let any = commands.fold(first, |all, next| fl!("cli-or", left = all, right = next));
        Some(fl!("cli-hint-moved", commands = any))
    }

    pub(crate) fn projects(&self, show_paths: bool) -> Result<()> {
        let projects = self.client.projects(None)?;
        // A nicety: a server older than this client has no paths to give.
        let paths = self.project_paths().unwrap_or_default();
        let own = |id: Uuid| {
            paths
                .iter()
                .filter(move |p| p.project_id == id)
                .map(|p| p.path.as_str())
        };
        let rows: Vec<ProjectRow> = projects
            .iter()
            .map(|summary| {
                let paths: Vec<&str> = own(summary.project.id).collect();
                ProjectRow {
                    summary,
                    missing_path: !paths.is_empty() && paths.iter().all(|p| is_gone(p)),
                    paths,
                }
            })
            .collect();
        self.emit(&rows, || {
            if projects.is_empty() {
                return self.style.dim(&fl!("cli-no-projects"));
            }
            project_table(&rows, show_paths, &self.style)
        });
        Ok(())
    }

    pub(crate) fn export(&self) -> Result<()> {
        let projects = self.client.projects(None)?;
        let tasks = self.client.tasks(&TaskFilter {
            status: StatusFilter::All,
            ..Default::default()
        })?;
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
            Err(invalid(fl!("cli-path-still-exists", path = from.as_ref())))
        } else {
            Err(invalid(fl!(
                "cli-path-not-of-project",
                path = from.as_ref(),
                name = project.name.as_str()
            )))
        };
    }
    match gone.as_slice() {
        [] => Err(invalid(fl!(
            "cli-project-no-missing-path",
            name = project.name.as_str()
        ))),
        [only] => Ok(only.to_string()),
        several => {
            let paths: Vec<&str> = several.iter().map(|p| p.as_str()).collect();
            Err(invalid(fl!(
                "cli-project-several-missing-paths",
                name = project.name.as_str()
            ))
            .with_hint(fl!("cli-hint-choose-from", paths = paths.join("\n  "))))
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::{Project, ProjectKind};

    use super::*;

    fn summary(name: &str) -> ProjectSummary {
        ProjectSummary {
            project: Project {
                id: Uuid::now_v7(),
                key: "KEY".into(),
                name: name.into(),
                kind: ProjectKind::Git,
                created_at: Utc::now(),
                updated_at: Utc::now(),
                archived_at: None,
            },
            open_tasks: 7,
            overdue_tasks: 0,
        }
    }

    #[test]
    fn project_names_line_up_by_display_width() {
        let summaries = ["nudo", "收件箱", "项目 a"].map(summary);
        let rows: Vec<ProjectRow> = summaries
            .iter()
            .map(|summary| ProjectRow {
                summary,
                paths: Vec::new(),
                missing_path: false,
            })
            .collect();
        let table = project_table(&rows, false, &Style::plain());
        let columns: Vec<usize> = table
            .lines()
            .map(|line| display_width(&line[..line.find("KEY").unwrap()]))
            .collect();
        assert_eq!(columns.len(), 3, "{table}");
        assert!(columns.iter().all(|c| *c == columns[0]), "{table}");
    }
}
