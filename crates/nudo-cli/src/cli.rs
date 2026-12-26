use std::path::PathBuf;

use clap::{ArgGroup, Args, Parser, Subcommand, ValueEnum};
use nudo_core::model::{Rgb, StageId, StageTone};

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
    /// Add a task to the current project, or the one given with --project.
    Add(AddArgs),
    /// List tasks of the current project, or the one given with --project.
    Ls(LsArgs),
    /// Show a task with its notes and everything under it.
    Show(ShowArgs),
    /// Mark tasks as done.
    Done(DoneArgs),
    /// Mark tasks as not done.
    Undo(IdsArgs),
    /// Change a task.
    Edit(EditArgs),
    /// Place a task right before or after a sibling (J/K in the TUI).
    Reorder(ReorderArgs),
    /// Delete tasks, and everything under them.
    Rm(IdsArgs),
    /// Show yesterday's, today's and tomorrow's tasks, for a standup (on Mondays: Friday, the weekend and today).
    Standup(StandupArgs),
    /// List projects with their open task count, or delete one (`nudo projects rm`).
    Projects(ProjectsArgs),
    /// List the current project's labels with their open task count, or rename, recolor or
    /// delete one (`nudo labels rename`, `color`, `rm`).
    Labels(LabelsArgs),
    /// The stages of the project: list, add, edit, remove and move them (`nudo stage init`).
    Stage(StageArgs),
    /// Search titles and notes; every project, open and completed, by default.
    Search(SearchArgs),
    /// Dump every project and task as JSON.
    Export,
    /// Stop the local server (it starts again on the next command).
    Stop,
    /// Open the terminal UI (the default when nudo runs in a terminal with no command).
    Tui(TuiArgs),
    /// Update nudo and nudod through the channel that installed them, and restart the local
    /// server (`nudo upgrade --check` only says whether there is news).
    Upgrade(UpgradeArgs),
    /// Remove nudo and nudod, and stop the local server; `--purge` also deletes your tasks
    /// and settings (`nudo uninstall --dry-run` only shows what it would do).
    Uninstall(UninstallArgs),
    /// Take a backup now and show where backups go.
    Backup(BackupArgs),
    /// Show or change settings (`nudo config set backup.dir ~/Dropbox/nudo`).
    Config(ConfigArgs),
    /// List the themes of the TUI or check a theme file.
    Theme(ThemeArgs),
    /// Where the nudo skill for AI agents is on disk, to link into their skills folder.
    Skill(SkillArgs),
    /// Add, list, edit or delete the comments of a task.
    Comment(CommentArgs),
    /// The history of a task's notes: list the versions, show one, or put one back.
    Notes(NotesArgs),
    /// A task's links to issues, pull requests and web pages.
    Remote(RemoteArgs),
    /// What a task waits for: `nudo dep add A B` makes A depend on B.
    Dep(DepArgs),
    /// The devices with access to the server.
    Device(DeviceArgs),
    /// The users of the server: invite one, or list who is on it.
    User(UserArgs),
    /// Share the current project with a user, stop sharing it, list who it is shared with, or
    /// answer an invitation to one.
    Project(ProjectArgs),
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

/// Reads a stage id typed on the command line (`--stage`, the ids of `nudo stage`).
fn parse_stage_id(text: &str) -> Result<StageId, String> {
    StageId::parse(text).ok_or_else(|| fl!("cli-invalid-stage-id", id = text))
}

/// Reads a stage tone typed on the command line (`--tone`).
fn parse_stage_tone(text: &str) -> Result<StageTone, String> {
    StageTone::parse(text).ok_or_else(|| fl!("cli-invalid-stage-tone", tone = text))
}

/// Where the tasks of a removed stage go: another stage, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MoveTo {
    Stage(StageId),
    NoStage,
}

