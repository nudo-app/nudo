use std::collections::HashMap;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use nudo_core::api::{
    API_VERSION_REKEY, LinkPathRequest, MoveProjectRequest, RekeyProjectRequest,
    RenameProjectRequest, ResolveRequest,
};
use nudo_core::model::{
    Project, ProjectId, ProjectKind, ProjectPath, ProjectSummary, StatusFilter, Task, TaskFilter,
};
use nudo_core::project::{self, ProjectIdentity};
use serde::Serialize;

use super::{Ctx, keyed_by_path};
use crate::cli::{InitArgs, LabelsArgs, LinkArgs, ProjectsAction, ProjectsArgs, RenameArgs};
use crate::error::{Error, Result};
use crate::i18n::project_name;
use crate::output::{self, JsonLayout, JsonOutput, shown_path};

/// A project in `nudo projects`.
#[derive(Serialize)]
pub(crate) struct ProjectRow<'a> {
    #[serde(flatten)]
    pub(crate) summary: &'a ProjectSummary,
    /// Its paths on this machine.
    pub(crate) paths: Vec<&'a str>,
    /// It has paths on this machine, and none of them exists.
    pub(crate) missing_path: bool,
}

/// `nudo projects rm`.
#[derive(Serialize)]
pub(crate) struct DeletedProject {
    pub(crate) project: Project,
    /// The tasks that went with it, not done.
    pub(crate) open_tasks: u64,
    /// The tasks that went with it, done.
    pub(crate) completed_tasks: u64,
}

impl JsonOutput for DeletedProject {}

/// `nudo export`, the same with or without `--json`.
#[derive(Serialize)]
pub(crate) struct Export {
    pub(crate) exported_at: DateTime<Utc>,
    pub(crate) projects: Vec<Project>,
    pub(crate) tasks: Vec<Task>,
}

impl JsonOutput for Export {
    const LAYOUT: JsonLayout = JsonLayout::PrettySorted;
}

