mod backup;
pub(crate) mod config;
mod projects;
pub(crate) mod standup;
mod tasks;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::NaiveDate;
use nudo_core::api::ResolveRequest;
use nudo_core::model::{Project, ProjectKind};
use nudo_core::project::{self, ProjectIdentity};
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::autostart;
use crate::client::Client;
use crate::client_settings::Config;
use crate::failure::{Failure, Result};
use crate::output::Style;
use crate::tui;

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
    fn emit<T: Serialize>(&self, value: &T, human: impl FnOnce() -> String) {
        if self.json {
            println!(
                "{}",
                serde_json::to_string_pretty(value).expect("API values always serialize")
            );
        } else {
            println!("{}", human());
        }
    }

    fn identity_request(&self) -> Result<ResolveRequest> {
        Ok(ResolveRequest {
            identity: project::resolve(&self.dir)?,
            machine: nudo_core::machine_name(),
            create: true,
        })
    }

    /// The TUI starts on the project of the current directory, if there is one.
    pub(crate) fn tui(&self, config: &Config, all: bool, follow: Option<PathBuf>) -> Result<()> {
        let (json, dir, today, server_is_local) = (
            self.json,
            self.dir.clone(),
            self.today,
            self.server_is_local,
        );
        let find_home: tui::FindHome = Arc::new(move |client| {
            let ctx = Ctx {
                client,
                json,
                dir: dir.clone(),
                today,
                style: Style::detect(),
                server_is_local,
            };
            match ctx.current_project() {
                Ok(project) => Ok(Some(project.id)),
                Err(f) if f.code == "no_project" => Ok(None),
                Err(f) => Err(match &f.hint {
                    Some(hint) => format!("{}\n{hint}", f.text()),
                    None => f.text().to_string(),
                }),
            }
        });
        Ok(tui::run(self.client, config, find_home, all, follow)?)
    }

    /// A repo keyed by its path gets a new project wherever it goes, so one that moved must
    /// be caught before that happens: it is resolved without creating anything first.
    fn current_project(&self) -> Result<Project> {
        let mut request = self.identity_request()?;
        let guarded = request.identity.kind == ProjectKind::Git && keyed_by_path(&request.identity);
        request.create = !guarded;
        match self.client.resolve(&request) {
            Err(err) if err.code() == "no_project" => {
                if let Some(hint) = self.moved_hint(&request.identity) {
                    let message = fl!(
                        "cli-no-project-at",
                        path = request.identity.root.display().to_string()
                    );
                    return Err(Failure::new("no_project", message).with_hint(hint));
                }
                if !guarded {
                    return Err(err.into());
                }
                request.create = true;
                Ok(self.client.resolve(&request)?)
            }
            other => Ok(other?),
        }
    }

    fn project_names(&self) -> Result<HashMap<Uuid, String>> {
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

    fn parse_due(&self, input: &str) -> Result<NaiveDate> {
        Ok(nudo_core::due::parse_due(input, self.today)?)
    }
}

/// Whether the project's key is its path: a plain directory or a repo without a remote.
fn keyed_by_path(identity: &ProjectIdentity) -> bool {
    Path::new(&identity.key) == identity.root
}

/// Not a `Ctx` method: stopping must never auto-start a server first.
pub(crate) fn stop(config: &Config, client: &Client, json: bool) -> Result<()> {
    let stopped = autostart::stop_server(config, client)?;
    if json {
        println!("{}", json!({ "stopped": stopped }));
    } else if stopped {
        println!("{}", fl!("cli-stopped", server = config.server()));
    } else {
        println!("{}", fl!("cli-not-running", server = config.server()));
    }
    Ok(())
}