fn parse_move_to(text: &str) -> Result<MoveTo, String> {
    if text == "none" {
        return Ok(MoveTo::NoStage);
    }
    parse_stage_id(text).map(MoveTo::Stage)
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
    /// Add to this project instead of the current one: its name or id.
    #[arg(long, value_name = "PROJECT", conflicts_with_all = ["parent", "inbox"])]
    pub(crate) project: Option<String>,
    /// Add a label, created in the task's project if it has none by that name (repeatable).
    #[arg(short, long = "label", value_name = "NAME")]
    pub(crate) labels: Vec<String>,
    /// Set its stage.
    #[arg(long, value_name = "ID", value_parser = parse_stage_id)]
    pub(crate) stage: Option<StageId>,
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
    /// Add text at the end of the notes, after a blank line, without reading them first.
    #[arg(
        long,
        value_name = "TEXT",
        allow_hyphen_values = true,
        conflicts_with = "notes"
    )]
    pub(crate) append_notes: Option<String>,
    /// Add text at the start of the notes, before a blank line, without reading them first.
    #[arg(
        long,
        value_name = "TEXT",
        allow_hyphen_values = true,
        conflicts_with = "notes"
    )]
    pub(crate) prepend_notes: Option<String>,
    /// With `--notes`: fail with `notes_changed` unless the notes still have this hash, the
    /// `notes_hash` of `show --json` from when they were read.
    #[arg(long, value_name = "NOTES_HASH", requires = "notes")]
    pub(crate) if_unchanged: Option<String>,
    /// Who changes the notes, for their history, e.g. "Opus 5.5 · reviewer". Default:
    /// `NUDO_AUTHOR`, the `author` config key, then the system user's full name.
    #[arg(long)]
    pub(crate) author: Option<String>,
    /// Make it a subtask of this task.
    #[arg(short, long, value_name = "ID")]
    pub(crate) parent: Option<String>,
    /// Move it to the top level.
    #[arg(long, conflicts_with = "parent")]
    pub(crate) no_parent: bool,
    /// Move it, with everything under it, to this project: its name or id.
    #[arg(long, value_name = "PROJECT", conflicts_with_all = ["parent", "no_parent"])]
    pub(crate) project: Option<String>,
    /// Add a label, created in the task's project if it has none by that name (repeatable).
    #[arg(short, long = "label", value_name = "NAME")]
    pub(crate) labels: Vec<String>,
    /// Remove a label (repeatable).
    #[arg(long = "unlabel", value_name = "NAME")]
    pub(crate) unlabels: Vec<String>,
    /// Set its stage.
    #[arg(long, value_name = "ID", value_parser = parse_stage_id, conflicts_with = "no_stage")]
    pub(crate) stage: Option<StageId>,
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
    /// Project whose labels to list or edit: its name or id, instead of the current one.
    #[arg(short, long, global = true)]
    pub(crate) project: Option<String>,

    #[command(subcommand)]
    pub(crate) action: Option<LabelsAction>,
}