/// Only a path known to be gone counts: one that can't be checked may still be there.
pub(crate) fn is_gone(path: &str) -> bool {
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
    pub(crate) fn init(&self, args: &InitArgs) -> Result<()> {
        let request = self.identity_request()?;
        let identity = &request.identity;
        if !args.new
            && !self.finds_its_project(&request)?
            && let Some(hint) = self.moved_hint(identity)?
        {
            let message = fl!("cli-project-moved", path = shown_path(&identity.root));
            let refused = Error::Refused {
                code: "project_moved",
                message,
            };
            return Err(refused.with_hint(hint));
        }
        let outcome = match self.client.init(&request) {
            Ok(outcome) => outcome,
            Err(err) if err.code() == "project_exists" => {
                // The project holding the key, to name it in the hint.
                let holder = self.client.projects(None).ok().and_then(|projects| {
                    projects
                        .into_iter()
                        .find(|p| p.project.key == identity.key)
                        .map(|p| p.project.name)
                });
                return Err(match holder {
                    Some(name) => {
                        err.with_hint(fl!("cli-hint-link-holder", name = shell_word(&name)))
                    }
                    None => err,
                });
            }
            Err(err) => return Err(err),
        };
        self.emit(&outcome, || {
            output::project_initialized(&outcome, identity, &self.style)
        })
    }

    /// Moves a project to the current directory, from a path of its that no longer exists.
    /// A project with no path on this machine (one made on another) is attached instead.
    pub(crate) fn link(&self, args: &LinkArgs) -> Result<()> {
        let identity = self.identity_request()?.identity;
        let rekeys = !keyed_by_path(&identity);
        if rekeys {
            self.client.require_api_version(API_VERSION_REKEY)?;
        }
        let project = self.find_project(&args.project)?;
        if project.kind == ProjectKind::Inbox {
            return Err(Error::Invalid(fl!("cli-project-link-inbox")));
        }
        let machine = nudo_core::machine_name();
        let own: Vec<String> = self
            .project_paths()?
            .into_iter()
            .filter(|p| p.project_id == project.id)
            .map(|p| p.path)
            .collect();
        if rekeys {
            return self.rekey(&project, &identity, &own, args.from.as_deref());
        }
        if own.is_empty() && args.from.is_none() {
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
                let parent = parent.as_deref();
                output::project_linked(&linked, &identity.root, parent, true, &self.style)
            })?;
            return Ok(());
        }
        let from = pick_old_path(&project, &own, args.from.as_deref())?;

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
            let parent = parent.as_deref();
            output::project_linked(&moved, &identity.root, parent, false, &self.style)
        })
    }

    /// `nudo link` from a repo with a remote that no project has: the project takes that
    /// remote as its key, and this directory as one more path, in place of the one that is
    /// gone. Where the repo is cloned decides nothing else about it (ADR 0071).
    fn rekey(
        &self,
        project: &Project,
        identity: &ProjectIdentity,
        own: &[String],
        from: Option<&Path>,
    ) -> Result<()> {
        // A path that still exists is a checkout that goes on being the project's.
        let from = match (from, own.iter().any(|p| is_gone(p))) {
            (None, false) => None,
            _ => Some(PathBuf::from(pick_old_path(project, own, from)?)),
        };
        let request = RekeyProjectRequest {
            identity: identity.clone(),
            machine: nudo_core::machine_name(),
            from,
        };
        let rekeyed = match self.client.rekey_project(project.id, &request) {
            Ok(rekeyed) => rekeyed,
            Err(err) if err.code() == "project_exists" => {
                // The project that has the remote already, by its key or an alias, to name it.
                // Resolving without creating finds it as any command here would.
                let probe = ResolveRequest {
                    identity: identity.clone(),
                    machine: nudo_core::machine_name(),
                    create: false,
                };
                let holder = self.client.resolve(&probe).ok().map(|p| p.name);
                return Err(match holder {
                    Some(name) => Error::Invalid(fl!(
                        "cli-project-has-remote",
                        path = shown_path(&identity.root),
                        name = name
                    )),
                    None => err,
                });
            }
            Err(err) => return Err(err),
        };
        let parent = self.enclosing_project(&identity.root, rekeyed.id);
        self.emit(&rekeyed, || {
            let parent = parent.as_deref();
            let linked =
                output::project_linked(&rekeyed, &identity.root, parent, true, &self.style);
            fl!(
                "cli-project-rekeyed",
                linked = linked,
                key = rekeyed.key.as_str()
            )
        })
    }

    /// Whether the project of `request` is already known, so that nothing has to be created.
    /// Only a repo with a remote can say: one keyed by its path is checked by
    /// [`Ctx::moved_hint`], which knows where it was.
    fn finds_its_project(&self, request: &ResolveRequest) -> Result<bool> {
        if keyed_by_path(&request.identity) {
            return Ok(false);
        }
        let probe = ResolveRequest {
            create: false,
            ..request.clone()
        };
        match self.client.resolve(&probe) {
            Ok(_) => Ok(true),
            Err(err) if err.code() == "no_project" => Ok(false),
            Err(err) => Err(err),
        }
    }

    /// Renames the project given by name or id, or the current one.
    pub(crate) fn rename(&self, args: &RenameArgs) -> Result<()> {
        let project = match &args.project {
            Some(wanted) => self.find_project(wanted)?,
            None => self.current_project()?,
        };
        let renamed = self.client.rename_project(
            project.id,
            &RenameProjectRequest {
                name: args.name.join(" "),
            },
        )?;
        self.emit(&renamed, || {
            output::project_renamed(&project, &renamed, &self.style)
        })
    }

    /// Name of the nearest other project around `root`. Only a notice, so a server that
    /// can't answer just means no notice.
    fn enclosing_project(&self, root: &Path, id: ProjectId) -> Option<String> {
        let paths = self.project_paths().ok()?;
        let nearest = paths
            .iter()
            .filter(|p| p.project_id != id && root.starts_with(&p.path))
            .max_by_key(|p| p.path.len())?;
        self.project_names().ok()?.remove(&nearest.project_id)
    }

    pub(super) fn find_project(&self, wanted: &str) -> Result<Project> {
        let projects = self.client.projects(None)?;
        let id = wanted.parse::<ProjectId>().ok();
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
            0 => Err(Error::Refused {
                code: "not_found",
                message: fl!("cli-project-not-found", name = wanted),
            }
            .with_hint(fl!("cli-hint-see-projects"))),
            1 => Ok(found.remove(0)),
            _ => {
                let matches: Vec<String> = found
                    .iter()
                    .map(|p| format!("{}  {}", p.id, p.key))
                    .collect();
                Err(Error::Refused {
                    code: "ambiguous",
                    message: fl!("cli-project-ambiguous", name = wanted),
                }
                .with_hint(fl!("cli-hint-use-id", ids = matches.join("\n  "))))
            }
        }
    }

    fn project_paths(&self) -> Result<Vec<ProjectPath>> {
        self.client.project_paths(&nudo_core::machine_name())
    }

    /// What to do if `identity` may be a project that moved: one with a path on this machine
    /// that no longer exists and has the same directory name. Only a hint: a missing path
    /// may also be an unmounted disk. It is a nicety too, so a server that can't answer
    /// (one older than this client) just means no hint.
    ///
    /// The error of the server is the caller's: while the answer is unknown, a project
    /// that may have moved is not created a second time.
    pub(super) fn moved_hint(&self, identity: &ProjectIdentity) -> Result<Option<String>> {
        let paths = match self.project_paths() {
            Ok(paths) => paths,
            // A server older than this client has no paths to give: no hint.
            Err(err) if err.code() == "not_found" => return Ok(None),
            Err(err) => return Err(err),
        };
        if paths.iter().any(|p| Path::new(&p.path) == identity.root) {
            return Ok(None);
        }
        let names: HashMap<ProjectId, String> = self.project_names()?;
        let same_dir_name =
            |path: &str| Path::new(path).file_name() == identity.root.file_name() && is_gone(path);
        // A repo with a remote: a known checkout whose repo has one of our keys now, which is
        // a rename or a change of forge that the project has not followed yet.
        let same_repo =
            |path: &str| !keyed_by_path(identity) && !is_gone(path) && has_a_key_of(path, identity);
        let mut commands: Vec<String> = paths
            .iter()
            .filter(|p| same_dir_name(&p.path) || same_repo(&p.path))
            .filter_map(|p| names.get(&p.project_id))
            .map(|name| format!("`nudo link {}`", shell_word(name)))
            .collect();
        commands.sort();
        commands.dedup();
        let mut commands = commands.into_iter();
        let Some(first) = commands.next() else {
            return Ok(None);
        };
        let any = commands.fold(first, |all, next| fl!("cli-or", left = all, right = next));
        Ok(Some(fl!("cli-hint-moved", commands = any)))
    }

    pub(crate) fn projects(&self, args: &ProjectsArgs) -> Result<()> {
        match &args.action {
            Some(ProjectsAction::Rm { project, yes }) => self.delete_project(project, *yes),
            None => self.list_projects(args.paths),
        }
    }

    /// Deletes the project given by name or id with its tasks. In a terminal it asks first,
    /// unless the project is empty; anywhere else `yes` must say it is meant.
    fn delete_project(&self, wanted: &str, yes: bool) -> Result<()> {
        let project = self.find_project(wanted)?;
        if project.kind == ProjectKind::Inbox {
            return Err(Error::Invalid(fl!("cli-project-delete-inbox")));
        }
        let count = |status| {
            let filter = TaskFilter {
                project_id: Some(project.id),
                status,
                ..Default::default()
            };
            self.client.count_tasks(&filter).map(|count| count.total)
        };
        let (open_tasks, completed_tasks) =
            (count(StatusFilter::Open)?, count(StatusFilter::Completed)?);
        if !yes {
            let interactive = !self.json && io::stdin().is_terminal() && io::stdout().is_terminal();
            if !interactive {
                let message = fl!("cli-confirm-required", name = project_name(&project));
                return Err(Error::Refused {
                    code: "confirm_required",
                    message,
                }
                .with_hint(fl!("cli-hint-confirm-yes")));
            }
            let question = fl!(
                "cli-confirm-delete-project",
                name = self.style.bold(&project_name(&project)),
                tasks = crate::i18n::project_tasks(open_tasks, completed_tasks)
            );
            let empty = open_tasks + completed_tasks == 0;
            if !empty && !confirm(&mut io::stdin().lock(), &mut io::stderr(), &question)? {
                return Err(Error::Refused {
                    code: "cancelled",
                    message: fl!("cli-cancelled"),
                });
            }
        }
        self.client.delete_project(project.id)?;
        let deleted = DeletedProject {
            project,
            open_tasks,
            completed_tasks,
        };
        self.emit(&deleted, || {
            output::project_deleted(&deleted.project, &self.style)
        })
    }

    fn list_projects(&self, paths_too: bool) -> Result<()> {
        let projects = self.client.projects(None)?;
        // A nicety: a server older than this client has no paths to give.
        let paths = self.project_paths().unwrap_or_default();
        let own = |id: ProjectId| {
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
            output::project_table(&rows, paths_too, &self.style)
        })
    }

    /// Lists the labels of the project given by name or id, or of the current one.
    pub(crate) fn labels(&self, args: &LabelsArgs) -> Result<()> {
        let project = match &args.project {
            Some(wanted) => self.find_project(wanted)?,
            None => self
                .current_project()
                .map_err(|f| f.hint_if("no_project", &fl!("cli-hint-no-project-labels")))?,
        };
        let labels = self.client.labels(project.id)?;
        self.emit(&labels, || {
            let header = crate::i18n::project_name(&project);
            let table = output::label_table(&labels, &self.style);
            output::under_header(Some(&header), table, &self.style)
        })
    }

    pub(crate) fn export(&self) -> Result<()> {
        let projects = self.client.projects(None)?;
        let tasks = self.client.export_tasks(&TaskFilter {
            status: StatusFilter::All,
            ..Default::default()
        })?;
        let export = Export {
            exported_at: Utc::now(),
            projects: projects.into_iter().map(|p| p.project).collect(),
            tasks,
        };
        // A dump for programs: JSON for a person too.
        self.emit(&export, || output::render_json(&export))
    }
}

