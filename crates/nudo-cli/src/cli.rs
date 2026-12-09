use std::path::PathBuf;

use clap::{ArgGroup, Args, Parser, Subcommand, ValueEnum};
use nudo_core::model::Stage;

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
    Init(InitArgs),
    /// Point a project whose directory moved to this directory, or attach a project that
    /// has no path on this machine (made on another) to it.
    Link(LinkArgs),
    /// Rename the current project, or the one given with --project.
    Rename(RenameArgs),
    /// Add a task to the current project.
    Add(AddArgs),
    /// List tasks of the current project.
    Ls(LsArgs),
    /// Show a task with its notes and subtasks.
    Show(ShowArgs),
    /// Mark tasks as done.
    Done(DoneArgs),
    /// Mark tasks as not done.
    Undo(IdsArgs),
    /// Change a task.
    Edit(EditArgs),
    /// Place a task right before or after a sibling (J/K in the TUI).
    Reorder(ReorderArgs),
    /// Delete tasks (and their subtasks).
    Rm(IdsArgs),
    /// Show yesterday's, today's and tomorrow's tasks, for a standup (on Mondays: Friday, the weekend and today).
    Standup(StandupArgs),
    /// List projects with their open task count, or delete one (`nudo projects rm`).
    Projects(ProjectsArgs),
    /// List the current project's labels with their open task count.
    Labels(LabelsArgs),
    /// Search titles and notes; every project, open and completed, by default.
    Search(SearchArgs),
    /// Dump every project and task as JSON.
    Export,
    /// Stop the local server (it starts again on the next command).
    Stop,
    /// Open the terminal UI (the default when nudo runs in a terminal with no command).
    Tui(TuiArgs),
    /// Take a backup now and show where backups go.
    Backup(BackupArgs),
    /// Show or change settings (`nudo config set backup.dir ~/Dropbox/nudo`).
    Config(ConfigArgs),
    /// List the themes of the TUI or check a theme file.
    Theme(ThemeArgs),
    /// Add, list, edit or delete the comments of a task.
    Comment(CommentArgs),
    /// A task's links to issues, pull requests and web pages.
    Remote(RemoteArgs),
    /// What a task waits for: `nudo dep add A B` makes A depend on B.
    Dep(DepArgs),
    /// The devices with access to the server.
    Device(DeviceArgs),
    /// Pair this machine with a server using a code from `nudo device add`.
    Login(LoginArgs),
    /// Follow the server's events and print one line per event, for a script or an agent
    /// to react to (`nudo watch --comments` for new comments).
    Watch(WatchArgs),
}

// The arguments of each command, which it takes whole. Their help is the doc comment on
// their `Command` variant: one on the struct would take its place.

#[derive(Args)]
pub(crate) struct InitArgs {
    /// Create a new project even if this looks like an existing one that moved.
    #[arg(long)]
    pub(crate) new: bool,
}

#[derive(Args)]
pub(crate) struct LinkArgs {
    /// Project name or id.
    pub(crate) project: String,
    /// The old path, if the project has several that no longer exist.
    #[arg(long, value_name = "PATH")]
    pub(crate) from: Option<PathBuf>,
}

#[derive(Args)]
pub(crate) struct RenameArgs {
    /// New name (several words are joined).
    #[arg(required = true, num_args = 1..)]
    pub(crate) name: Vec<String>,
    /// Project to rename: its name or id, instead of the current one.
    #[arg(short, long)]
    pub(crate) project: Option<String>,
}

/// The stages a person can set or filter by: [`Stage`] without its `Unknown`.
#[derive(Clone, Copy, ValueEnum)]
#[value(rename_all = "kebab-case")]
pub(crate) enum StageArg {
    Open,
    Refinement,
    Ready,
    Wip,
    OnReview,
    Ci,
    NeedsInput,
}

impl From<StageArg> for Stage {
    fn from(arg: StageArg) -> Self {
        match arg {
            StageArg::Open => Self::Open,
            StageArg::Refinement => Self::Refinement,
            StageArg::Ready => Self::Ready,
            StageArg::Wip => Self::Wip,
            StageArg::OnReview => Self::OnReview,
            StageArg::Ci => Self::Ci,
            StageArg::NeedsInput => Self::NeedsInput,
        }
    }
}