#[derive(Subcommand)]
pub(crate) enum LabelsAction {
    /// Rename a label, on every task that has it.
    Rename {
        /// The label's current name (case does not matter).
        name: String,
        /// Its new name.
        new: String,
    },
    /// Change the color of a label.
    Color {
        /// The label's name (case does not matter).
        name: String,
        /// Its new color: six hex digits.
        #[arg(value_name = "HEX")]
        color: Rgb,
    },
    /// Delete a label, taking it off its tasks.
    Rm {
        /// The label's name (case does not matter).
        name: String,
    },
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
pub(crate) struct UpgradeArgs {
    /// Only say whether a newer release exists, and what would run: exits with 1 if it
    /// does, 0 if nudo is up to date.
    #[arg(long)]
    pub(crate) check: bool,
    /// Do not ask before updating.
    #[arg(short, long)]
    pub(crate) yes: bool,
}

#[derive(Args)]
pub(crate) struct UninstallArgs {
    /// Also delete the config, the tasks, the backups beside them and the logs.
    #[arg(long)]
    pub(crate) purge: bool,
    /// Do not ask before removing.
    #[arg(short, long)]
    pub(crate) yes: bool,
    /// Only show what would be removed.
    #[arg(long)]
    pub(crate) dry_run: bool,
}

#[derive(Args)]
pub(crate) struct SkillArgs {
    #[command(subcommand)]
    pub(crate) action: SkillAction,
}

#[derive(Subcommand)]
pub(crate) enum SkillAction {
    /// Print the folder of the skill, writing it first if it is not there: link it with
    /// `ln -s "$(nudo skill path)" ~/.claude/skills/nudo`.
    Path,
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
    /// Show a theme's background, which the TUI paints on when it can.
    Show {
        /// The theme's name; the one the TUI uses if omitted.
        name: Option<String>,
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
    /// Only this task and everything under it (its ID or a fragment of it), whatever the
    /// project; of what is under it, deletions are not reported. Repeat it for more.
    #[arg(long, value_name = "ID")]
    pub(crate) task: Vec<String>,
    /// Only comments by this author, matched exactly; "" is no author. Repeat it for more.
    #[arg(long, value_name = "AUTHOR", requires = "comments")]
    pub(crate) author: Vec<String>,
    /// Skip comments by this author, matched exactly; "" is no author. Repeat it for more.
    #[arg(long, value_name = "AUTHOR", requires = "comments")]
    pub(crate) not_author: Vec<String>,
    /// Start after the event with this cursor (the `cursor` of a line of `--json`), so that
    /// what happened since is not lost. An unknown or pruned cursor prints `resync`.
    #[arg(long, value_name = "CURSOR")]
    pub(crate) since: Option<String>,
}

#[derive(Args)]
pub(crate) struct NotesArgs {
    #[command(subcommand)]
    pub(crate) action: NotesAction,
}

#[derive(Subcommand)]
pub(crate) enum NotesAction {
    /// List the versions of the notes that changes replaced, newest first, or print one.
    History {
        /// The task: its ID or a fragment of it.
        task: String,
        /// The version to print, as the list numbers it (`v3` or `3`).
        #[arg(value_parser = parse_version)]
        version: Option<u32>,
    },
    /// Put a version back as the notes. The notes it replaces become a version too, so this
    /// can be undone.
    Restore {
        /// The task: its ID or a fragment of it.
        task: String,
        /// The version to put back, as the list numbers it (`v3` or `3`).
        #[arg(value_parser = parse_version)]
        version: u32,
        /// Who restores them, for the history. Default: `NUDO_AUTHOR`, the `author` config
        /// key, then the system user's full name.
        #[arg(long)]
        author: Option<String>,
    },
}

/// Reads a version number typed as `3` or `v3`.
fn parse_version(text: &str) -> Result<u32, String> {
    let digits = text.strip_prefix('v').unwrap_or(text);
    digits
        .parse()
        .map_err(|_| fl!("cli-invalid-notes-version", version = text))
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
pub(crate) struct UserArgs {
    #[command(subcommand)]
    pub(crate) action: UserAction,
}

#[derive(Subcommand)]
pub(crate) enum UserAction {
    /// Create a single-use code, good for 24 hours, that makes a new user, and show it as
    /// text and as a QR code. Only the admin can.
    Invite {
        /// What the new user will be called.
        name: String,
    },
    /// List the users of the server, the admin first.
    Ls,
    /// Remove a user, by name or by the end of their ID. Only the admin can, and it can't be
    /// undone: their sessions are revoked, the shared projects they own pass to the oldest
    /// other member and their private ones, the inbox included, go to the trash and are
    /// purged later. What they wrote in shared projects stays.
    Rm {
        /// The user: their name, ignoring case, or the end of their ID as `nudo user ls`
        /// shows it.
        user: String,
    },
}

#[derive(Args)]
pub(crate) struct ProjectArgs {
    /// The project: its name or id, instead of the current one.
    #[arg(short, long, global = true)]
    pub(crate) project: Option<String>,

    #[command(subcommand)]
    pub(crate) action: ProjectAction,
}

#[derive(Subcommand)]
pub(crate) enum ProjectAction {
    /// Invite a user to the project: once they accept, they see its tasks and can change
    /// them. Only its owner can.
    Share {
        /// The user: their name or ID (`nudo user ls`).
        user: String,
        /// What the user will be on the project.
        #[arg(long, value_enum, default_value_t = ShareRole::Editor)]
        role: ShareRole,
    },
    /// Stop sharing the project with a user, or take back an invitation: its owner removes anyone, and a member can
    /// remove themself to leave.
    Unshare {
        /// The user: their name or ID (`nudo user ls`).
        user: String,
    },
    /// List who the project is shared with, its owner first.
    Members,
    /// List the projects that others want to share with you, and their keys.
    Invitations,
    /// Accept an invitation: your repos with the keys it lists use that project from then on.
    /// It shows them and asks first.
    Accept {
        /// The project: its name or ID (`nudo project invitations`).
        invitation: String,
        /// Accept the keys it has now without asking, which a script needs.
        #[arg(short, long)]
        yes: bool,
    },
    /// Decline an invitation.
    Decline {
        /// The project: its name or ID (`nudo project invitations`).
        invitation: String,
    },
}

/// The roles a project can be shared as.
#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum ShareRole {
    /// Reads and changes its tasks.
    Editor,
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
    /// This project instead of the current one: its name or id.
    #[arg(short, long, conflicts_with = "all")]
    pub(crate) project: Option<String>,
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
    #[arg(long, value_name = "ID", value_parser = parse_stage_id)]
    pub(crate) stage: Option<StageId>,
}

/// The stages of a project (`nudo stage`), of the current one or the one given with `-p`.
#[derive(Args)]
pub(crate) struct StageArgs {
    #[command(subcommand)]
    pub(crate) action: StageAction,
    /// The project: its name or id, instead of the current one.
    #[arg(short, long, global = true)]
    pub(crate) project: Option<String>,
}

#[derive(Subcommand)]
pub(crate) enum StageAction {
    /// List the stages with their colours.
    Ls,
    /// Set up the stages of a factory (planning, ready, in-progress, on-review) after the
    /// ones the project has.
    Init,
    /// Add a stage; at the end of the list unless told otherwise.
    Add(StageAddArgs),
    /// Change the name, colours or blinking of a stage.
    Edit(StageEditArgs),
    /// Remove a stage; its tasks go where --to says.
    Rm(StageRmArgs),
    /// Move a stage within the list, mandatory ones included.
    Mv(StageMvArgs),
}

#[derive(Args)]
pub(crate) struct StageAddArgs {
    /// The id: lowercase letters, digits and hyphens, up to 32 characters.
    #[arg(value_parser = parse_stage_id)]
    pub(crate) id: StageId,
    /// What it is called when it is not its id.
    #[arg(long)]
    pub(crate) name: Option<String>,
    /// Its colour on a dark terminal: six hex digits (default: the next tone of the palette).
    #[arg(long, value_name = "HEX", conflicts_with = "tone")]
    pub(crate) color: Option<Rgb>,
    /// Its colour on a light terminal.
    #[arg(long, value_name = "HEX", conflicts_with = "tone")]
    pub(crate) color_light: Option<Rgb>,
    /// Paint it with a tone of the theme: a colour of the terminal (red, bright-blue...), a
    /// mixed one (orange, lime, teal, azure, violet, pink) or a role (accent, success,
    /// warning, danger).
    #[arg(long, value_name = "TONE", value_parser = parse_stage_tone)]
    pub(crate) tone: Option<StageTone>,
    /// Make it blink (work in progress).
    #[arg(long)]
    pub(crate) blink: bool,
    /// Put it right after this stage.
    #[arg(long, value_name = "ID", value_parser = parse_stage_id, conflicts_with = "before")]
    pub(crate) after: Option<StageId>,
    /// Put it right before this stage.
    #[arg(long, value_name = "ID", value_parser = parse_stage_id)]
    pub(crate) before: Option<StageId>,
}

#[derive(Args)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each bool is a clap command-line flag"
)]
pub(crate) struct StageEditArgs {
    #[arg(value_parser = parse_stage_id)]
    pub(crate) id: StageId,
    /// Set its name.
    #[arg(long, conflicts_with = "no_name")]
    pub(crate) name: Option<String>,
    /// Go back to showing its id.
    #[arg(long)]
    pub(crate) no_name: bool,
    /// Its colour on a dark terminal: six hex digits (it stops following a tone).
    #[arg(long, value_name = "HEX", conflicts_with = "tone")]
    pub(crate) color: Option<Rgb>,
    /// Its colour on a light terminal.
    #[arg(long, value_name = "HEX", conflicts_with_all = ["no_color_light", "tone"])]
    pub(crate) color_light: Option<Rgb>,
    /// Paint it with a tone of the theme: a colour of the terminal (red, bright-blue...), a
    /// mixed one (orange, lime, teal, azure, violet, pink) or a role (accent, success,
    /// warning, danger).
    #[arg(long, value_name = "TONE", value_parser = parse_stage_tone, conflicts_with = "no_color_light")]
    pub(crate) tone: Option<StageTone>,
    /// Use the dark colour on a light terminal too.
    #[arg(long)]
    pub(crate) no_color_light: bool,
    /// Make it blink.
    #[arg(long, conflicts_with = "no_blink")]
    pub(crate) blink: bool,
    /// Stop it blinking.
    #[arg(long)]
    pub(crate) no_blink: bool,
}

