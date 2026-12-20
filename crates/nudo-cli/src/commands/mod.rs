pub(crate) mod backup;
pub(crate) mod comments;
pub(crate) mod config;
pub(crate) mod deps;
pub(crate) mod devices;
pub(crate) mod labels;
pub(crate) mod login;
pub(crate) mod members;
pub(crate) mod notes;
pub(crate) mod projects;
pub(crate) mod remote;
pub(crate) mod reorder;
pub(crate) mod skill;
pub(crate) mod stages;
pub(crate) mod standup;
pub(crate) mod tasks;
pub(crate) mod theme;
pub(crate) mod uninstall;
pub(crate) mod upgrade;
pub(crate) mod users;
pub(crate) mod watch;

use std::collections::HashMap;
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{NaiveDate, NaiveTime};
use nudo_core::api::ResolveRequest;
use nudo_core::model::ProjectId;
use nudo_core::model::{Project, ProjectKind, Task};
use nudo_core::project::{self, ProjectIdentity};
use serde::Serialize;

use crate::autostart;
use crate::cli::{InitArgs, TuiArgs};
use crate::client::Client;
use crate::client_settings::Config;
use crate::error::{Error, Result};
use crate::output::stage::StageNames;
use crate::output::{self, JsonLayout, JsonOutput, Render, Style, shown_path};
use crate::tui;

/// What a [`Ctx`] needs besides its client, for the closures the TUI calls from its worker thread.
struct Base {
    json: bool,
    dir: PathBuf,
    today: NaiveDate,
    server_is_local: bool,
    style: Style,
}

impl Base {
    fn ctx<'a>(&self, client: &'a Client) -> Ctx<'a> {
        Ctx {
            client,
            json: self.json,
            dir: self.dir.clone(),
            today: self.today,
            style: self.style.clone(),
            server_is_local: self.server_is_local,
        }
    }
}

/// What the TUI needs of a project looked up or created: its id, nothing when there is no
/// project, or the error in words.
fn home_of(result: Result<Project>) -> tui::Home {
    match result {
        Ok(project) => Ok(Some(project.id)),
        Err(err) if err.code() == "no_project" => Ok(None),
        Err(err) => Err(match err.hint() {
            Some(hint) => format!("{}\n{hint}", err.localized()),
            None => err.localized(),
        }),
    }
}

/// Whether the TUI asks to make a project of a directory that is in none: a plain directory,
/// not the home directory or the filesystem root, where a project would be a mistake.
fn should_offer(kind: ProjectKind, root: &Path, home: Option<&Path>) -> bool {
    kind == ProjectKind::Dir && root.parent().is_some() && home != Some(root)
}

/// `nudo stop`: whether a local nudod was running and stopped.
#[derive(Serialize)]
pub(crate) struct Stopped {
    pub(crate) stopped: bool,
}

impl JsonOutput for Stopped {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

pub(crate) struct Ctx<'a> {
    pub(crate) client: &'a Client,
    pub(crate) json: bool,
    pub(crate) dir: PathBuf,
    pub(crate) today: NaiveDate,
    pub(crate) style: Style,
    /// The server runs on this machine, so its paths are local paths.
    pub(crate) server_is_local: bool,
}

