use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

mod comment;
mod dependencies;
mod link_kind;
mod notes;
mod rgb;
mod stage;

pub use comment::{Comment, CommentKind, MAX_OPTION_CHARS, MAX_OPTIONS, NewComment};
pub use dependencies::{DependencyAdded, TaskRef};
pub use link_kind::{LinkKind, LinkState};
pub use notes::{NotesVersion, notes_hash};
pub use rgb::{InvalidColor, Rgb};
pub use stage::{MAX_STAGE_ID_LEN, MAX_STAGE_NAME_CHARS, MAX_STAGES, StageDef, StageId, StageTone};

/// The id of a task: a `UUIDv7`, written as the hyphenated lowercase text of the UUID on the
/// wire, in `--json` output and in the database. It is a different type from
/// [`ProjectId`], so one can't be passed where the other is expected:
///
/// ```
/// use nudo_core::model::TaskId;
///
/// fn takes_task(_: TaskId) {}
/// takes_task(TaskId::now_v7());
/// ```
///
/// ```compile_fail,E0308
/// use nudo_core::model::{ProjectId, TaskId};
///
/// fn takes_task(_: TaskId) {}
/// takes_task(ProjectId::now_v7());
/// ```
///
/// `Default` is the nil UUID, which names no task.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct TaskId(Uuid);

impl TaskId {
    /// A new id, ordered after the ones made before it.
    pub fn now_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// The id that is this UUID. Nothing checks that a task has it.
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Parses what [`Uuid::parse_str`] does: hyphenated or not, in either case.
impl FromStr for TaskId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(TaskId)
    }
}

/// The id of a project: a `UUIDv7`, written like a [`TaskId`], and a different type from it,
/// so one can't be passed where the other is expected:
///
/// ```
/// use nudo_core::model::ProjectId;
///
/// fn takes_project(_: ProjectId) {}
/// takes_project(ProjectId::now_v7());
/// ```
///
/// ```compile_fail,E0308
/// use nudo_core::model::{ProjectId, TaskId};
///
/// fn takes_project(_: ProjectId) {}
/// takes_project(TaskId::now_v7());
/// ```
///
/// `Default` is the nil UUID, which names no project.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct ProjectId(Uuid);

impl ProjectId {
    /// A new id, ordered after the ones made before it.
    pub fn now_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// The id that is this UUID. Nothing checks that a project has it.
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Parses what [`Uuid::parse_str`] does: hyphenated or not, in either case.
impl FromStr for ProjectId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(ProjectId)
    }
}

/// The id of a label: a `UUIDv7`, written like a [`TaskId`], and a type of its own.
/// `Default` is the nil UUID, which names no label.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct LabelId(Uuid);

impl LabelId {
    /// A new id, ordered after the ones made before it.
    pub fn now_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// The id that is this UUID. Nothing checks that a label has it.
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for LabelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Parses what [`Uuid::parse_str`] does: hyphenated or not, in either case.
impl FromStr for LabelId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(LabelId)
    }
}

/// The id of a comment on a task: a `UUIDv7`, written like a [`TaskId`], and a type of its
/// own. `Default` is the nil UUID, which names no comment.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct CommentId(Uuid);

impl CommentId {
    /// A new id, ordered after the ones made before it.
    pub fn now_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// The id that is this UUID. Nothing checks that a comment has it.
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for CommentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Parses what [`Uuid::parse_str`] does: hyphenated or not, in either case.
impl FromStr for CommentId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(CommentId)
    }
}

/// The id of a task's link to a remote item (ADR 0038): a `UUIDv7`, written like a
/// [`TaskId`], and a type of its own. `Default` is the nil UUID, which names no link.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct LinkId(Uuid);

impl LinkId {
    /// A new id, ordered after the ones made before it.
    pub fn now_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// The id that is this UUID. Nothing checks that a link has it.
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for LinkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Parses what [`Uuid::parse_str`] does: hyphenated or not, in either case.
impl FromStr for LinkId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(LinkId)
    }
}

/// A label of a project. Names are unique in their project, ignoring ASCII case, and keep
/// the spelling they were created with. Two projects can each have a label with the same
/// name, with their own colors (ADR 0029).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Label {
    pub id: LabelId,
    pub project_id: ProjectId,
    pub name: String,
    pub color: Rgb,
    /// Empty when it has none.
    #[serde(default)]
    pub description: String,
}

/// A label with its number of open tasks, for listings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct LabelSummary {
    #[serde(flatten)]
    pub label: Label,
    pub open_tasks: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "json-schema", schemars(extend("x-nudo-unknown" = "unknown")))]
pub enum ProjectKind {
    Git,
    Dir,
    Inbox,
    /// What a kind this build does not know reads as. Last: serde only takes `other` on
    /// the last variant. `parse` never gives it, so in the database it stays corrupt.
    #[serde(other)]
    Unknown,
}

impl ProjectKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Git => "git",
            Self::Dir => "dir",
            Self::Inbox => "inbox",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "git" => Some(Self::Git),
            "dir" => Some(Self::Dir),
            "inbox" => Some(Self::Inbox),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Project {
    pub id: ProjectId,
    pub key: String,
    pub name: String,
    pub kind: ProjectKind,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
    /// The stages of the project, resolved: a server of level 12 always sends at least
    /// `open` and `needs-input`. See [`Project::stage_defs`].
    #[serde(default)]
    pub stages: Vec<StageDef>,
}