#[derive(Args)]
pub(crate) struct AddArgs {
    /// Task title (several words are joined).
    #[arg(required = true, num_args = 1..)]
    pub(crate) title: Vec<String>,
    /// Due date: today, tomorrow, yesterday, friday, +3d, -1, 2026-10-20… (Spanish works too), with an optional time: "tomorrow 10:00".
    #[arg(short, long, allow_hyphen_values = true)]
    pub(crate) due: Option<String>,
    /// Notes, in Markdown.
    #[arg(short, long, allow_hyphen_values = true)]
    pub(crate) notes: Option<String>,
    /// Add as a subtask of this task.
    #[arg(short, long, value_name = "ID")]
    pub(crate) parent: Option<String>,
    /// Add to the inbox instead of the current project.
    #[arg(long, conflicts_with = "parent")]
    pub(crate) inbox: bool,
    /// Add a label, created in the task's project if it has none by that name (repeatable).
    #[arg(short, long = "label", value_name = "NAME")]
    pub(crate) labels: Vec<String>,
    /// Set its stage.
    #[arg(long, value_enum)]
    pub(crate) stage: Option<StageArg>,
}

#[derive(Args)]
pub(crate) struct ShowArgs {
    pub(crate) id: String,
}

#[derive(Args)]
pub(crate) struct DoneArgs {
    #[arg(required = true)]
    pub(crate) ids: Vec<String>,
    /// When it was done: yesterday, 2026-10-18, "2026-10-18 21:30", RFC 3339… (default: now).
    #[arg(long, value_name = "WHEN")]
    pub(crate) at: Option<String>,
}

// For `undo` and `rm`.
#[derive(Args)]
pub(crate) struct IdsArgs {
    #[arg(required = true)]
    pub(crate) ids: Vec<String>,
}

#[derive(Args)]
#[command(group(ArgGroup::new("anchor").args(["before", "after"]).required(true)))]
pub(crate) struct ReorderArgs {
    /// The task to place.
    pub(crate) task: String,
    /// Place it right before this sibling (same project and same parent).
    #[arg(long, value_name = "ID")]
    pub(crate) before: Option<String>,
    /// Place it right after this sibling (same project and same parent).
    #[arg(long, value_name = "ID")]
    pub(crate) after: Option<String>,
}

#[derive(Args)]
pub(crate) struct EditArgs {
    pub(crate) id: String,
    #[arg(short, long, allow_hyphen_values = true)]
    pub(crate) title: Option<String>,
    /// New due date (see `add --due`).
    #[arg(short, long, conflicts_with = "no_due", allow_hyphen_values = true)]
    pub(crate) due: Option<String>,
    /// Remove the due date.
    #[arg(long)]
    pub(crate) no_due: bool,
    /// Replace the notes.
    #[arg(short, long, allow_hyphen_values = true)]
    pub(crate) notes: Option<String>,
    /// Make it a subtask of this task.
    #[arg(short, long, value_name = "ID")]
    pub(crate) parent: Option<String>,
    /// Move it to the top level.
    #[arg(long, conflicts_with = "parent")]
    pub(crate) no_parent: bool,
    /// Add a label, created in the task's project if it has none by that name (repeatable).
    #[arg(short, long = "label", value_name = "NAME")]
    pub(crate) labels: Vec<String>,
    /// Remove a label (repeatable).
    #[arg(long = "unlabel", value_name = "NAME")]
    pub(crate) unlabels: Vec<String>,
    /// Set its stage.
    #[arg(long, value_enum, conflicts_with = "no_stage")]
    pub(crate) stage: Option<StageArg>,
    /// Clear its stage.
    #[arg(long)]
    pub(crate) no_stage: bool,
}

#[derive(Args)]
pub(crate) struct StandupArgs {
    /// Project names or ids; every project if none.
    pub(crate) projects: Vec<String>,
    /// Show the standup as of this day instead of today: YYYY-MM-DD or a relative date.
    /// Open and overdue tasks are those of now, judged against that day.
    #[arg(long, value_name = "DATE", allow_hyphen_values = true)]
    pub(crate) date: Option<String>,
}

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true)]
pub(crate) struct ProjectsArgs {
    /// Also show each project's paths on this machine.
    #[arg(long)]
    pub(crate) paths: bool,

    #[command(subcommand)]
    pub(crate) action: Option<ProjectsAction>,
}

#[derive(Subcommand)]
pub(crate) enum ProjectsAction {
    /// Delete a project with all its tasks and labels, on every machine.
    Rm {
        /// The project: its name or id.
        project: String,
        /// Delete without asking (required without a terminal and with --json).
        #[arg(short, long)]
        yes: bool,
    },
}

#[derive(Args)]
pub(crate) struct LabelsArgs {
    /// Project whose labels to list: its name or id, instead of the current one.
    #[arg(short, long)]
    pub(crate) project: Option<String>,
}