impl Ctx<'_> {
    /// Prints `value` as JSON with `--json`, or the human rendering otherwise.
    /// Tasks serialize with their `short_id`, so agents never have to cut IDs by hand.
    fn emit<T: JsonOutput + ?Sized>(
        &self,
        value: &T,
        human: impl FnOnce() -> String,
    ) -> Result<()> {
        output::emit(self.json, value, human)
    }

    /// [`Ctx::emit`] for what a command changed: with a coloured style, a ✓ before the first
    /// line of the human rendering.
    fn confirmed<T: JsonOutput + ?Sized>(
        &self,
        value: &T,
        human: impl FnOnce() -> String,
    ) -> Result<()> {
        self.emit(value, || self.style.confirm(&human()))
    }

    /// [`Ctx::emit`] into `w` instead of stdout.
    fn emit_to<T: JsonOutput + ?Sized>(
        &self,
        w: &mut impl Write,
        value: &T,
        human: impl FnOnce() -> String,
    ) -> Result<()> {
        output::emit_to(w, self.json, value, human)
    }

    fn identity_request(&self) -> Result<ResolveRequest> {
        Ok(ResolveRequest {
            identity: project::resolve(&self.dir)?,
            machine: nudo_core::machine_name(),
            create: true,
        })
    }

    /// The TUI starts on the project of the current directory, if there is one.
    pub(crate) fn tui(&self, config: &Config, args: &TuiArgs) -> Result<()> {
        // Only a person at a terminal is asked, and only when the TUI opens on this directory.
        if !self.json
            && !args.all
            && args.follow.is_none()
            && std::io::stdin().is_terminal()
            && std::io::stdout().is_terminal()
        {
            self.offer_init(&mut std::io::stdin().lock(), &mut std::io::stderr())?;
        }
        let (json, dir, today, server_is_local) = (
            self.json,
            self.dir.clone(),
            self.today,
            self.server_is_local,
        );
        let base = Arc::new(Base {
            json,
            dir,
            today,
            server_is_local,
            style: self.style.clone(),
        });
        let find_home: tui::FindHome = {
            let base = Arc::clone(&base);
            Arc::new(move |client| home_of(base.ctx(client).current_project()))
        };
        // Under `--follow`, a git repo without a project gets one, as in plain `nudo`.
        let places = args.follow.is_some().then(|| -> tui::ResolvePlace {
            Arc::new(move |client, identity| {
                home_of(base.ctx(client).project_for(identity.clone()))
            })
        });
        let follow = args.follow.clone();
        tui::run(self.client, config, find_home, places, args.all, follow)
    }

    /// Before the TUI opens on a plain directory that is in no project, asks whether to make
    /// it one, and does what `nudo init` does on a yes. On a no, or when the question does not
    /// apply, nothing changes and the TUI opens as it would have (ADR 2026-12-20).
    fn offer_init(&self, input: &mut impl BufRead, out: &mut impl Write) -> Result<()> {
        // A directory that cannot be resolved is for the TUI to report: no question.
        let Ok(identity) = project::resolve(&self.dir) else {
            return Ok(());
        };
        // Canonicalized as `resolve` does the root, so the two compare equal on Windows too.
        let home = nudo_core::config::home().and_then(|h| project::canonicalize(&h).ok());
        if !should_offer(identity.kind, &identity.root, home.as_deref()) {
            return Ok(());
        }
        // A project found, an error the TUI shows itself (a moved project comes with its hint
        // to `nudo link`) or any other failure: no question.
        match self.project_for(identity.clone()) {
            Err(err) if err.code() == "no_project" && err.hint().is_none() => {}
            _ => return Ok(()),
        }
        let question = fl!("cli-offer-init", path = shown_path(&identity.root));
        if projects::confirm(input, out, &question)? {
            self.init(&InitArgs { new: false })?;
        }
        Ok(())
    }

    /// The project of the current directory, created when it is a git repo without one.
    fn current_project(&self) -> Result<Project> {
        self.project_for(project::resolve(&self.dir)?)
    }

    /// A repo gets a new project wherever it goes when nothing knows it: a repo keyed by its
    /// path that moved, or one whose remote changed (a rename, another forge). Those must be
    /// caught before that happens, so it is resolved without creating anything first.
    fn project_for(&self, identity: ProjectIdentity) -> Result<Project> {
        let mut request = ResolveRequest {
            identity,
            machine: nudo_core::machine_name(),
            create: true,
        };
        let guarded = request.identity.kind == ProjectKind::Git;
        request.create = !guarded;
        match self.client.resolve(&request) {
            Err(err) if err.code() == "no_project" => {
                if let Some(hint) = self.moved_hint(&request.identity)? {
                    let message = fl!(
                        "cli-no-project-at",
                        path = request.identity.root.display().to_string()
                    );
                    let refused = Error::Refused {
                        code: "no_project",
                        message,
                    };
                    return Err(refused.with_hint(hint));
                }
                if !guarded {
                    return Err(err);
                }
                request.create = true;
                self.client.resolve(&request)
            }
            other => other,
        }
    }

    fn project_names(&self) -> Result<HashMap<ProjectId, String>> {
        Ok(self
            .client
            .projects(None)?
            .into_iter()
            .map(|p| {
                (
                    p.project.id,
                    crate::i18n::project_name(&p.project).into_owned(),
                )
            })
            .collect())
    }

    /// What the text output of tasks needs, with the stage names it was given.
    pub(crate) fn render<'a>(&'a self, stages: &'a StageNames) -> Render<'a> {
        Render {
            today: self.today,
            style: &self.style,
            stages,
        }
    }

    /// What the stages of `tasks` are called in their projects: one `projects()` call, and
    /// none when the output is JSON or no task has a stage.
    fn stage_names(&self, tasks: &[Task]) -> Result<StageNames> {
        if tasks.iter().all(|t| t.stage.is_none()) {
            return Ok(StageNames::default());
        }
        self.all_stage_names()
    }

    /// What the stages of every project are called, for the text output; empty with `--json`.
    fn all_stage_names(&self) -> Result<StageNames> {
        if self.json {
            return Ok(StageNames::default());
        }
        let projects = self.client.projects(None)?;
        Ok(StageNames::from_projects(
            projects.iter().map(|p| &p.project),
        ))
    }

    fn parse_due(&self, input: &str) -> Result<NaiveDate> {
        Ok(nudo_core::due::parse_due(input, self.today)?)
    }

    /// A due date with an optional time, as `add --due` and `edit --due` take it.
    fn parse_due_at(&self, input: &str) -> Result<(NaiveDate, Option<NaiveTime>)> {
        Ok(nudo_core::due::parse_due_at(input, self.today)?)
    }
}