/// A project with its number of open tasks, for listings. `overdue_tasks` counts the open
/// ones due before the `today` the listing was asked for, and is 0 when none was given.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct ProjectSummary {
    #[serde(flatten)]
    pub project: Project,
    pub open_tasks: u64,
    #[serde(default)]
    pub overdue_tasks: u64,
}

/// A path of a project on one machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPath {
    pub project_id: ProjectId,
    pub path: String,
}

/// Result of initializing a directory as a project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InitOutcome {
    pub project: Project,
    /// Paths of other projects inside this one, which keep their own tasks. For a git repo,
    /// only directory projects: a repo inside a repo is a project on its own.
    pub nested_paths: Vec<String>,
    /// Nearest project around it, whose tasks stay there.
    #[serde(default)]
    pub parent: Option<Project>,
}

/// Length of the short IDs shown to users.
pub const SHORT_ID_LEN: usize = 6;

/// Shortest ID fragment accepted when looking a task up.
pub const MIN_ID_FRAGMENT_LEN: usize = 4;

/// Whether `fragment`, already trimmed and lowercased, can be part of an ID: at least
/// [`MIN_ID_FRAGMENT_LEN`] characters, all hex digits or `-`.
pub fn is_id_fragment(fragment: &str) -> bool {
    fragment.len() >= MIN_ID_FRAGMENT_LEN && fragment.chars().all(is_id_char)
}

/// Whether `c`, lowercased, can be part of an ID: a hex digit or `-`.
pub fn is_id_char(c: char) -> bool {
    c.is_ascii_hexdigit() || c == '-'
}

/// Longest title a task can be given, in characters; details belong in the notes.
pub const MAX_TITLE_CHARS: usize = 230;

/// Longest name a project can be given, in characters.
pub const MAX_PROJECT_NAME_CHARS: usize = 180;

/// Longest name a label can be given, in characters: only a safety limit, so that names
/// synced from a forge go in as they are.
pub const MAX_LABEL_CHARS: usize = 255;

/// Longest notes a task can be given, in characters: only a safety limit, since notes go
/// out with every task in `GET /tasks`. Notes stored before the limit are kept; only a
/// write of the notes is checked.
pub const MAX_NOTES_CHARS: usize = 100_000;

/// Longest comment that can be added, in characters: a safety limit like
/// [`MAX_NOTES_CHARS`], with room for the long reports agents post.
pub const MAX_COMMENT_CHARS: usize = 50_000;

/// Longest author name a comment can carry, in characters: a person's name, or an agent's
/// model and role (ADR 0040).
pub const MAX_AUTHOR_CHARS: usize = 100;

/// Longest name a link can be given, in characters (ADR 0104): it stands where a short
/// reference does.
pub const MAX_LINK_NAME_CHARS: usize = 100;

/// An ID that has a short form: a task's, a comment's or a link's. Sealed, so that
/// [`short_id`] only ever sees a UUID, whose `Display` is always 36 characters long.
pub trait ShortId: sealed::Sealed + fmt::Display {}

impl ShortId for TaskId {}
impl ShortId for CommentId {}
impl ShortId for LinkId {}

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::TaskId {}
    impl Sealed for super::CommentId {}
    impl Sealed for super::LinkId {}
}

/// Short form of a task, comment or link ID: its last characters. A `UUIDv7` starts with a
/// timestamp and ends with random bits, so the tail is what tells them apart. The slice
/// can't panic: [`ShortId`] is sealed to these UUID-based IDs.
pub fn short_id(id: &impl ShortId) -> String {
    let id = id.to_string();
    id[id.len() - SHORT_ID_LEN..].to_string()
}

/// Serializes with an extra `short_id` after `id`, so every client gets it without
/// computing it; deserializing ignores it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub parent_id: Option<TaskId>,
    pub title: String,
    pub notes_md: String,
    pub due_date: Option<NaiveDate>,
    /// The local wall-clock time of the day it is due, with minute precision; never set
    /// without `due_date` (ADR 0054). Missing from an older server's tasks.
    #[serde(default)]
    pub due_time: Option<NaiveTime>,
    /// Where it is in its working life, if anywhere; cleared when it is completed
    /// (ADR 0072). Missing from an older server's tasks.
    #[serde(default)]
    pub stage: Option<StageId>,
    /// The stage it had when it was completed, kept after `stage` is cleared; cleared when
    /// it is reopened (ADR 0099). Missing from an older server's tasks, and from tasks
    /// completed before it existed.
    #[serde(default)]
    pub completed_from: Option<StageId>,
    /// When it entered its current stage, null if and only if `stage` is: it orders the
    /// tasks of a stage, the last one in first (ADR 0117). Missing from an older server's
    /// tasks.
    #[serde(default)]
    pub stage_entered_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub position: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    /// Its labels, by name. Always sent, as `[]` when it has none; missing from an older
    /// server's tasks.
    #[serde(default)]
    pub labels: Vec<Label>,
    /// Its comments, oldest first. Always sent, as `[]` when it has none; missing from an
    /// older server's tasks (ADR 0030).
    #[serde(default)]
    pub comments: Vec<Comment>,
    /// Its live links to remote items, oldest first. Always sent, as `[]` when it has none;
    /// missing from an older server's tasks (ADR 0038). Detached links are never sent.
    #[serde(default)]
    pub links: Vec<TaskLink>,
    /// The live tasks it depends on, oldest dependency first. Always sent, as `[]` when it
    /// has none; missing from an older server's tasks (ADR 0059).
    #[serde(default)]
    pub depends_on: Vec<TaskRef>,
    /// The live tasks that depend on it, oldest dependency first (ADR 0059).
    #[serde(default)]
    pub blocks: Vec<TaskRef>,
}