/// Asks `question` on `out` and reads one line of `input`: only `y` or `yes` is a yes.
fn confirm(input: &mut impl BufRead, out: &mut impl Write, question: &str) -> Result<bool> {
    let io = |e: io::Error| Error::Io(e.to_string());
    write!(out, "{question} ").map_err(io)?;
    out.flush().map_err(io)?;
    let mut answer = String::new();
    input.read_line(&mut answer).map_err(io)?;
    Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
}

/// Whether the repo at `path` has one of the keys of `identity`: its remotes today.
fn has_a_key_of(path: &str, identity: &ProjectIdentity) -> bool {
    let Ok(other) = project::resolve(Path::new(path)) else {
        return false;
    };
    let ours = || std::iter::once(&identity.key).chain(&identity.aliases);
    other.kind == ProjectKind::Git
        && std::iter::once(&other.key)
            .chain(&other.aliases)
            .any(|key| ours().any(|ours| ours == key))
}

/// The path of `project` to replace: `from` if given, otherwise the only one that is gone.
/// Never one that exists, which would take the project away from a live directory.
fn pick_old_path(project: &Project, own: &[String], from: Option<&Path>) -> Result<String> {
    let invalid = Error::Invalid;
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
        [only] => Ok((*only).clone()),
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
    use super::*;

    fn answered(answer: &str) -> (bool, String) {
        let mut out = Vec::new();
        let yes = confirm(&mut answer.as_bytes(), &mut out, "Delete?").unwrap();
        (yes, String::from_utf8(out).unwrap())
    }

    #[test]
    fn only_yes_confirms() {
        for yes in ["y\n", "Y\n", "yes\n", " yes \n"] {
            assert!(answered(yes).0, "{yes:?}");
        }
        for no in ["n\n", "\n", "", "maybe\n", "yy\n"] {
            assert!(!answered(no).0, "{no:?}");
        }
        assert_eq!(answered("y\n").1, "Delete? ");
    }
}