#[derive(Args)]
pub(crate) struct StageRmArgs {
    #[arg(value_parser = parse_stage_id)]
    pub(crate) id: StageId,
    /// Where its tasks go: the id of another stage, or `none`. Needed when it has tasks.
    #[arg(long, value_name = "ID|none", value_parser = parse_move_to)]
    pub(crate) to: Option<MoveTo>,
}

#[derive(Args)]
#[command(group(ArgGroup::new("place").required(true).args(["after", "before"])))]
pub(crate) struct StageMvArgs {
    #[arg(value_parser = parse_stage_id)]
    pub(crate) id: StageId,
    /// Put it right after this stage.
    #[arg(long, value_name = "ID", value_parser = parse_stage_id)]
    pub(crate) after: Option<StageId>,
    /// Put it right before this stage.
    #[arg(long, value_name = "ID", value_parser = parse_stage_id, conflicts_with = "after")]
    pub(crate) before: Option<StageId>,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use clap::Parser;

    use nudo_core::model::StageId;

    use super::{Cli, Command, CommentAction, MoveTo, StageAction};

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    /// Every command that is not hidden, nested ones included, as the words
    /// that follow `nudo` (`add`, `stage init`…).
    fn command_paths(cmd: &clap::Command, prefix: &str, out: &mut Vec<String>) {
        for sub in cmd.get_subcommands() {
            if sub.is_hide_set() || sub.get_name() == "help" {
                continue;
            }
            let path = if prefix.is_empty() {
                sub.get_name().to_owned()
            } else {
                format!("{prefix} {}", sub.get_name())
            };
            command_paths(sub, &path, out);
            out.push(path);
        }
    }