impl Task {
    pub fn is_completed(&self) -> bool {
        self.completed_at.is_some()
    }

    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }

    /// Whether it is open and waits for a live task that is still open (ADR 0059).
    pub fn is_blocked(&self) -> bool {
        !self.is_completed() && self.depends_on.iter().any(|d| !d.is_completed())
    }
}

/// Wire form of `Task`: keep its fields in sync.
#[derive(Serialize)]
#[cfg_attr(
    feature = "json-schema",
    derive(schemars::JsonSchema),
    schemars(rename = "Task")
)]
struct TaskWire<'a> {
    id: &'a TaskId,
    short_id: String,
    project_id: &'a ProjectId,
    parent_id: &'a Option<TaskId>,
    title: &'a str,
    notes_md: &'a str,
    /// [`notes_hash`] of `notes_md`, for `TaskPatch::if_notes_hash`; deserializing ignores it.
    notes_hash: String,
    due_date: &'a Option<NaiveDate>,
    due_time: &'a Option<NaiveTime>,
    stage: &'a Option<StageId>,
    completed_from: &'a Option<StageId>,
    stage_entered_at: &'a Option<DateTime<Utc>>,
    completed_at: &'a Option<DateTime<Utc>>,
    position: f64,
    created_at: &'a DateTime<Utc>,
    updated_at: &'a DateTime<Utc>,
    deleted_at: &'a Option<DateTime<Utc>>,
    labels: &'a [Label],
    comments: &'a [Comment],
    links: &'a [TaskLink],
    depends_on: &'a [TaskRef],
    blocks: &'a [TaskRef],
    blocked: bool,
}

impl Serialize for Task {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        TaskWire {
            id: &self.id,
            short_id: self.short_id(),
            project_id: &self.project_id,
            parent_id: &self.parent_id,
            title: &self.title,
            notes_md: &self.notes_md,
            notes_hash: notes_hash(&self.notes_md),
            due_date: &self.due_date,
            due_time: &self.due_time,
            stage: &self.stage,
            completed_from: &self.completed_from,
            stage_entered_at: &self.stage_entered_at,
            completed_at: &self.completed_at,
            position: self.position,
            created_at: &self.created_at,
            updated_at: &self.updated_at,
            deleted_at: &self.deleted_at,
            labels: &self.labels,
            comments: &self.comments,
            links: &self.links,
            depends_on: &self.depends_on,
            blocks: &self.blocks,
            blocked: self.is_blocked(),
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "json-schema")]
crate::schema::delegate_json_schema!(Task => TaskWire<'static>);

/// A live link of a task to an issue or pull request of a forge (ADR 0038). `source`
/// (`<service>:<host>/<owner>/<repo>`, lowercase), `kind` and `remote_id` name the item,
/// and are derived from `url` by [`crate::remote::parse_item_url`]. `title` is the remote's
/// title at the last sync, empty until there is one. `name` is the text the user gave the
/// link (ADR 0104), empty until given. Serializes with an extra `short_id`
/// after `id`, as [`Task`] does; deserializing ignores it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TaskLink {
    pub id: LinkId,
    pub source: String,
    pub kind: LinkKind,
    pub remote_id: String,
    pub url: String,
    pub title: String,
    pub state: LinkState,
    #[serde(default)]
    pub name: String,
}

impl TaskLink {
    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }
}

/// Wire form of `TaskLink`: keep its fields in sync.
#[derive(Serialize)]
#[cfg_attr(
    feature = "json-schema",
    derive(schemars::JsonSchema),
    schemars(rename = "TaskLink")
)]
struct TaskLinkWire<'a> {
    id: &'a LinkId,
    short_id: String,
    source: &'a str,
    kind: LinkKind,
    remote_id: &'a str,
    url: &'a str,
    title: &'a str,
    state: LinkState,
    name: &'a str,
}

