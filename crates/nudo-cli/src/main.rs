mod autostart;
mod client;
mod cloud;
mod config;
mod output;
mod settings;
mod tui;

use std::collections::HashMap;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

use chrono::{Local, NaiveDate, Utc};
use clap::{ArgGroup, Args, Parser, Subcommand};
use nudo_core::model::{
    Completion, InitOutcome, NewTask, Project, ProjectKind, ProjectSummary, Task, TaskPatch,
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

    /// Open on every project (in the TUI, the All view; otherwise like `ls --all`).
    #[arg(short, long)]
    all: bool,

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
        #[arg(short, long, allow_hyphen_values = true)]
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
        /// When it was done: yesterday, 2026-10-18, "2026-10-18 21:30", RFC 3339… (default: now).
        #[arg(long, value_name = "WHEN")]
        at: Option<String>,
    },
    /// Mark tasks as not done.
    Undo {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Change a task.
    Edit {
        id: String,
        #[arg(short, long, allow_hyphen_values = true)]
        title: Option<String>,
        /// New due date (see `add --due`).
        #[arg(short, long, conflicts_with = "no_due")]
        due: Option<String>,
        /// Remove the due date.
        #[arg(long)]
        no_due: bool,
        /// Replace the notes.
        #[arg(short, long, allow_hyphen_values = true)]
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
    /// Open the terminal UI (the default when nudo runs in a terminal with no command).
    Tui {
        /// Open on every project (the All view).
        #[arg(short, long)]
        all: bool,
    },
    /// Take a backup now and show where backups go.
    Backup {
        /// Only show the status, without taking a backup.
        #[arg(long)]
        status: bool,
    },
    /// Show or change settings (`nudo config set backup.dir ~/Dropbox/nudo`).
    Config {
        #[command(subcommand)]
        action: Option<ConfigAction>,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Print the value of a key.
    Get { key: String },
    /// Set a key, e.g. `backup.dir`, `backup.keep`, `server`.
    Set { key: String, value: String },
    /// Remove a key, going back to its default.
    Unset { key: String },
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
    if cli.all && !matches!(cli.command, None | Some(Command::Tui { .. })) {
        return Err(Failure::new(
            "usage",
            "--all goes alone or with `tui`; for a listing use `nudo ls --all`",
        ));
    }
    let client = Client::new(&config);
    match cli.command {
        Some(Command::Stop) => return stop(&config, &client, cli.json),
        Some(Command::Config { action }) => return config_cmd(action, &config, &client, cli.json),
        _ => {}
    }
    autostart::ensure_server(&config, &client).map_err(|e| Failure::new("transport", e))?;
    let ctx = Ctx {
        client,
        json: cli.json,
        dir,
        today: Local::now().date_naive(),
        style: Style::detect(),
        server_is_local: autostart::is_local(&config.server),
    };

    match cli.command {
        // In a terminal, no command opens the TUI; otherwise (pipes, scripts, --json) list.
        None if !cli.json && std::io::stdout().is_terminal() && std::io::stdin().is_terminal() => {
            ctx.tui(&config, cli.all)
        }
        Some(Command::Tui { all }) => ctx.tui(&config, all || cli.all),
        None if cli.all => ctx.ls(&LsArgs {
            all: true,
            ..Default::default()
        }),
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
        Some(Command::Done { ids, at }) => ctx.complete(&ids, at),
        Some(Command::Undo { ids }) => ctx.toggle(&ids, "uncomplete", None),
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
        Some(Command::Backup { status }) => ctx.backup(status),
        Some(Command::Stop | Command::Config { .. }) => unreachable!("handled before autostart"),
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

/// Not a `Ctx` method: settings must be readable and fixable even when the server
/// cannot start (e.g. because of a bad setting).
fn config_cmd(
    action: Option<ConfigAction>,
    config: &Config,
    client: &Client,
    json: bool,
) -> Result<()> {
    let fail = |e: String| Failure::new("config", e);
    let changed_key = match action {
        None => {
            let (path, content) = settings::show().map_err(fail)?;
            if json {
                println!("{}", json!({ "path": path, "content": content }));
            } else if content.trim().is_empty() {
                println!("{} is empty or missing. Keys:", path.display());
                println!("{}", settings::key_list());
            } else {
                println!("# {}\n{}", path.display(), content.trim_end());
            }
            return Ok(());
        }
        Some(ConfigAction::Get { key }) => {
            // Client keys report what nudo uses, which may come from the environment
            // or a default rather than the file.
            let file_value = settings::get(&key).map_err(fail)?;
            let (value, source) = match config.effective(&key) {
                Some((value, source)) => (value, Some(source)),
                None => (file_value, None),
            };
            if json {
                let source = source.map(config::Source::as_str);
                println!(
                    "{}",
                    json!({ "key": key, "value": value, "source": source })
                );
            } else {
                match (value, source) {
                    (None, _) => println!("(not set)"),
                    (Some(value), Some(config::Source::Env)) => {
                        println!("{value} (from NUDO_{})", key.to_uppercase())
                    }
                    (Some(value), Some(config::Source::Default)) => {
                        println!("{value} (default)")
                    }
                    (Some(value), _) => println!("{value}"),
                }
            }
            return Ok(());
        }
        Some(ConfigAction::Set { key, value }) => {
            settings::set(&key, &value).map_err(fail)?;
            key
        }
        Some(ConfigAction::Unset { key }) => {
            settings::unset(&key).map_err(fail)?;
            key
        }
    };

    let mut note = None;
    if settings::is_server_key(&changed_key) {
        if autostart::is_local(&config.server) {
            // Restart a running local server so it reads the new setting.
            let was_running = autostart::stop_server(config, client).map_err(fail)?;
            if was_running {
                autostart::ensure_server(config, client).map_err(fail)?;
                note = Some("Restarted the local nudod to apply it.".to_string());
            }
        } else {
            note = Some(format!(
                "Note: {changed_key} is read by nudod, which runs at {}; set it there.",
                config.server
            ));
        }
    }
    if json {
        println!("{}", json!({ "key": changed_key, "note": note }));
    } else {
        println!("Saved {changed_key}.");
        if let Some(note) = note {
            println!("{note}");
        }
    }
    Ok(())
}

fn human_size(bytes: u64) -> String {
    match bytes {
        b if b < 1024 => format!("{b} B"),
        b if b < 1024 * 1024 => format!("{} KB", b / 1024),
        b => format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)),
    }
}

struct Ctx {
    client: Client,
    json: bool,
    dir: PathBuf,
    today: NaiveDate,
    style: Style,
    /// The server runs on this machine, so its paths are local paths.
    server_is_local: bool,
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

    /// The TUI starts on the project of the current directory, if there is one.
    fn tui(&self, config: &Config, all: bool) -> Result<()> {
        let home = match self.current_project() {
            Ok(project) => Some(project.id),
            Err(f) if f.code == "no_project" => None,
            Err(f) => return Err(f),
        };
        tui::run(&self.client, config, home, all).map_err(|e| Failure::new("tui", e))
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

    fn complete(&self, ids: &[String], at: Option<String>) -> Result<()> {
        let completed_at = at
            .map(|at| nudo_core::due::parse_done_at(&at, &Local::now()))
            .transpose()?;
        self.toggle(
            ids,
            "complete",
            completed_at.map(|at| Completion {
                completed_at: Some(at),
            }),
        )
    }

    /// `action` is `complete` or `uncomplete`; `body` is sent only when given.
    fn toggle(&self, ids: &[String], action: &str, body: Option<Completion>) -> Result<()> {
        let mut tasks = Vec::new();
        for id in ids {
            let path = format!("/tasks/{id}/{action}");
            let task: Task = match &body {
                Some(body) => self.client.post(&path, body)?,
                None => self.client.post_empty(&path)?,
            };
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

    fn backup(&self, status_only: bool) -> Result<()> {
        let snapshot: Option<Value> = if status_only {
            None
        } else {
            Some(self.client.post_empty("/backup").map_err(|f| {
                Failure::from(f).hint_if(
                    "invalid",
                    "enable them with `nudo config set backup.enabled true`",
                )
            })?)
        };
        let status: Value = self.client.get("/backup", &[])?;

        let dir = status["dir"].as_str().map(PathBuf::from);
        // The server's paths are paths on this machine only if it runs here and not in a
        // container (where the folder would be e.g. `/backups`, missing on this machine).
        let local_paths = self.server_is_local && dir.as_ref().is_some_and(|d| d.exists());
        let folders = match (&dir, std::env::var_os("HOME")) {
            (Some(_), Some(home)) if local_paths => cloud::detect(std::path::Path::new(&home)),
            _ => Vec::new(),
        };
        let synced = match &dir {
            Some(dir) if local_paths => Some(cloud::is_synced(dir, &folders)),
            _ => None,
        };

        if self.json {
            let folders: Vec<_> = folders
                .iter()
                .map(|f| json!({ "path": f.path, "label": f.label }))
                .collect();
            self.emit(
                &json!({ "snapshot": snapshot, "status": status, "synced": synced, "cloud_folders": folders }),
                String::new,
            );
            return Ok(());
        }

        let Some(dir) = dir else {
            println!(
                "Backups are disabled. Turn them on with `nudo config set backup.enabled true`."
            );
            return Ok(());
        };
        let show = |p: &std::path::Path| {
            if local_paths {
                nudo_core::config::tilde(p)
            } else {
                p.display().to_string()
            }
        };
        if let Some(snapshot) = &snapshot {
            let path = snapshot["path"].as_str().unwrap_or_default();
            let size = snapshot["size"].as_u64().unwrap_or_default();
            println!(
                "Saved {} ({})",
                show(std::path::Path::new(path)),
                human_size(size)
            );
        }
        println!("Folder   {}", show(&dir));
        println!(
            "Kept     {} (the {} most recent + one a day for {} days)",
            status["count"], status["keep"], status["days"]
        );
        if let Some(latest) = status["latest"]["taken_at"].as_str()
            && let Ok(at) = latest.parse::<chrono::DateTime<Utc>>()
        {
            println!(
                "Latest   {}",
                at.with_timezone(&Local).format("%Y-%m-%d %H:%M")
            );
        }
        if let Some(error) = status["last_error"].as_str() {
            println!("{}", self.style.bold(&format!("Last error: {error}")));
        }

        if synced == Some(false) {
            println!();
            if folders.is_empty() {
                println!("These copies are only on this disk. To keep them elsewhere, point");
                println!("backup.dir at a folder that is synced or backed up:");
                println!("  nudo config set backup.dir <folder>");
            } else {
                println!("These copies are only on this disk. Folders synced to the cloud here:");
                let width = folders
                    .iter()
                    .map(|f| show(&f.path).chars().count())
                    .max()
                    .unwrap_or(0);
                for f in &folders {
                    println!("  {:<width$}  {}", show(&f.path), self.style.dim(&f.label));
                }
                println!("To use one: nudo config set backup.dir \"<folder>/nudo\"");
            }
        }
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
