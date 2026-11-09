use std::path::PathBuf;

use clap::{ArgGroup, Args, Parser, Subcommand};

/// Tasks anchored to each repo or directory.
#[derive(Parser)]
#[command(name = "nudo", version = nudo_core::VERSION)]
pub(crate) struct Cli {
    /// Print JSON instead of text (for scripts and agents).
    #[arg(long, global = true)]
    pub(crate) json: bool,

    /// Run as if nudo was started in this directory.
    #[arg(short = 'C', global = true, value_name = "DIR")]
    pub(crate) dir: Option<PathBuf>,

    /// Open on every project (in the TUI, the All view; otherwise like `ls --all`).
    #[arg(short, long)]
    pub(crate) all: bool,

    /// In the TUI, open the project of the directory written in FILE whenever it changes,
    /// and make it the home project (for a terminal multiplexer that knows where its user
    /// is).
    #[arg(long, value_name = "FILE")]
    pub(crate) follow: Option<PathBuf>,

    #[command(subcommand)]
    pub(crate) command: Option<Command>,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Make this directory a project (git repos are projects already).
    Init {
        /// Create a new project even if this looks like an existing one that moved.
        #[arg(long)]
        new: bool,
    },
    /// Point a project whose directory moved to this directory, or attach a project that
    /// has no path on this machine (made on another) to it.
    Link {
        /// Project name or id.
        project: String,
        /// The old path, if the project has several that no longer exist.
        #[arg(long, value_name = "PATH")]
        from: Option<PathBuf>,
    },
    /// Rename the current project, or the one given with --project.
    Rename {
        /// New name (several words are joined).
        #[arg(required = true, num_args = 1..)]
        name: Vec<String>,
        /// Project to rename: its name or id, instead of the current one.
        #[arg(short, long)]
        project: Option<String>,
    },
    /// Add a task to the current project.
    Add {
        /// Task title (several words are joined).
        #[arg(required = true, num_args = 1..)]
        title: Vec<String>,
        /// Due date: today, tomorrow, yesterday, friday, +3d, -1, 2026-10-20… (Spanish works too).
        #[arg(short, long, allow_hyphen_values = true)]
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
        #[arg(short, long, conflicts_with = "no_due", allow_hyphen_values = true)]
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
    /// Show yesterday's, today's and tomorrow's tasks, for a standup.
    Standup {
        /// Project names or ids; every project if none.
        projects: Vec<String>,
    },
    /// List projects with their open task count.
    Projects {
        /// Also show each project's paths on this machine.
        #[arg(long)]
        paths: bool,
    },
    /// Search titles and notes; every project, open and completed, by default.
    Search {
        #[arg(required = true, num_args = 1..)]
        query: Vec<String>,
        /// Only the current project.
        #[arg(long)]
        here: bool,
        /// Only open tasks.
        #[arg(long, conflicts_with = "done")]
        open: bool,
        /// Only completed tasks.
        #[arg(long)]
        done: bool,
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
        /// Open the project of the directory written in FILE whenever it changes, and make
        /// it the home project.
        #[arg(long, value_name = "FILE")]
        follow: Option<PathBuf>,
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
pub(crate) enum ConfigAction {
    /// Print the value of a key.
    Get { key: String },
    /// Set a key, e.g. `backup.dir`, `backup.keep`, `server`.
    Set { key: String, value: String },
    /// Remove a key, going back to its default.
    Unset { key: String },
}

#[derive(Args, Default)]
#[command(group(ArgGroup::new("due_filter").args(["today", "overdue", "upcoming", "no_date"])))]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each bool is a clap command-line flag"
)]
pub(crate) struct LsArgs {
    /// Every project, not just the current one.
    #[arg(short, long)]
    pub(crate) all: bool,
    /// Only tasks due today.
    #[arg(long)]
    pub(crate) today: bool,
    /// Only overdue tasks.
    #[arg(long)]
    pub(crate) overdue: bool,
    /// Only tasks due after today.
    #[arg(long)]
    pub(crate) upcoming: bool,
    /// Only tasks without a due date.
    #[arg(long)]
    pub(crate) no_date: bool,
    /// Completed tasks instead of open ones.
    #[arg(long)]
    pub(crate) done: bool,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
}