impl Serialize for TaskLink {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        TaskLinkWire {
            id: &self.id,
            short_id: self.short_id(),
            source: &self.source,
            kind: self.kind,
            remote_id: &self.remote_id,
            url: &self.url,
            title: &self.title,
            state: self.state,
            name: &self.name,
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "json-schema")]
crate::schema::delegate_json_schema!(TaskLink => TaskLinkWire<'static>);

/// A search result: the task, plus an excerpt of its notes when the match is there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct SearchHit {
    #[serde(flatten)]
    pub task: Task,
    /// A one-line excerpt of the notes with the matched words in `**bold**`, as in
    /// Markdown. The notes' own emphasis is removed, so `**` only ever marks a match.
    /// `None` when the notes don't match.
    #[serde(default)]
    pub snippet: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct NewTask {
    /// An id chosen by the client, a UUID v7, so that repeating the request does not create
    /// a second task (ADR 0068). Absent: the server generates it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<TaskId>,
    pub project_id: ProjectId,
    pub parent_id: Option<TaskId>,
    pub title: String,
    #[serde(default)]
    pub notes_md: String,
    pub due_date: Option<NaiveDate>,
    /// The time of the day it is due; needs `due_date` (ADR 0054).
    #[serde(default)]
    pub due_time: Option<NaiveTime>,
    /// Its stage (ADR 0072); `unknown` is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<StageId>,
    /// Names of its labels in its project. A name with no label there creates one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
}

/// Partial update of a task. `None` leaves a field unchanged;
/// for `due_date`, `Some(None)` clears the date. A new `project_id` moves the task to the
/// end of that project, with its subtasks; a subtask cannot leave its parent's project.
/// A new `parent_id` moves the task to the end of that parent's subtasks, and
/// `Some(None)` moves it to the end of the top level; the parent must be a top-level
/// task of the same project, and a task with subtasks cannot become a subtask.
///
/// `add_labels` and `remove_labels` are label names in the task's project (its new one,
/// when the patch moves it). Adding a name with no label there creates one; removing one
/// fails with `not_found`. Adding a label the task has, or removing one it doesn't have,
/// changes nothing. A task that moves keeps its labels by name (ADR 0029).
///
/// Unchanged fields are left out of the JSON: for `due_date` and `parent_id`, `null`
/// means "clear".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct TaskPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_md: Option<String>,
    /// Text for the start of the notes, joined to them by a blank line in the same write
    /// (API level 13). Refused together with `notes_md`; blank text changes nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_prepend: Option<String>,
    /// Text for the end of the notes, as `notes_prepend` (API level 13).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_append: Option<String>,
    /// The [`notes_hash`] of the notes the client read: if the notes are not those any more,
    /// the patch is refused with `notes_changed` and nothing is written (API level 14).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_notes_hash: Option<String>,
    /// Who changes the notes, for their history (API level 15); ignored if the patch does not
    /// change them. Trimmed, with the rules of a comment's author.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "double_option"
    )]
    #[cfg_attr(
        feature = "json-schema",
        schemars(with = "Option<NaiveDate>", extend("x-nudo-patch" = true))
    )]
    pub due_date: Option<Option<NaiveDate>>,
    /// Absent leaves the time alone, even when `due_date` changes; `null` clears it
    /// (ADR 0054). Clearing the date clears the time.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "double_option"
    )]
    #[cfg_attr(
        feature = "json-schema",
        schemars(with = "Option<NaiveTime>", extend("x-nudo-patch" = true))
    )]
    pub due_time: Option<Option<NaiveTime>>,
    /// Absent leaves the stage alone; `null` clears it (ADR 0072). Setting one on a
    /// completed task, or `unknown`, is refused.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "double_option"
    )]
    #[cfg_attr(
        feature = "json-schema",
        schemars(with = "Option<StageId>", extend("x-nudo-patch" = true))
    )]
    pub stage: Option<Option<StageId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<ProjectId>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "double_option"
    )]
    #[cfg_attr(
        feature = "json-schema",
        schemars(with = "Option<TaskId>", extend("x-nudo-patch" = true))
    )]
    pub parent_id: Option<Option<TaskId>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_labels: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remove_labels: Vec<String>,
}

/// Body of a completion. Without `completed_at`, the task is completed now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Completion {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub enum StatusFilter {
    #[default]
    Open,
    Completed,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub enum DueFilter {
    /// Due today.
    Today,
    /// Due before today.
    Overdue,
    /// Due after today.
    Upcoming,
    /// No due date.
    NoDate,
}

/// Listing filter. `today` comes from the client: "today" depends on its time zone,
/// not the server's.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct TaskFilter {
    /// `None` means every project (global view).
    #[serde(default)]
    pub project_id: Option<ProjectId>,
    /// Only subtasks of this task.
    #[serde(default)]
    pub parent_id: Option<TaskId>,
    #[serde(default)]
    pub status: StatusFilter,
    #[serde(default)]
    pub due: Option<DueFilter>,
    #[serde(default)]
    pub today: Option<NaiveDate>,
    /// Leaves out tasks completed before this instant; open tasks are unaffected.
    #[serde(default)]
    pub completed_since: Option<DateTime<Utc>>,
    /// Leaves out tasks completed at or after this instant; open tasks are unaffected.
    #[serde(default)]
    pub completed_before: Option<DateTime<Utc>>,
    /// At most this many tasks. With `status=completed` the most recently completed come
    /// first, so a growing limit pages back in time.
    #[serde(default)]
    pub limit: Option<u64>,
    /// Only open tasks with no open dependency (ADR 0059).
    #[serde(default)]
    pub unblocked: bool,
    /// Only tasks in this stage (ADR 0072).
    #[serde(default)]
    pub stage: Option<StageId>,
}

/// How many tasks match a filter, in total and per project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct TaskCount {
    pub total: u64,
    pub by_project: BTreeMap<ProjectId, u64>,
}

