mod autostart;
mod client;
mod config;
mod output;

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use chrono::{Local, NaiveDate, Utc};
use clap::{ArgGroup, Args, Parser, Subcommand};
use nudo_core::model::{
    InitOutcome, NewTask, Project, ProjectKind, ProjectSummary, Task, TaskPatch,
};
use nudo_core::project::{self, ProjectIdentity};
use serde::Serialize;
use serde_json::{Value, json};
use uuid::Uuid;

use client::{Client, ClientError};
use config::Config;
use output::{Style, short_id};

/// Tasks anchored to each repo or directory.
#[derive(Parser)]
#[command(name = "nudo", version)]
struct Cli {
    /// Print JSON instead of text (for scripts and agents).
    #[arg(long, global = true)]
    json: bool,

    /// Run as if nudo was started in this directory.
    #[arg(short = 'C', global = true, value_name = "DIR")]
    dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Make this directory a project (git repos are projects already).
    Init,
    /// Add a task to the current project.
    Add {
        /// Task title (several words are joined).
        #[arg(required = true, num_args = 1..)]
        title: Vec<String>,
        /// Due date: today, tomorrow, friday, +3d, 2026-10-20… (Spanish works too).
        #[arg(short, long)]
        due: Option<String>,
        /// Notes, in Markdown.
        #[arg(short, long)]
        notes: Option<String>,
        /// Add as a subtask of this task.
        #[arg(short, long, value_name = "ID")]
        parent: Option<String>,
        /// Add to the inbox instead of the current project.
        #[arg(long, conflicts_with = "parent")]
        inbox: bool,
    },
    /// List tasks of the current project.
    Ls(LsArgs),
    /// Show a task with its notes and subtasks.
    Show { id: String },
    /// Mark tasks as done.
    Done {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Mark tasks as not done.
    Undo {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Change a task.
    Edit {
        id: String,
        #[arg(short, long)]
        title: Option<String>,
        /// New due date (see `add --due`).
        #[arg(short, long, conflicts_with = "no_due")]
        due: Option<String>,
        /// Remove the due date.
        #[arg(long)]
        no_due: bool,
        /// Replace the notes.
        #[arg(short, long)]
        notes: Option<String>,
    },
    /// Delete tasks (and their subtasks).
    Rm {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// List projects with their open task count.
    Projects,
    /// Search titles and notes in every project.
    Search {
        #[arg(required = true, num_args = 1..)]
        query: Vec<String>,
    },
    /// Dump every project and task as JSON.
    Export,
    /// Stop the local server (it starts again on the next command).
    Stop,
}

#[derive(Args, Default)]
#[command(group(ArgGroup::new("due_filter").args(["today", "overdue", "upcoming", "no_date"])))]
struct LsArgs {
    /// Every project, not just the current one.
    #[arg(short, long)]
    all: bool,
    /// Only tasks due today.
    #[arg(long)]
    today: bool,
    /// Only overdue tasks.
    #[arg(long)]
    overdue: bool,
    /// Only tasks due after today.
    #[arg(long)]
    upcoming: bool,
    /// Only tasks without a due date.
    #[arg(long)]
    no_date: bool,
    /// Completed tasks instead of open ones.
    #[arg(long)]
    done: bool,
}

/// An error to report to the user, with an optional hint on how to fix it.
struct Failure {
    code: String,
    message: String,
    hint: Option<String>,
}

impl Failure {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Failure {
            code: code.into(),
            message: message.into(),
            hint: None,
        }
    }

    fn hint_if(mut self, code: &str, hint: &str) -> Self {
        if self.code == code {
            self.hint = Some(hint.into());
        }
        self
    }
}

impl From<ClientError> for Failure {
    fn from(err: ClientError) -> Self {
        Failure::new(err.code(), err.to_string())
    }
}

impl From<nudo_core::Error> for Failure {
    fn from(err: nudo_core::Error) -> Self {
        Failure::new(err.code(), err.to_string())
    }
}

type Result<T> = std::result::Result<T, Failure>;

const NO_PROJECT_ADD_HINT: &str =
    "run `nudo init` to make this directory a project, or use `--inbox`";
const NO_PROJECT_LS_HINT: &str =
    "run `nudo init` to make this directory a project, or use `nudo ls --all`";

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.json;
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            if json {
                let body =
                    json!({ "error": failure.message, "code": failure.code, "hint": failure.hint });
                eprintln!("{body}");
            } else {
                eprintln!("error: {}", failure.message);
                if let Some(hint) = failure.hint {
                    eprintln!("hint: {hint}");
                }
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let config = Config::load().map_err(|e| Failure::new("config", e))?;
    let dir = match cli.dir {
        Some(dir) => dir,
        None => std::env::current_dir().map_err(|e| Failure::new("io", e.to_string()))?,
    };
    let client = Client::new(&config);
    if let Some(Command::Stop) = cli.command {
        return stop(&config, &client, cli.json);
    }
    autostart::ensure_server(&config, &client).map_err(|e| Failure::new("transport", e))?;
    let ctx = Ctx {
        client,
        json: cli.json,
        dir,
        today: Local::now().date_naive(),
        style: Style::detect(),
    };

    match cli.command {
        // The TUI will live here; until then, list the current project (or everything).
        None => match ctx.ls(&LsArgs::default()) {
            Err(f) if f.code == "no_project" => ctx.ls(&LsArgs {
                all: true,
                ..Default::default()
            }),
            other => other,
        },
        Some(Command::Init) => ctx.init(),
        Some(Command::Add {
            title,
            due,
            notes,
            parent,
            inbox,
        }) => ctx.add(title.join(" "), due, notes, parent, inbox),
        Some(Command::Ls(args)) => ctx.ls(&args),
        Some(Command::Show { id }) => ctx.show(&id),
        Some(Command::Done { ids }) => ctx.toggle(&ids, "complete"),
        Some(Command::Undo { ids }) => ctx.toggle(&ids, "uncomplete"),
        Some(Command::Edit {
            id,
            title,
            due,
            no_due,
            notes,
        }) => ctx.edit(&id, title, due, no_due, notes),
        Some(Command::Rm { ids }) => ctx.rm(&ids),
        Some(Command::Projects) => ctx.projects(),
        Some(Command::Search { query }) => ctx.search(&query.join(" ")),
        Some(Command::Export) => ctx.export(),
        Some(Command::Stop) => unreachable!("handled before autostart"),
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
fn stop(config: &Config, client: &Client, json: bool) -> Result<()> {
    let stopped = autostart::stop_server(config, client).map_err(|e| Failure::new("stop", e))?;
    if json {
        println!("{}", json!({ "stopped": stopped }));
    } else if stopped {
        println!("Stopped nudod at {}", config.server);
    } else {
        println!("nudod is not running at {}", config.server);
    }
    Ok(())
}

struct Ctx {
    client: Client,
    json: bool,
    dir: PathBuf,
    today: NaiveDate,
    style: Style,
}

impl Ctx {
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

    fn init(&self) -> Result<()> {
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

    fn add(
        &self,
        title: String,
        due: Option<String>,
        notes: Option<String>,
        parent: Option<String>,
        inbox: bool,
    ) -> Result<()> {
        let due_date = due.map(|d| self.parse_due(&d)).transpose()?;
        let (project_id, parent_id) = if inbox {
            let inbox: Project = self.client.get("/projects/inbox", &[])?;
            (inbox.id, None)
        } else if let Some(parent) = parent {
            let parent: Task = self.client.get(&format!("/tasks/{parent}"), &[])?;
            (parent.project_id, Some(parent.id))
        } else {
            let project = self
                .current_project()
                .map_err(|f| f.hint_if("no_project", NO_PROJECT_ADD_HINT))?;
            (project.id, None)
        };

        let task: Task = self.client.post(
            "/tasks",
            &NewTask {
                project_id,
                parent_id,
                title,
                notes_md: notes.unwrap_or_default(),
                due_date,
            },
        )?;
        self.emit(&task, || {
            output::task_line(&task, self.today, 0, &self.style)
        });
        Ok(())
    }

    fn ls(&self, args: &LsArgs) -> Result<()> {
        let mut query = vec![(
            "status",
            if args.done { "completed" } else { "open" }.to_string(),
        )];
        let due = [
            (args.today, "today"),
            (args.overdue, "overdue"),
            (args.upcoming, "upcoming"),
            (args.no_date, "no_date"),
        ]
        .into_iter()
        .find_map(|(on, name)| on.then_some(name));
        if let Some(due) = due {
            query.push(("due", due.to_string()));
            query.push(("today", self.today.to_string()));
        }

        let header = if args.all {
            None
        } else {
            let project = self
                .current_project()
                .map_err(|f| f.hint_if("no_project", NO_PROJECT_LS_HINT))?;
            query.push(("project_id", project.id.to_string()));
            Some(project.name)
        };

        let tasks: Vec<Task> = self.client.get("/tasks", &query)?;
        let names = match header {
            Some(_) => None,
            None if self.json => None,
            None => Some(self.project_names()?),
        };
        self.emit(&tasks, || {
            let list = output::task_list(&tasks, self.today, names.as_ref(), &self.style);
            match &header {
                Some(name) => format!("{}\n{list}", self.style.bold(name)),
                None => list,
            }
        });
        Ok(())
    }

    fn show(&self, id: &str) -> Result<()> {
        let task: Task = self.client.get(&format!("/tasks/{id}"), &[])?;
        let query = [
            ("project_id", task.project_id.to_string()),
            ("status", "all".to_string()),
        ];
        let subtasks: Vec<Task> = self
            .client
            .get::<Vec<Task>>("/tasks", &query)?
            .into_iter()
            .filter(|t| t.parent_id == Some(task.id))
            .collect();

        if self.json {
            self.emit(&json!({ "task": task, "subtasks": subtasks }), String::new);
            return Ok(());
        }
        let names = self.project_names()?;
        let project = names.get(&task.project_id).map_or("?", String::as_str);
        println!(
            "{}",
            output::task_detail(&task, project, &subtasks, self.today, &self.style)
        );
        Ok(())
    }

    /// `action` is `complete` or `uncomplete`.
    fn toggle(&self, ids: &[String], action: &str) -> Result<()> {
        let mut tasks = Vec::new();
        for id in ids {
            let task: Task = self.client.post_empty(&format!("/tasks/{id}/{action}"))?;
            if !self.json {
                println!("{}", output::task_line(&task, self.today, 0, &self.style));
            }
            tasks.push(task);
        }
        if self.json {
            self.emit(&tasks, String::new);
        }
        Ok(())
    }

    fn edit(
        &self,
        id: &str,
        title: Option<String>,
        due: Option<String>,
        no_due: bool,
        notes: Option<String>,
    ) -> Result<()> {
        let due_date = if no_due {
            Some(None)
        } else {
            due.map(|d| self.parse_due(&d).map(Some)).transpose()?
        };
        if title.is_none() && notes.is_none() && due_date.is_none() {
            return Err(Failure::new(
                "invalid",
                "nothing to change: use --title, --due, --no-due or --notes",
            ));
        }
        let patch = TaskPatch {
            title,
            notes_md: notes,
            due_date,
        };
        let task: Task = self.client.patch(&format!("/tasks/{id}"), &patch)?;
        self.emit(&task, || {
            output::task_line(&task, self.today, 0, &self.style)
        });
        Ok(())
    }

    fn rm(&self, ids: &[String]) -> Result<()> {
        let mut deleted = Vec::new();
        for id in ids {
            let task: Task = self.client.get(&format!("/tasks/{id}"), &[])?;
            self.client.delete(&format!("/tasks/{}", task.id))?;
            if !self.json {
                println!(
                    "Deleted {} {}",
                    self.style.dim(&short_id(&task.id)),
                    task.title
                );
            }
            deleted.push(task);
        }
        if self.json {
            self.emit(&json!({ "deleted": deleted }), String::new);
        }
        Ok(())
    }

    fn projects(&self) -> Result<()> {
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

    fn search(&self, query: &str) -> Result<()> {
        let tasks: Vec<Task> = self.client.get("/search", &[("q", query.to_string())])?;
        if self.json {
            self.emit(&tasks, String::new);
            return Ok(());
        }
        let names = self.project_names()?;
        println!(
            "{}",
            output::task_list(&tasks, self.today, Some(&names), &self.style)
        );
        Ok(())
    }

    fn export(&self) -> Result<()> {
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
