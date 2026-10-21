mod backup;
pub(crate) mod config;
mod projects;
mod tasks;

use std::collections::HashMap;
use std::path::PathBuf;

use chrono::NaiveDate;
use nudo_core::model::{Project, ProjectSummary};
use nudo_core::project::{self, ProjectIdentity};
use serde::Serialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::autostart;
use crate::client::Client;
use crate::config::Config;
use crate::failure::{Failure, Result};
use crate::output::{Style, short_id};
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
    /// Tasks in JSON output get a `short_id`, so agents never have to cut IDs by hand.
    fn emit<T: Serialize>(&self, value: &T, human: impl FnOnce() -> String) {
        if self.json {
            let mut value = serde_json::to_value(value).expect("API values always serialize");
            add_short_ids(&mut value);
            println!(
                "{}",
                serde_json::to_string_pretty(&value).expect("JSON values always serialize")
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
        tui::run(self.client, config, home, all).map_err(|e| Failure::new("tui", e))
    }

    fn current_project(&self) -> Result<Project> {
        let (_, body) = self.identity_request()?;
        Ok(self.client.post("/projects/resolve", &body)?)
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

/// Adds `short_id` next to the `id` of every task found in `value` (tasks are the
/// objects that have both `id` and `project_id`).
fn add_short_ids(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(add_short_ids),
        Value::Object(map) => {
            let short = match (map.get("id"), map.get("project_id")) {
                (Some(Value::String(id)), Some(_)) => {
                    Uuid::parse_str(id).ok().map(|id| short_id(&id))
                }
                _ => None,
            };
            if let Some(short) = short {
                map.insert("short_id".into(), Value::String(short));
            }
            map.values_mut().for_each(add_short_ids);
        }
        _ => {}
    }
}

/// Not a `Ctx` method: stopping must never auto-start a server first.
pub(crate) fn stop(config: &Config, client: &Client, json: bool) -> Result<()> {
    let stopped = autostart::stop_server(config, client).map_err(|e| Failure::new("stop", e))?;
    if json {
        println!("{}", json!({ "stopped": stopped }));
    } else if stopped {
        println!("Stopped nudod at {}", config.server());
    } else {
        println!("nudod is not running at {}", config.server());
    }
    Ok(())
}