/// Serde for `Option<Option<T>>`: missing field → `None`, `null` → `Some(None)`.
#[expect(
    clippy::option_option,
    reason = "TaskPatch::due_date, due_time, stage and parent_id tell an absent field from null with Option<Option<T>>"
)]
mod double_option;

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn at(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text).unwrap().to_utc()
    }

    #[test]
    fn ids_serialize_as_bare_uuid_strings() {
        let uuid = Uuid::now_v7();
        let task = TaskId::from_uuid(uuid);
        let json = serde_json::to_value(task).unwrap();
        assert_eq!(json, json!(uuid.to_string()));
        assert_eq!(serde_json::from_value::<TaskId>(json).unwrap(), task);

        let project = ProjectId::from_uuid(uuid);
        let json = serde_json::to_value(project).unwrap();
        assert_eq!(json, json!(uuid.to_string()));
        assert_eq!(serde_json::from_value::<ProjectId>(json).unwrap(), project);

        assert!(serde_json::from_value::<TaskId>(json!("junk")).is_err());
        assert!(serde_json::from_value::<ProjectId>(json!(7)).is_err());
    }

    #[test]
    fn ids_print_and_parse_like_uuids() {
        let uuid = Uuid::from_u128(0x0190_a8a0_0000_7000_8000_0000_0000_00ab);
        let text = "0190a8a0-0000-7000-8000-0000000000ab";
        let (task, project) = (TaskId::from_uuid(uuid), ProjectId::from_uuid(uuid));
        assert_eq!(task.to_string(), uuid.to_string());
        assert_eq!(project.to_string(), text);
        assert_eq!((task.as_uuid(), project.as_uuid()), (uuid, uuid));

        // What `Uuid::parse_str` accepts: hyphenated or simple, in either case.
        for written in [
            text,
            "0190a8a0000070008000000000000ab",
            "0190A8A0-0000-7000-8000-0000000000AB",
        ] {
            assert_eq!(
                written.parse::<TaskId>().ok(),
                Uuid::parse_str(written).ok().map(TaskId::from_uuid),
                "{written}"
            );
        }
        assert_eq!(text.parse::<TaskId>().unwrap(), task);
        assert_eq!(
            "0190A8A0-0000-7000-8000-0000000000AB"
                .parse::<ProjectId>()
                .unwrap(),
            project
        );
        for junk in [
            "",
            "0190a8a0",
            "not-a-uuid",
            "0190a8a0-0000-7000-8000-0000000000ag",
        ] {
            assert!(junk.parse::<TaskId>().is_err(), "{junk}");
            assert!(junk.parse::<ProjectId>().is_err(), "{junk}");
        }
        assert_eq!(TaskId::default().as_uuid(), Uuid::nil());
        assert_eq!(ProjectId::default().as_uuid(), Uuid::nil());
    }

    /// A task with fixed ids and times, as a client gets it.
    pub(super) fn fixed_task() -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
            parent_id: Some(TaskId::from_uuid(Uuid::from_u128(3))),
            title: "write tests".into(),
            notes_md: "the *notes*".into(),
            due_date: NaiveDate::from_ymd_opt(2026, 11, 9),
            due_time: NaiveTime::from_hms_opt(10, 0, 0),
            completed_at: Some(at("2026-11-09T07:15:00Z")),
            position: 1.5,
            created_at: at("2026-11-08T10:00:00Z"),
            updated_at: at("2026-11-08T10:00:00.123456Z"),
            deleted_at: None,
            labels: vec![Label {
                id: LabelId::from_uuid(Uuid::from_u128(4)),
                project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
                name: "type/bug".into(),
                color: Rgb::new(0xd9, 0x3f, 0x0b),
                description: String::new(),
            }],
            comments: vec![Comment {
                id: CommentId::from_uuid(Uuid::from_u128(5)),
                task_id: TaskId::from_uuid(Uuid::from_u128(1)),
                body_md: "a *thought*".into(),
                author: "Diego".into(),
                created_at: at("2026-11-08T11:00:00Z"),
                ..Comment::default()
            }],
            links: vec![TaskLink {
                id: LinkId::from_uuid(Uuid::from_u128(6)),
                source: "github:github.com/xleon/nudo".into(),
                kind: LinkKind::PullRequest,
                remote_id: "42".into(),
                url: "https://github.com/xleon/nudo/pull/42".into(),
                title: String::new(),
                state: LinkState::Unknown,
                name: String::new(),
            }],
            depends_on: vec![TaskRef {
                id: TaskId::from_uuid(Uuid::from_u128(7)),
                project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
                title: "first".into(),
                completed_at: None,
            }],
            blocks: Vec::new(),
        }
    }

    #[test]
    fn only_an_open_task_with_an_open_dependency_is_blocked() {
        let open = Task {
            completed_at: None,
            ..fixed_task()
        };
        let mut done_dependency = open.clone();
        done_dependency.depends_on[0].completed_at = Some(at("2026-11-09T07:15:00Z"));
        let blocked = [&open, &done_dependency, &fixed_task()].map(Task::is_blocked);
        assert_eq!(blocked, [true, false, false]);
    }

    #[test]
    fn a_blocked_task_says_so_on_the_wire() {
        let open = Task {
            completed_at: None,
            ..fixed_task()
        };
        assert_eq!(serde_json::to_value(&open).unwrap()["blocked"], true);
    }

    #[test]
    fn a_task_keeps_its_wire_form() {
        let task = fixed_task();
        let json = serde_json::to_value(&task).unwrap();
        assert_eq!(
            json,
            json!({
                "id": "00000000-0000-0000-0000-000000000001",
                "short_id": "000001",
                "project_id": "00000000-0000-0000-0000-000000000002",
                "parent_id": "00000000-0000-0000-0000-000000000003",
                "title": "write tests",
                "notes_md": "the *notes*",
                "notes_hash": "11e9107d3d3dce5f",
                "due_date": "2026-11-09",
                "due_time": "10:00:00",
                "stage": null,
                "completed_from": null,
                "stage_entered_at": null,
                "completed_at": "2026-11-09T07:15:00Z",
                "position": 1.5,
                "created_at": "2026-11-08T10:00:00Z",
                "updated_at": "2026-11-08T10:00:00.123456Z",
                "deleted_at": null,
                "labels": [{
                    "id": "00000000-0000-0000-0000-000000000004",
                    "project_id": "00000000-0000-0000-0000-000000000002",
                    "name": "type/bug",
                    "color": "d93f0b",
                    "description": "",
                }],
                "comments": [{
                    "id": "00000000-0000-0000-0000-000000000005",
                    "short_id": "000005",
                    "task_id": "00000000-0000-0000-0000-000000000001",
                    "body_md": "a *thought*",
                    "author": "Diego",
                    "created_at": "2026-11-08T11:00:00Z",
                    "kind": "note",
                    "options": [],
                    "reply_to": null,
                    "withdrawn_at": null,
                }],
                "links": [{
                    "id": "00000000-0000-0000-0000-000000000006",
                    "short_id": "000006",
                    "source": "github:github.com/xleon/nudo",
                    "kind": "pull_request",
                    "remote_id": "42",
                    "url": "https://github.com/xleon/nudo/pull/42",
                    "title": "",
                    "state": "",
                    "name": "",
                }],
                "depends_on": [{
                    "id": "00000000-0000-0000-0000-000000000007",
                    "short_id": "000007",
                    "project_id": "00000000-0000-0000-0000-000000000002",
                    "title": "first",
                    "completed_at": null,
                }],
                "blocks": [],
                "blocked": false,
            })
        );
        assert_eq!(serde_json::from_value::<Task>(json).unwrap(), task);

        let bare = Task {
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
            ..fixed_task()
        };
        let mut json = serde_json::to_value(&bare).unwrap();
        assert_eq!(json["labels"], json!([]));
        assert_eq!(json["comments"], json!([]));
        assert_eq!(json["links"], json!([]));
        // An older server sends no labels, no comments and no links.
        json.as_object_mut().unwrap().remove("labels");
        json.as_object_mut().unwrap().remove("comments");
        json.as_object_mut().unwrap().remove("links");
        assert_eq!(serde_json::from_value::<Task>(json).unwrap(), bare);

        let top = Task {
            parent_id: None,
            ..fixed_task()
        };
        let json = serde_json::to_value(&top).unwrap();
        assert_eq!(json["parent_id"], json!(null));
        assert_eq!(serde_json::from_value::<Task>(json).unwrap(), top);
    }

    #[test]
    fn a_task_stage_is_always_sent_and_may_be_missing_or_unknown_when_read() {
        let staged = Task {
            stage: Some(StageId::ON_REVIEW),
            ..fixed_task()
        };
        let mut json = serde_json::to_value(&staged).unwrap();
        assert_eq!(json["stage"], "on-review");
        assert_eq!(
            serde_json::from_value::<Task>(json.clone()).unwrap(),
            staged
        );
        // Any other id is kept; a text that is not an id reads as unknown.
        json["stage"] = json!("blocked");
        let kept = serde_json::from_value::<Task>(json.clone()).unwrap();
        assert_eq!(kept.stage, StageId::parse("blocked"));
        json["stage"] = json!("Not an id");
        let read = serde_json::from_value::<Task>(json.clone()).unwrap();
        assert_eq!(read.stage, Some(StageId::UNKNOWN));
        // An older server sends none.
        json.as_object_mut().unwrap().remove("stage");
        assert_eq!(serde_json::from_value::<Task>(json).unwrap().stage, None);
        let unstaged = serde_json::to_value(fixed_task()).unwrap();
        assert_eq!(unstaged["stage"], json!(null));
    }

    #[test]
    fn a_task_completed_from_is_always_sent_and_may_be_missing_when_read() {
        let done = Task {
            completed_from: Some(StageId::ON_REVIEW),
            ..fixed_task()
        };
        let mut json = serde_json::to_value(&done).unwrap();
        assert_eq!(json["completed_from"], "on-review");
        assert_eq!(serde_json::from_value::<Task>(json.clone()).unwrap(), done);
        // An older server sends none.
        json.as_object_mut().unwrap().remove("completed_from");
        assert_eq!(
            serde_json::from_value::<Task>(json).unwrap().completed_from,
            None
        );
        let plain = serde_json::to_value(fixed_task()).unwrap();
        assert_eq!(plain["completed_from"], json!(null));
    }

    #[test]
    fn task_patch_tells_a_missing_stage_from_a_cleared_one() {
        let patch: TaskPatch = serde_json::from_value(json!({ "stage": "in-progress" })).unwrap();
        assert_eq!(patch.stage, Some(Some(StageId::IN_PROGRESS)));
        let patch: TaskPatch = serde_json::from_value(json!({ "stage": null })).unwrap();
        assert_eq!(patch.stage, Some(None));
        let patch: TaskPatch = serde_json::from_value(json!({})).unwrap();
        assert_eq!(patch.stage, None);
        assert_eq!(serde_json::to_value(&patch).unwrap(), json!({}));
        let clear = TaskPatch {
            stage: Some(None),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&clear).unwrap(),
            json!({ "stage": null })
        );
    }

    #[test]
    fn a_comment_without_an_author_reads_with_an_empty_one() {
        let comment = fixed_task().comments.remove(0);
        let mut json = serde_json::to_value(&comment).unwrap();
        assert_eq!(json["author"], "Diego");
        json.as_object_mut().unwrap().remove("author");
        let read = serde_json::from_value::<Comment>(json).unwrap();
        assert_eq!(read.author, "");
    }

    #[test]
    fn task_counts_are_keyed_by_uuid_strings() {
        let count = TaskCount {
            total: 5,
            by_project: [
                (ProjectId::from_uuid(Uuid::from_u128(2)), 3),
                (ProjectId::from_uuid(Uuid::from_u128(1)), 2),
            ]
            .into(),
        };
        let json = serde_json::to_string(&count).unwrap();
        assert_eq!(
            json,
            r#"{"total":5,"by_project":{"00000000-0000-0000-0000-000000000001":2,"00000000-0000-0000-0000-000000000002":3}}"#
        );
        assert_eq!(serde_json::from_str::<TaskCount>(&json).unwrap(), count);
    }

    #[test]
    fn a_project_path_and_a_new_task_keep_their_wire_form() {
        let path = ProjectPath {
            project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
            path: "/src/nudo".into(),
        };
        let json = serde_json::to_value(&path).unwrap();
        assert_eq!(
            json,
            json!({ "project_id": "00000000-0000-0000-0000-000000000002", "path": "/src/nudo" })
        );
        assert_eq!(serde_json::from_value::<ProjectPath>(json).unwrap(), path);

        let new = NewTask {
            project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
            parent_id: Some(TaskId::from_uuid(Uuid::from_u128(3))),
            title: "t".into(),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&new).unwrap(),
            json!({
                "project_id": "00000000-0000-0000-0000-000000000002",
                "parent_id": "00000000-0000-0000-0000-000000000003",
                "title": "t",
                "notes_md": "",
                "due_date": null,
                "due_time": null,
            })
        );
        let moved = TaskPatch {
            project_id: Some(ProjectId::from_uuid(Uuid::from_u128(2))),
            ..Default::default()
        };
        let json = serde_json::to_value(&moved).unwrap();
        assert_eq!(
            json,
            json!({ "project_id": "00000000-0000-0000-0000-000000000002" })
        );
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), moved);
    }

    #[test]
    fn a_summary_from_an_older_server_has_no_overdue_tasks() {
        let json = serde_json::json!({
            "id": ProjectId::now_v7(),
            "key": "k",
            "name": "n",
            "kind": "git",
            "created_at": Utc::now(),
            "updated_at": Utc::now(),
            "archived_at": null,
            "stages": [],
            "open_tasks": 3,
        });
        let summary: ProjectSummary = serde_json::from_value(json).unwrap();
        assert_eq!((summary.open_tasks, summary.overdue_tasks), (3, 0));
    }

    #[test]
    fn tasks_serialize_with_their_short_id() {
        let now = Utc::now();
        let task = Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            id: TaskId::now_v7(),
            project_id: ProjectId::now_v7(),
            parent_id: None,
            title: "write tests".into(),
            notes_md: String::new(),
            due_date: NaiveDate::from_ymd_opt(2026, 10, 21),
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        };
        let json = serde_json::to_value(&task).unwrap();
        let short = json["short_id"].as_str().unwrap();
        assert_eq!(short, short_id(&task.id));
        assert_eq!(short.len(), SHORT_ID_LEN);
        assert!(task.id.to_string().ends_with(short));
        assert_eq!(serde_json::from_value::<Task>(json).unwrap(), task);
    }

    #[test]
    fn task_patch_only_sends_what_changes() {
        let rename = TaskPatch {
            title: Some("new".into()),
            ..Default::default()
        };
        let json = serde_json::to_value(&rename).unwrap();
        assert_eq!(json, serde_json::json!({ "title": "new" }));
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), rename);

        let clear = TaskPatch {
            due_date: Some(None),
            ..Default::default()
        };
        let json = serde_json::to_value(&clear).unwrap();
        assert_eq!(json, serde_json::json!({ "due_date": null }));
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), clear);

        let set = TaskPatch {
            due_date: Some(NaiveDate::from_ymd_opt(2026, 10, 21)),
            ..Default::default()
        };
        let json = serde_json::to_value(&set).unwrap();
        assert_eq!(json, serde_json::json!({ "due_date": "2026-10-21" }));

        // The time is left out when the patch does not carry it, and `HH:MM` is read.
        let patch: TaskPatch = serde_json::from_value(json!({ "due_time": "09:15" })).unwrap();
        assert_eq!(patch.due_time, Some(NaiveTime::from_hms_opt(9, 15, 0)));
        let patch: TaskPatch = serde_json::from_value(json!({ "due_time": null })).unwrap();
        assert_eq!(patch.due_time, Some(None));
        let patch: TaskPatch = serde_json::from_value(json!({})).unwrap();
        assert_eq!(patch.due_time, None);
        assert_eq!(serde_json::to_value(&patch).unwrap(), json!({}));
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), set);
    }

    #[test]
    fn task_patch_tells_a_missing_parent_from_the_top_level() {
        let top = TaskPatch {
            parent_id: Some(None),
            ..Default::default()
        };
        let json = serde_json::to_value(&top).unwrap();
        assert_eq!(json, serde_json::json!({ "parent_id": null }));
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), top);

        let under = TaskPatch {
            parent_id: Some(Some(TaskId::from_uuid(Uuid::from_u128(3)))),
            ..Default::default()
        };
        let json = serde_json::to_value(&under).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "parent_id": "00000000-0000-0000-0000-000000000003" })
        );
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), under);

        let rename = serde_json::from_value::<TaskPatch>(serde_json::json!({ "title": "t" }));
        assert_eq!(rename.unwrap().parent_id, None);
    }

    #[test]
    fn label_changes_are_sent_only_when_there_are_some() {
        let relabel = TaskPatch {
            add_labels: vec!["bug".into()],
            remove_labels: vec!["type/ui".into()],
            ..Default::default()
        };
        let json = serde_json::to_value(&relabel).unwrap();
        assert_eq!(
            json,
            json!({ "add_labels": ["bug"], "remove_labels": ["type/ui"] })
        );
        assert_eq!(serde_json::from_value::<TaskPatch>(json).unwrap(), relabel);

        let new = NewTask {
            title: "t".into(),
            labels: vec!["bug".into()],
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&new).unwrap()["labels"],
            json!(["bug"])
        );
        let parsed: NewTask = serde_json::from_value(json!({
            "project_id": "00000000-0000-0000-0000-000000000002",
            "title": "t",
        }))
        .unwrap();
        assert_eq!(parsed.labels, Vec::<String>::new());
    }

    #[test]
    fn a_label_summary_is_the_label_with_its_count() {
        let summary = LabelSummary {
            label: fixed_task().labels.remove(0),
            open_tasks: 3,
        };
        let json = serde_json::to_value(&summary).unwrap();
        assert_eq!(json["name"], "type/bug");
        assert_eq!(json["open_tasks"], 3);
        assert_eq!(
            serde_json::from_value::<LabelSummary>(json).unwrap(),
            summary
        );

        let id = LabelId::from_uuid(Uuid::from_u128(4));
        assert_eq!(id.to_string().parse::<LabelId>().unwrap(), id);
        assert_eq!(id.as_uuid(), Uuid::from_u128(4));
        assert_ne!(LabelId::now_v7(), LabelId::default());
    }

    #[test]
    fn a_comment_keeps_its_wire_form_and_its_short_id() {
        let comment = fixed_task().comments.remove(0);
        assert_eq!(comment.short_id(), "000005");
        let json = serde_json::to_value(&comment).unwrap();
        assert_eq!(json["short_id"], "000005");
        assert_eq!(serde_json::from_value::<Comment>(json).unwrap(), comment);

        let id = CommentId::from_uuid(Uuid::from_u128(5));
        assert_eq!(id.to_string().parse::<CommentId>().unwrap(), id);
        assert_eq!(id.as_uuid(), Uuid::from_u128(5));
        assert_ne!(CommentId::now_v7(), CommentId::default());
    }

    #[test]
    fn a_link_keeps_its_wire_form_and_its_short_id() {
        let link = fixed_task().links.remove(0);
        assert_eq!(link.short_id(), "000006");
        let json = serde_json::to_value(&link).unwrap();
        assert_eq!(json["short_id"], "000006");
        assert_eq!(serde_json::from_value::<TaskLink>(json).unwrap(), link);

        let id = LinkId::from_uuid(Uuid::from_u128(6));
        assert_eq!(id.to_string().parse::<LinkId>().unwrap(), id);
        assert_eq!(id.as_uuid(), Uuid::from_u128(6));
        assert_ne!(LinkId::now_v7(), LinkId::default());
    }

    #[test]
    fn a_project_kind_of_a_newer_server_reads_as_unknown() {
        let newer = serde_json::from_value::<ProjectKind>(json!("cloud")).unwrap();
        assert_eq!(newer, ProjectKind::Unknown);
        assert_eq!(serde_json::to_value(newer).unwrap(), json!("unknown"));
        assert_eq!(ProjectKind::Unknown.as_str(), "unknown");
        assert_eq!(ProjectKind::parse("unknown"), None);
    }

    #[test]
    fn a_link_kind_of_a_newer_server_reads_as_unknown() {
        let newer = serde_json::from_value::<LinkKind>(json!("commit")).unwrap();
        assert_eq!(newer, LinkKind::Unknown);
        assert_eq!(serde_json::to_value(newer).unwrap(), json!("unknown"));
        assert_eq!(LinkKind::Unknown.as_str(), "unknown");
        assert_eq!(LinkKind::parse("unknown"), None);
    }

    #[test]
    fn a_whole_project_and_task_survive_a_kind_of_a_newer_server() {
        let mut task = serde_json::to_value(fixed_task()).unwrap();
        task["links"][0]["kind"] = json!("commit");
        let task = serde_json::from_value::<Task>(task).unwrap();
        assert_eq!(task.links[0].kind, LinkKind::Unknown);

        let project = Project {
            id: ProjectId::from_uuid(Uuid::from_u128(2)),
            key: "k".into(),
            name: "n".into(),
            kind: ProjectKind::Git,
            created_at: task.created_at,
            updated_at: task.updated_at,
            archived_at: None,
            stages: Vec::new(),
        };
        let mut json = serde_json::to_value(&project).unwrap();
        json["kind"] = json!("cloud");
        let read = serde_json::from_value::<Project>(json).unwrap();
        assert_eq!(read.kind, ProjectKind::Unknown);
    }

    #[test]
    fn link_kinds_and_states_read_and_write_their_text() {
        for kind in [LinkKind::Issue, LinkKind::PullRequest, LinkKind::Link] {
            assert_eq!(LinkKind::parse(kind.as_str()), Some(kind));
            assert_eq!(serde_json::to_value(kind).unwrap(), json!(kind.as_str()));
        }
        assert_eq!(LinkKind::parse("merge_request"), None);

        let states = [
            LinkState::Open,
            LinkState::Closed,
            LinkState::Merged,
            LinkState::Deleted,
            LinkState::Unknown,
        ];
        for state in states {
            assert_eq!(LinkState::parse(state.as_str()), state);
            let json = serde_json::to_value(state).unwrap();
            assert_eq!(json, json!(state.as_str()));
            assert_eq!(serde_json::from_value::<LinkState>(json).unwrap(), state);
        }
        // A state of a newer server reads as unknown.
        assert_eq!(LinkState::parse("locked"), LinkState::Unknown);
        let newer = serde_json::from_value::<LinkState>(json!("locked")).unwrap();
        assert_eq!(newer, LinkState::Unknown);
    }
}