/// Whether the project's key is its path: a plain directory or a repo without a remote.
fn keyed_by_path(identity: &ProjectIdentity) -> bool {
    Path::new(&identity.key) == identity.root
}

/// Not a `Ctx` method: stopping must never auto-start a server first.
pub(crate) fn stop(config: &Config, client: &Client, json: bool, style: &Style) -> Result<()> {
    let stopped = autostart::stop_server(config, client)?;
    output::emit(json, &Stopped { stopped }, || {
        let text = output::stopped(stopped, config.server());
        // Only stopping something changed anything.
        if stopped { style.confirm(&text) } else { text }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx<'a>(client: &'a Client, dir: &Path) -> Ctx<'a> {
        Ctx {
            client,
            json: false,
            dir: dir.to_path_buf(),
            today: NaiveDate::from_ymd_opt(2026, 12, 20).unwrap(),
            style: Style::plain(),
            server_is_local: true,
        }
    }

    /// A temporary directory outside any git repo, with the name the system gives it.
    fn plain_dir() -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let dir = project::canonicalize(tmp.path()).unwrap();
        (tmp, dir)
    }

    #[test]
    fn only_a_plain_directory_that_is_not_home_or_root_is_offered_a_project() {
        let dir = Path::new("/work/notes");
        let home = Path::new("/home/me");
        assert!(should_offer(ProjectKind::Dir, dir, Some(home)));
        assert!(should_offer(ProjectKind::Dir, dir, None));
        assert!(should_offer(
            ProjectKind::Dir,
            Path::new("/tmp"),
            Some(home)
        ));
        assert!(!should_offer(ProjectKind::Dir, home, Some(home)));
        assert!(!should_offer(ProjectKind::Dir, Path::new("/"), Some(home)));
        assert!(!should_offer(ProjectKind::Git, dir, Some(home)));
    }

    #[test]
    fn home_is_compared_as_resolve_spells_a_root() {
        let (_tmp, dir) = plain_dir();
        let identity = project::resolve(&dir).unwrap();
        let home = project::canonicalize(&dir).unwrap();
        assert_eq!(identity.root, home);
        assert!(!should_offer(identity.kind, &identity.root, Some(&home)));
    }

    #[test]
    fn a_directory_that_cannot_be_resolved_is_not_asked() {
        let client = crate::client::tests::nudod();
        let (_tmp, dir) = plain_dir();
        let mut out = Vec::new();
        ctx(&client, &dir.join("gone"))
            .offer_init(&mut &b"y\n"[..], &mut out)
            .unwrap();
        assert!(out.is_empty(), "{out:?}");
    }

    #[test]
    fn a_yes_makes_the_directory_a_project() {
        let client = crate::client::tests::nudod();
        let (_tmp, dir) = plain_dir();
        let ctx = ctx(&client, &dir);
        let mut out = Vec::new();
        ctx.offer_init(&mut &b"y\n"[..], &mut out).unwrap();
        let asked = String::from_utf8(out).unwrap();
        assert!(
            asked.contains("Create a project in this folder? [y/N]"),
            "{asked}"
        );
        assert!(asked.contains(&dir.display().to_string()), "{asked}");
        let project = ctx.current_project().unwrap();
        assert_eq!(project.kind, ProjectKind::Dir);
        // Once it is a project, nothing more is asked.
        let mut out = Vec::new();
        ctx.offer_init(&mut &b"y\n"[..], &mut out).unwrap();
        assert!(out.is_empty(), "{out:?}");
    }

    #[test]
    fn anything_but_a_yes_leaves_the_directory_without_a_project() {
        let client = crate::client::tests::nudod();
        let (_tmp, dir) = plain_dir();
        let ctx = ctx(&client, &dir);
        for answer in [&b"\n"[..], b"n\n", b""] {
            let mut out = Vec::new();
            ctx.offer_init(&mut &answer[..], &mut out).unwrap();
            assert!(String::from_utf8_lossy(&out).contains("[y/N]"));
            let err = ctx.current_project().unwrap_err();
            assert_eq!(err.code(), "no_project");
        }
    }

    #[test]
    fn a_subdirectory_of_a_project_is_not_asked() {
        let client = crate::client::tests::nudod();
        let (_tmp, dir) = plain_dir();
        ctx(&client, &dir)
            .offer_init(&mut &b"y\n"[..], &mut Vec::new())
            .unwrap();
        let sub = dir.join("sub");
        std::fs::create_dir(&sub).unwrap();
        let mut out = Vec::new();
        ctx(&client, &sub)
            .offer_init(&mut &b"y\n"[..], &mut out)
            .unwrap();
        assert!(out.is_empty(), "{out:?}");
    }
}