    #[test]
    fn cheat_sheet_covers_every_command() {
        let doc = include_str!("../../../docs/cli.md");
        let mut paths = Vec::new();
        command_paths(&Cli::command(), "", &mut paths);
        assert!(paths.len() > 30, "the walk found too few commands");
        // Every command, nested or not, starts a line of its own: `nudo <path>`
        // followed by the end of the line or a space (so `nudo stage` does not
        // match `nudo stages`).
        let starts_line = |path: &str| {
            let head = format!("nudo {path}");
            doc.lines().any(|l| {
                matches!(
                    l.trim_start().strip_prefix(head.as_str()),
                    Some(rest) if rest.is_empty() || rest.starts_with(' ')
                )
            })
        };
        let missing: Vec<&str> = paths
            .iter()
            .filter(|path| !starts_line(path))
            .map(String::as_str)
            .collect();
        assert!(
            missing.is_empty(),
            "docs/cli.md has no line starting with these commands: {missing:?}"
        );
    }

    fn comment_action(args: &[&str]) -> CommentAction {
        let mut argv = vec!["nudo", "comment"];
        argv.extend_from_slice(args);
        match Cli::try_parse_from(argv).unwrap().command {
            Some(Command::Comment(args)) => args.action,
            _ => panic!("not a comment command"),
        }
    }

    fn stage_action(args: &[&str]) -> (StageAction, Option<String>) {
        let mut argv = vec!["nudo", "stage"];
        argv.extend_from_slice(args);
        match Cli::try_parse_from(argv).unwrap().command {
            Some(Command::Stage(args)) => (args.action, args.project),
            _ => panic!("not a stage command"),
        }
    }

    #[test]
    fn stage_commands_take_ids_and_colours_checked_at_parse_time() {
        let (action, project) = stage_action(&["add", "qa", "--color", "#ABCDEF", "-p", "foo"]);
        assert_eq!(project.as_deref(), Some("foo"));
        let StageAction::Add(add) = action else {
            panic!("not an add");
        };
        assert_eq!(add.id, StageId::parse("qa").unwrap());
        assert_eq!(add.color.unwrap().to_string(), "abcdef");
        let StageAction::Rm(rm) = stage_action(&["rm", "qa", "--to", "none"]).0 else {
            panic!("not an rm");
        };
        assert_eq!(rm.to, Some(MoveTo::NoStage));
        let StageAction::Rm(rm) = stage_action(&["rm", "qa", "--to", "ready"]).0 else {
            panic!("not an rm");
        };
        assert_eq!(rm.to, Some(MoveTo::Stage(StageId::READY)));
        for bad in [
            &["add", "Not Valid"][..],
            &["add", "unknown"],
            &["add", "qa", "--color", "blue"],
            &["rm", "qa", "--to", "Nope"],
            &["mv", "qa"],
            &["mv", "qa", "--after", "a", "--before", "b"],
            &["edit", "qa", "--name", "x", "--no-name"],
        ] {
            let mut argv = vec!["nudo", "stage"];
            argv.extend_from_slice(bad);
            assert!(Cli::try_parse_from(argv).is_err(), "{bad:?}");
        }
        let args = ["nudo", "ls", "--stage", "qa-pass"];
        assert!(Cli::try_parse_from(args).is_ok());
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
