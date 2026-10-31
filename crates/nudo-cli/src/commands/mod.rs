mod backup;
pub(crate) mod config;
mod projects;
mod tasks;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use nudo_core::model::{Project, ProjectKind, ProjectSummary};
use nudo_core::project::{self, ProjectIdentity};
use serde::Serialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::autostart;
use crate::client::Client;
use crate::config::Config;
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

    fn identity_request(&self) -> Result<(ProjectIdentity, Value)> {
        let identity = project::resolve(&self.dir)?;
        let mut body = serde_json::to_value(&identity).expect("identity serializes");
        body["machine"] = Value::String(nudo_core::machine_name());
        Ok((identity, body))
    }

    /// The TUI starts on the project of the current directory, if there is one.
    pub(crate) fn tui(&self, config: &Config, all: bool) -> Result<()> {
        let home = match self.current_project() {
            Ok(project) => Some(project.id),
            Err(f) if f.code == "no_project" => None,
            Err(f) => return Err(f),
        };
        Ok(tui::run(self.client, config, home, all)?)
    }

    /// A repo keyed by its path gets a new project wherever it goes, so one that moved must
    /// be caught before that happens: it is resolved without creating anything first.
    fn current_project(&self) -> Result<Project> {
        let (identity, mut body) = self.identity_request()?;
        let guarded = identity.kind == ProjectKind::Git && keyed_by_path(&identity);
        if guarded {
            body["create"] = Value::Bool(false);
        }
        match self.client.post("/projects/resolve", &body) {
            Err(err) if err.code() == "no_project" => {
                if let Some(hint) = self.moved_hint(&identity) {
                    let message = format!("no project at '{}'", identity.root.display());
                    return Err(Failure::new("no_project", message).with_hint(hint));
                }
                if !guarded {
                    return Err(err.into());
                }
                body["create"] = Value::Bool(true);
                Ok(self.client.post("/projects/resolve", &body)?)
            }
            other => Ok(other?),
        }
    }

    fn project_names(&self) -> Result<HashMap<Uuid, String>> {
        let projects: Vec<ProjectSummary> = self.client.get("/projects", &[])?;
        Ok(projects
            .into_iter()
            .map(|p| (p.project.id, p.project.name))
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
        println!("Stopped nudod at {}", config.server());
    } else {
        println!("nudod is not running at {}", config.server());
    }
    Ok(())
}