#[derive(Args)]
pub(crate) struct SearchArgs {
    #[arg(required = true, num_args = 1..)]
    pub(crate) query: Vec<String>,
    /// Only the current project.
    #[arg(long)]
    pub(crate) here: bool,
    /// Only open tasks.
    #[arg(long, conflicts_with = "done")]
    pub(crate) open: bool,
    /// Only completed tasks.
    #[arg(long)]
    pub(crate) done: bool,
}

#[derive(Args, Default)]
pub(crate) struct TuiArgs {
    /// Open on every project (the All view).
    #[arg(short, long)]
    pub(crate) all: bool,
    /// Open the project of the directory written in FILE whenever it changes, and make
    /// it the home project.
    #[arg(long, value_name = "FILE")]
    pub(crate) follow: Option<PathBuf>,
}

#[derive(Args)]
pub(crate) struct BackupArgs {
    /// Only show the status, without taking a backup.
    #[arg(long)]
    pub(crate) status: bool,
}

#[derive(Args)]
pub(crate) struct ConfigArgs {
    #[command(subcommand)]
    pub(crate) action: Option<ConfigAction>,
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

#[derive(Args)]
pub(crate) struct ThemeArgs {
    #[command(subcommand)]
    pub(crate) action: ThemeAction,
}

#[derive(Subcommand)]
pub(crate) enum ThemeAction {
    /// List the embedded themes and those in the themes folder.
    List,
    /// Check that a theme file is valid, as the TUI would load it.
    Check {
        /// The theme file.
        file: PathBuf,
    },
}

#[derive(Args)]
pub(crate) struct WatchArgs {
    /// Only new comments, instead of the changes to tasks and projects. Needs a server of
    /// a version that announces them.
    #[arg(long)]
    pub(crate) comments: bool,
    /// The project to follow: its name or id, instead of the current one.
    #[arg(short, long, value_name = "NAME|ID", conflicts_with = "all")]
    pub(crate) project: Option<String>,
    /// Every project, not just the current one.
    #[arg(short, long)]
    pub(crate) all: bool,
    /// Only this task and its subtasks (its ID or a fragment of it), whatever the project.
    /// Repeat it for more.
    #[arg(long, value_name = "ID")]
    pub(crate) task: Vec<String>,
    /// Only comments by this author, matched exactly; "" is no author. Repeat it for more.
    #[arg(long, value_name = "AUTHOR", requires = "comments")]
    pub(crate) author: Vec<String>,
    /// Skip comments by this author, matched exactly; "" is no author. Repeat it for more.
    #[arg(long, value_name = "AUTHOR", requires = "comments")]
    pub(crate) not_author: Vec<String>,
}

#[derive(Args)]
pub(crate) struct CommentArgs {
    #[command(subcommand)]
    pub(crate) action: CommentAction,
}

#[derive(Subcommand)]
pub(crate) enum CommentAction {
    /// Add a comment to a task.
    Add {
        /// The task: its ID or a fragment of it.
        task: String,
        /// The comment, in Markdown (several words are joined).
        #[arg(required = true, num_args = 1..)]
        text: Vec<String>,
        /// Who writes it, e.g. "Opus 5.5 · reviewer". Default: `NUDO_AUTHOR`, the
        /// `author` config key, then the system user's full name.
        #[arg(long)]
        author: Option<String>,
        /// Reply to this comment of the task: its ID or a fragment of it. Answering a
        /// question this way closes it.
        #[arg(long, value_name = "COMMENT")]
        reply_to: Option<String>,
        /// Ask a question: the task moves to `needs-input` until it is answered or
        /// withdrawn.
        #[arg(long)]
        question: bool,
        /// An answer the question suggests (implies `--question`). Repeat it for more.
        #[arg(long, value_name = "TEXT")]
        option: Vec<String>,
    },
    /// List the comments of a task, oldest first.
    Ls {
        /// The task: its ID or a fragment of it.
        task: String,
    },
    /// Replace the text of a comment.
    Edit {
        /// The comment: its ID or a fragment of it.
        comment: String,
        /// The new text, in Markdown (several words are joined).
        #[arg(required = true, num_args = 1..)]
        text: Vec<String>,
    },
    /// Withdraw a question, so it no longer waits for an answer.
    Withdraw {
        /// The question: its ID or a fragment of it.
        comment: String,
    },
    /// Delete comments for good.
    Rm {
        /// The comments: their IDs or fragments of them.
        #[arg(required = true)]
        comments: Vec<String>,
    },
}

#[derive(Args)]
pub(crate) struct DeviceArgs {
    #[command(subcommand)]
    pub(crate) action: DeviceAction,
}

#[derive(Subcommand)]
pub(crate) enum DeviceAction {
    /// Create a single-use code to pair a new device, and show it as text and as a QR code.
    Add {
        /// What the new device will be called.
        name: String,
    },
    /// List the devices that have access, and when each was last used.
    Ls,
    /// Cut a device's access: its next request is refused and its live connections end.
    Revoke {
        /// The device: its name, or its ID or a fragment of it.
        device: String,
    },
}

#[derive(Args)]
pub(crate) struct LoginArgs {
    /// The server's URL, as the new device reaches it.
    pub(crate) url: String,
    /// The pairing code; asked for on standard input if it is missing.
    pub(crate) code: Option<String>,
}

#[derive(Args)]
pub(crate) struct DepArgs {
    #[command(subcommand)]
    pub(crate) action: DepAction,
}

#[derive(Subcommand)]
pub(crate) enum DepAction {
    /// Make a task depend on another: it is blocked until the other is completed.
    Add {
        /// The task that waits: its ID or a fragment of it.
        task: String,
        /// The task it waits for: its ID or a fragment of it.
        depends_on: String,
    },
    /// Stop a task depending on another.
    Rm {
        /// The task that waited: its ID or a fragment of it.
        task: String,
        /// The task it waited for: its ID or a fragment of it.
        depends_on: String,
    },
}

#[derive(Args)]
pub(crate) struct RemoteArgs {
    #[command(subcommand)]
    pub(crate) action: RemoteAction,
}

#[derive(Subcommand)]
pub(crate) enum RemoteAction {
    /// Link a task to an issue, a pull request or a web page, given by its URL. Several tasks
    /// can link the same item; the other tasks that do are named. Repeating it for a link the
    /// task already has changes its name (`--name`) and nothing else.
    Add {
        /// The task: its ID or a fragment of it.
        task: String,
        /// The URL of the issue, pull request or web page.
        url: String,
        /// Also register the item's repo as a remote of the task's project.
        #[arg(long)]
        new_remote: bool,
        /// The forge, for a host nudo does not know: forgejo, github, gitlab... or web for a page.
        #[arg(long)]
        service: Option<String>,
        /// The text the TUI shows for the link in place of its short reference, still a
        /// hyperlink to the URL. An empty text removes the name the link has.
        #[arg(long)]
        name: Option<String>,
    },
    /// Unlink a task from issues or pull requests.
    Rm {
        /// The task: its ID or a fragment of it.
        task: String,
        /// The links: their IDs or fragments of them.
        #[arg(required = true)]
        links: Vec<String>,
    },
    /// List the links of a task.
    Ls {
        /// The task: its ID or a fragment of it.
        task: String,
    },
    /// Find every task linked to an issue, pull request or web page, given by its URL.
    Find {
        /// The URL of the issue, pull request or web page.
        url: String,
        /// The forge, for a host nudo does not know: forgejo, github, gitlab... or web for a page.
        #[arg(long)]
        service: Option<String>,
    },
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
    /// Only open tasks that wait for no open task.
    #[arg(long, conflicts_with = "done")]
    pub(crate) unblocked: bool,
    /// Only tasks in this stage.
    #[arg(long, value_enum)]
    pub(crate) stage: Option<StageArg>,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use clap::Parser;

    use super::{Cli, Command, CommentAction};

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    fn comment_action(args: &[&str]) -> CommentAction {
        let mut argv = vec!["nudo", "comment"];
        argv.extend_from_slice(args);
        match Cli::try_parse_from(argv).unwrap().command {
            Some(Command::Comment(args)) => args.action,
            _ => panic!("not a comment command"),
        }
    }

    #[test]
    fn a_comment_can_reply_ask_and_offer_options() {
        let CommentAction::Add {
            reply_to,
            question,
            option,
            ..
        } = comment_action(&[
            "add",
            "t1",
            "--reply-to",
            "c1",
            "--question",
            "--option",
            "yes",
            "--option",
            "no",
            "ship?",
        ])
        else {
            panic!("not an add");
        };
        assert_eq!(reply_to.as_deref(), Some("c1"));
        assert!(question);
        assert_eq!(option, ["yes", "no"]);
        let CommentAction::Withdraw { comment } = comment_action(&["withdraw", "c1"]) else {
            panic!("not a withdraw");
        };
        assert_eq!(comment, "c1");
    }
}
