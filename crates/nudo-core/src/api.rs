//! Types that exist only because of the HTTP API, shared by nudod and its clients. Tasks,
//! projects and backups keep their own types in [`crate::model`] and [`crate::backup`].

use std::collections::BTreeMap;
use std::path::PathBuf;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::{
    Comment, CommentKind, Project, ProjectId, Rgb, Role, StageDef, StageId, Task, TaskId,
};
use crate::project::ProjectIdentity;

mod pair_link;
pub use pair_link::PairLink;

/// Request header that nudo clients send on every request, with a value such as
/// `nudo/0.1.0+4485354`. A nudod without a token refuses writes that lack it (403
/// `cross_site`): a web page can only add a custom header to a cross-site request after a
/// CORS preflight, and nudod answers no preflight, so a page cannot write to it. Any
/// value is accepted. Lowercase, as `HeaderName` wants it; header names are
/// case-insensitive on the wire.
pub const CLIENT_HEADER: &str = "nudo-client";

/// Request header with the session id of the `nudo` process that sends it, a UUID (written
/// `Nudo-Session-Id` in the docs). nudod echoes it as [`EventEnvelope::session_id`] in the
/// events that the request causes, so that a client can tell its own writes from the
/// others' (ADR 0026). It is not a credential, and a missing or malformed one is ignored.
/// Lowercase, like [`CLIENT_HEADER`].
pub const SESSION_HEADER: &str = "nudo-session-id";

/// Response header of `GET /events` that says the server resumes a stream from the
/// `Last-Event-ID` of the request (written `Nudo-Events-Resumable` in the docs). A server
/// that does not send it keeps no log, and a client that reconnects must reload.
/// Lowercase, like [`CLIENT_HEADER`].
pub const RESUMABLE_HEADER: &str = "nudo-events-resumable";

/// Response header of `GET /events` with the cursor of the newest event in the log when the
/// stream opened (written `Nudo-Events-Cursor` in the docs), `<seq>.<tag>` like
/// [`EventEnvelope::cursor`]; absent when the log is empty. A client that has no cursor yet
/// resumes after it, so that a stream that sees no event is still resumable.
/// Lowercase, like [`CLIENT_HEADER`].
pub const CURSOR_HEADER: &str = "nudo-events-cursor";

/// Answer of `GET /health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Health {
    pub status: String,
    pub version: String,
    /// The level of the API the server speaks ([`API_VERSION`]); 0 from a server that does
    /// not say, which is an older one (ADR 0051).
    #[serde(default)]
    pub api_version: u32,
}

/// The level of the API this build of `nudod` speaks, published in [`Health::api_version`].
/// It goes up when a route or a field that clients need appears, never for a fix (ADR 0051).
///
/// - 0: before devices (also what a server that does not say reports).
/// - 1: has devices and pairing.
/// - 2: has dependencies between tasks and the `unblocked` filter.
/// - 3: `POST /tasks` honours a client-chosen id (ADR 0068).
/// - 4: `POST /projects/{id}/rekey` changes the key of a project (ADR 0071).
/// - 5: a task has a stage, and the `stage` filter (ADR 0072).
/// - 6: `GET /projects/{id}/completions` gives a project's completions in UTC quarter hours
///   (ADR 0088).
/// - 7: several tasks can link the same item, and `GET /links/tasks` finds them all
///   (ADR 0094).
/// - 8: a task has `completed_from`, the stage it had when it was completed (ADR 0099).
/// - 9: adding a comment also announces `comment_added` on `/events` (ADR 0100).
/// - 10: a link has a `name` the user gives it, set by `AddLink.name` (ADR 0104).
/// - 11: comments have a `kind`, `options`, `reply_to` and `withdrawn_at`, a question moves
///   its task to `needs-input`, and a task with open questions cannot go to another stage
///   (`open_questions`, 409; losing the stage is allowed, ADR 0114); `POST /comments/{id}/withdraw` (ADR 0103).
/// - 12: a project has its own `stages`, set by `PUT /projects/{id}/stages`, and a task's
///   stage must be one of them (`stage_not_in_project`; `stage_in_use`, 409) (ADR 0112).
/// - 13: a task patch can add text to the notes with `notes_append` and `notes_prepend`
///   instead of replacing them.
/// - 14: a task patch can carry `if_notes_hash` and is refused with `notes_changed` (409) if
///   the notes changed; tasks have a `notes_hash` (ADR 0115).
/// - 15: a task keeps the previous versions of its notes, read with
///   `GET /tasks/{task}/notes/history`, and a task patch can carry the `author` of the
///   change (ADR 0116).
/// - 16: a task has `stage_entered_at`, when it entered its current stage (ADR 0117).
/// - 17: `GET /completions` gives the completion history of every project together
///   (ADR 0123).
/// - 18: a stage has a `tone`, a colour of the terminal or a role of the theme, and the
///   server writes its `color` and `color_light` from it (ADR 0137).
/// - 19: `PATCH /labels/{id}` renames and recolours a label, `DELETE /labels/{id}` removes
///   it, and `labels_changed` joins `/events` (ADR 0144).
/// - 20: the `tone` of a stage can also be a mixed one (`orange`, `lime`, `teal`, `azure`,
///   `violet` or `pink`; ADR 0146). A server below it reads the tone as none and keeps the
///   colours.
/// - 21: `GET /me`, `GET /users` and `POST /users/invitations` (an admin invites a user with
///   a code that works for 24 hours), and `POST /pair` takes a `device_name` for the first
///   device of an invited user (ADR 2026-12-20, users join an instance by invitation).
/// - 22: a project has a `role` (what the user who asks is on it) and `shared`, and
///   `GET`/`POST /projects/{id}/members` and `DELETE /projects/{id}/members/{user}` list,
///   add and remove its members.
/// - 23: `DELETE /users/{id}` removes a user (admin only).
/// - 24: subtasks nest without a depth limit, and deleting, restoring, moving to a project
///   and `TaskFilter::descendants` reach the whole subtree (ADR 2026-12-24, tasks nest
///   without a depth limit).
/// - 25: sharing a project invites the user: `GET /invitations`,
///   `POST /invitations/{project}/accept` and `DELETE /invitations/{project}`, and a member
///   has `pending` (ADR 2026-12-25, sharing a project invites the user).
/// - 26: a task patch can say with `continues_edit` that it goes on with the edit that wrote
///   the notes it replaces, which are then not kept as a version (ADR 2026-12-25, the saves
///   of one notes edit leave one version).
/// - 27: `POST /projects` creates a project from a name, without a directory, with an id the
///   client chooses, and the invitation to one has no keys to show (ADR 2026-12-26, a list
///   is a project without paths).
pub const API_VERSION: u32 = 27;

/// The API level of a server with `POST /projects`: one below it has no way to create a
/// project without a directory.
pub const API_VERSION_CREATE_PROJECT: u32 = 27;

/// The API level of a server that reads `TaskPatch::continues_edit`: one below it ignores it
/// and keeps a version on every save, so a client that saves the notes as they are typed
/// would push the older versions out of the history.
pub const API_VERSION_CONTINUED_NOTES: u32 = 26;

/// The API level that project invitations need: on a server below it sharing takes effect at
/// once and there is nothing to accept.
pub const API_VERSION_PROJECT_INVITATIONS: u32 = 25;

/// The API level of a server that nests tasks without a depth limit. No client requires it:
/// it is there for older ones to show their notice.
pub const API_VERSION_NESTED_TASKS: u32 = 24;

/// The API level that project members need: a server below it has no
/// `/projects/{id}/members`, so `nudo project share`, `unshare` and `members` refuse it.
pub const API_VERSION_MEMBERS: u32 = 22;

/// The API level that removing a user needs: a server below it has no `DELETE /users/{id}`,
/// so `nudo user rm` refuses it.
pub const API_VERSION_REMOVE_USER: u32 = 23;

/// The API level that users need: a server below it has no `GET /me`, `GET /users` or
/// `POST /users/invitations`, so `nudo user` refuses it.
pub const API_VERSION_USERS: u32 = 21;

/// The API level that devices and pairing need: `nudo login` and `nudo device` refuse a
/// server below it.
pub const API_VERSION_DEVICES: u32 = 1;

/// The API level that dependencies between tasks need: a server below it ignores the
/// `unblocked` filter, so `nudo dep` and `nudo ls --unblocked` refuse it.
pub const API_VERSION_DEPENDENCIES: u32 = 2;

/// The API level that a client-chosen task id needs: a server below it ignores the `id` of a
/// new task silently, so a client that retries a creation requires it (ADR 0068).
pub const API_VERSION_CLIENT_IDS: u32 = 3;

/// The API level that changing the key of a project needs: a server below it has no
/// `POST /projects/{id}/rekey`, so `nudo link` from a repo with a remote refuses it (ADR 0071).
pub const API_VERSION_REKEY: u32 = 4;

/// The API level that task stages need: a server below it ignores the `stage` of a task and
/// of the filter, so a client that sets or filters by stage requires it (ADR 0072).
pub const API_VERSION_STAGES: u32 = 5;

/// The API level that a project's completion history needs: a server below it has no
/// `GET /projects/{id}/completions` (ADR 0088).
pub const API_VERSION_COMPLETIONS: u32 = 6;

/// The API level that the completion history of every project needs: a server below it has
/// no `GET /completions` (ADR 0123).
pub const API_VERSION_ALL_COMPLETIONS: u32 = 17;

/// The API level that shared links need: a server below it has no `GET /links/tasks`, and
/// answers `link_taken` when a second task links an item (ADR 0094).
pub const API_VERSION_SHARED_LINKS: u32 = 7;

/// The API level that the `comment_added` event needs: a server below it never sends it, so
/// a client that follows new comments requires it (ADR 0100).
pub const API_VERSION_COMMENT_EVENTS: u32 = 9;

/// The API level that link names need: a server below it ignores the `name` of `AddLink`
/// silently, so a client that passes one requires it (ADR 0104).
pub const API_VERSION_LINK_NAMES: u32 = 10;

/// The API level that questions need: a server below it drops the `kind`, `options` and
/// `reply_to` of a new comment and has no `POST /comments/{id}/withdraw` (ADR 0103).
pub const API_VERSION_QUESTIONS: u32 = 11;

/// The API level that per-project stages need: a server below it has no
/// `PUT /projects/{id}/stages` and lets a task have any stage (ADR 0112).
pub const API_VERSION_STAGES_CONFIG: u32 = 12;

/// The API level that adding to a task's notes needs: a server below it ignores
/// `notes_append` and `notes_prepend` and answers success without changing anything.
pub const API_VERSION_NOTES_EXTEND: u32 = 13;

/// The API level that the notes precondition needs: a server below it ignores
/// `if_notes_hash` and overwrites the notes without checking anything (ADR 0115).
pub const API_VERSION_NOTES_PRECONDITION: u32 = 14;

/// The API level that the history of a task's notes needs: a server below it has no
/// `GET /tasks/{task}/notes/history`, and ignores the `author` of a patch (ADR 0116).
pub const API_VERSION_NOTES_HISTORY: u32 = 15;

/// The API level that stage tones need: a server below it drops the `tone` of a stage and
/// keeps only its colours (ADR 0137).
pub const API_VERSION_STAGE_TONE: u32 = 18;

/// The API level that editing labels needs: a server below it has no `PATCH /labels/{id}`
/// or `DELETE /labels/{id}` (ADR 0144).
pub const API_VERSION_LABEL_EDIT: u32 = 19;

/// The API level that the mixed stage tones need: a server below it reads them as no tone
/// and keeps only the colours of the stage (ADR 0146). Level 19 belongs to the label edit.
pub const API_VERSION_MIXED_TONES: u32 = 20;

/// Body of every error response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct ErrorBody {
    /// For people.
    pub error: String,
    /// For programs: it doesn't change when the wording does.
    pub code: String,
    /// What a `not_found` or `ambiguous` error was about (`task`, `comment`, `link`, ...), so
    /// that a client words the error itself. A text, not an enum: a client that does not
    /// know an entity keeps working. Absent in other errors and in older servers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<String>,
    /// What the lookup named: the ID or fragment, the label name or the URL. Goes with `entity`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Why an `invalid` error was refused, when the reason has a name (`title_empty`,
    /// `id_too_short`, ...), so that a client words it itself. A text, not an enum: a
    /// client that does not know a reason falls back to `error`. Absent in other errors and
    /// in older servers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The values the wording of `reason` needs, by name. Empty without a `reason`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, String>,
}

/// How long a pairing code works, in minutes (ADR 0048).
pub const PAIRING_CODE_MINUTES: i64 = 10;

/// How long the code of an invitation to a new user works, in hours.
pub const INVITATION_CODE_HOURS: i64 = 24;

/// The characters of a pairing code: Crockford base32, which has no `I`, `L`, `O` or `U`.
pub const PAIRING_ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// How many characters a pairing code has, without its hyphen.
pub const PAIRING_CODE_LEN: usize = 8;

/// A pairing code as it is compared and stored: uppercase, without hyphens or spaces, so
/// that `abcd-efgh` and `ABCD EFGH` are the code `ABCDEFGH`.
pub fn normalize_pairing_code(code: &str) -> String {
    code.chars()
        .filter(|c| *c != '-' && !c.is_whitespace())
        .flat_map(char::to_uppercase)
        .collect()
}

/// A normalised pairing code as people read it: `ABCD-EFGH`.
pub fn display_pairing_code(code: &str) -> String {
    match code.split_at_checked(PAIRING_CODE_LEN / 2) {
        Some((head, tail)) if !tail.is_empty() => format!("{head}-{tail}"),
        _ => code.to_string(),
    }
}

/// Body of `POST /devices/pairings`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct CreatePairing {
    /// What the new device will be called.
    pub device_name: String,
}

/// Answer of `POST /devices/pairings`: a code that works once until `expires_at`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Pairing {
    /// As people read it, `ABCD-EFGH`.
    pub code: String,
    pub expires_at: DateTime<Utc>,
}

/// Body of `POST /pair`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct PairRequest {
    /// As typed: it is normalised before it is looked up.
    pub code: String,
    /// What the first device of an invited user is called; their name when absent. A code for
    /// a device has its name already, and ignores this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_name: Option<String>,
}

/// Body of `POST /users/invitations`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct CreateInvitation {
    /// What the user will be called once they redeem the code.
    pub name: String,
}

/// An element of the answer of `GET /projects/{id}/members`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct ProjectMember {
    pub user_id: Uuid,
    pub name: String,
    pub role: Role,
    /// When they became a member, or when they were invited while `pending`.
    pub added_at: DateTime<Utc>,
    /// They were invited and have not accepted, so they do not reach the project yet.
    #[serde(default)]
    pub pending: bool,
}

/// An element of the answer of `GET /invitations`: a project someone wants to share with the
/// user who asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct ProjectInvitation {
    pub project_id: ProjectId,
    /// What the project is called.
    pub name: String,
    /// Every key of the project, its own first. A repo of the user with one of the keys they
    /// accept leads to this project from then on, so a client shows them all.
    #[serde(default)]
    pub keys: Vec<String>,
    pub role: Role,
    /// The name of the user who shares it.
    pub invited_by: String,
    pub invited_at: DateTime<Utc>,
}

/// Body of `POST /invitations/{project}/accept`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct AcceptInvitation {
    /// The keys the user was shown. One the project got since is not accepted.
    #[serde(default)]
    pub keys: Vec<String>,
}

/// Body of `POST /projects/{id}/members`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct AddMember {
    pub user_id: Uuid,
    /// What the user will be on the project. Only `editor`: a project has one owner.
    #[serde(default = "editor")]
    pub role: Role,
}

const fn editor() -> Role {
    Role::Editor
}

/// Answer of `GET /me` and an element of the answer of `GET /users`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct User {
    pub id: Uuid,
    pub name: String,
    /// Whether they manage the instance: users, backups and the server.
    #[serde(default)]
    pub is_admin: bool,
}

/// Answer of `POST /pair`: the token of the new device's session, which is shown only here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Paired {
    pub token: String,
    /// The name the device was given when its code was created.
    pub device: String,
}

/// One element of the answer of `GET /devices`: a device whose session is not revoked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Device {
    pub id: Uuid,
    pub device_name: String,
    pub created_at: DateTime<Utc>,
    /// The last request the device made, as far as the server knows; `None` if it has made
    /// none.
    #[serde(default)]
    pub last_used_at: Option<DateTime<Utc>>,
    /// It is the device that made this request.
    #[serde(default)]
    pub current: bool,
}

/// Body of `POST /projects/resolve` and `POST /projects/init`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolveRequest {
    #[serde(flatten)]
    pub identity: ProjectIdentity,
    pub machine: String,
    /// `false` leaves a git repo with no project as 404 `no_project` instead of creating one.
    #[serde(default = "default_create")]
    pub create: bool,
}

fn default_create() -> bool {
    true
}

/// Body of `POST /projects/{id}/paths`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkPathRequest {
    pub machine: String,
    pub path: PathBuf,
}

/// Body of `POST /projects/{id}/move`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveProjectRequest {
    pub machine: String,
    pub from: PathBuf,
    pub to: PathBuf,
}

/// Body of `POST /projects/{id}/rekey`: the project takes the keys of the repo at
/// `identity.root` (ADR 0071).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RekeyProjectRequest {
    #[serde(flatten)]
    pub identity: ProjectIdentity,
    pub machine: String,
    /// A path of the project that stops being one, as in [`MoveProjectRequest`].
    #[serde(default)]
    pub from: Option<PathBuf>,
}

/// Body of `POST /projects`: a project without a directory, to be given paths later or never.
///
/// The client chooses `id`, a UUID v7, so that repeating the request creates nothing
/// (ADR 0068).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct CreateProject {
    pub id: ProjectId,
    pub name: String,
}

/// Body of `PATCH /projects/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct RenameProjectRequest {
    pub name: String,
}

/// Body of `PUT /projects/{id}/stages`: the stages the project has from now on, in order
/// (ADR 0112).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct SetStages {
    pub stages: Vec<StageDef>,
    /// Where the tasks of each stage that disappears go: to a stage of the new list, or to
    /// `null` for none. A disappearing stage with live tasks needs one.
    #[serde(default)]
    #[cfg_attr(
        feature = "json-schema",
        schemars(with = "BTreeMap<String, Option<String>>")
    )]
    pub moves: BTreeMap<StageId, Option<StageId>>,
}

/// Where to put a task relative to one of its siblings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    After(TaskId),
    Before(TaskId),
}

/// Body of `POST /tasks/{task}/reorder`: the sibling to sit next to. Exactly one of the two
/// must be set.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct ReorderRequest {
    /// Place the task right after this sibling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<TaskId>,
    /// Place the task right before this sibling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<TaskId>,
}

impl ReorderRequest {
    pub fn after(id: TaskId) -> Self {
        Self {
            after: Some(id),
            before: None,
        }
    }

    pub fn before(id: TaskId) -> Self {
        Self {
            after: None,
            before: Some(id),
        }
    }

    /// The placement asked for, or an error unless exactly one neighbour is set.
    pub fn anchor(&self) -> crate::Result<Anchor> {
        match (self.after, self.before) {
            (Some(id), None) => Ok(Anchor::After(id)),
            (None, Some(id)) => Ok(Anchor::Before(id)),
            _ => Err(crate::Error::Invalid(
                "give exactly one of 'after' and 'before'".into(),
            )),
        }
    }
}

/// Query of `GET /projects`: the client's "today", for the overdue counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct ProjectsQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub today: Option<NaiveDate>,
}

/// Query of `GET /projects/{id}/completions`: only the completions at or after `since`; the
/// whole history without it (ADR 0088).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct CompletionsQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<DateTime<Utc>>,
}

/// Answer of `GET /projects/{id}/completions`: the quarter hours with a completion, oldest
/// first (ADR 0088).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct CompletionHistory {
    #[serde(default)]
    pub slots: Vec<CompletionSlot>,
}

/// A UTC quarter hour and how many tasks were completed in it. Every time zone in use is a
/// multiple of 15 minutes, so a client assigns the slot to its local day without the server
/// knowing which day it is (ADR 0088).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct CompletionSlot {
    /// Start of the quarter hour.
    pub start: DateTime<Utc>,
    #[serde(default)]
    pub count: u32,
}

/// Query of `GET /projects/paths`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPathsQuery {
    pub machine: String,
}

/// Body of `POST /tasks/{task}/comments`: the comment, in Markdown (ADR 0030), and who
/// writes it, which the client resolved (ADR 0040); empty for none. `reply_to` names the
/// comment it answers by its ID or a fragment of it, `kind` makes it a question, and
/// `options` (which make it one too) are the answers it suggests (ADR 0103).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct AddComment {
    #[serde(default)]
    pub body_md: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub reply_to: Option<String>,
    #[serde(default)]
    pub kind: CommentKind,
    #[serde(default)]
    pub options: Vec<String>,
}

/// Body of `PATCH /comments/{comment}`: the comment's new body, in Markdown (ADR 0041).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct EditComment {
    #[serde(default)]
    pub body_md: String,
}

/// Body of `POST /tasks/{task}/dependencies`: the task that the one in the path waits for
/// (ADR 0059), by its full ID or a fragment of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct AddDependency {
    #[serde(default)]
    pub depends_on: String,
}

/// Body of `POST /tasks/{task}/links`: the issue or pull request to link (ADR 0038).
/// `service` names the forge of a host that is not a known one (ADR 0039); `new_remote`
/// asks for registering the item's repo as a remote of the task's project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct AddLink {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub service: Option<String>,
    #[serde(default)]
    pub new_remote: bool,
    /// The text the link shows in place of its short reference (ADR 0104): `None` leaves it
    /// as it is, `Some("")` removes it.
    #[serde(default)]
    pub name: Option<String>,
}

/// Query of `GET /links`: the item whose task to find, by its URL and, for a host that is
/// not a known one, its service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct LinkQuery {
    pub url: String,
    #[serde(default)]
    pub service: Option<String>,
}

/// Query of `GET /labels`: the project whose labels to list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct LabelsQuery {
    pub project: ProjectId,
}

/// Body of `PATCH /labels/{id}`: what to change about a label, nothing for what is left out
/// (ADR 0144). A name is checked like the ones tasks give (ADR 0029); the color is a fixed
/// RGB.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct UpdateLabel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Rgb>,
}

/// Query of `GET /search`, next to a [`TaskFilter`](crate::model::TaskFilter).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct SearchQuery {
    pub q: String,
}

/// A change pushed to `/events` subscribers so clients can refresh live.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub enum Event {
    TaskCreated {
        task: Task,
    },
    TaskUpdated {
        task: Task,
    },
    TaskDeleted {
        id: TaskId,
        project_id: ProjectId,
    },
    ProjectUpdated {
        project: Project,
    },
    ProjectDeleted {
        id: ProjectId,
    },
    /// A comment was added to a task (ADR 0100). It follows the `task_updated` of the same
    /// write; editing or deleting a comment sends only that one. It carries the comment, with
    /// its author and its task, but not the task, which `task_updated` already brought.
    CommentAdded {
        comment: Comment,
        project_id: ProjectId,
        /// The parent of the task commented on, if it is a subtask.
        parent_id: Option<TaskId>,
    },
    /// The labels of a project changed: one was renamed, recoloured or deleted (ADR 0144).
    /// The tasks that have it come as `task_updated` before it; a label that no task has
    /// comes only as this.
    LabelsChanged {
        project_id: ProjectId,
    },
    /// The subscriber fell behind and missed events: it should reload everything.
    Resync,
}

impl Event {
    /// The project the event is about; `None` for [`Event::Resync`], which is about none.
    pub fn project_id(&self) -> Option<ProjectId> {
        match self {
            Self::TaskCreated { task } | Self::TaskUpdated { task } => Some(task.project_id),
            Self::TaskDeleted { project_id, .. }
            | Self::CommentAdded { project_id, .. }
            | Self::LabelsChanged { project_id } => Some(*project_id),
            Self::ProjectUpdated { project } => Some(project.id),
            Self::ProjectDeleted { id } => Some(*id),
            Self::Resync => None,
        }
    }

    /// The SSE event name, which is also the `type` in the JSON.
    pub fn name(&self) -> &'static str {
        match self {
            Self::TaskCreated { .. } => "task_created",
            Self::TaskUpdated { .. } => "task_updated",
            Self::TaskDeleted { .. } => "task_deleted",
            Self::ProjectUpdated { .. } => "project_updated",
            Self::ProjectDeleted { .. } => "project_deleted",
            Self::CommentAdded { .. } => "comment_added",
            Self::LabelsChanged { .. } => "labels_changed",
            Self::Resync => "resync",
        }
    }
}

/// The `data` of every `/events` message: the event's own fields, flat, and the session
/// of the request that caused it, if that request sent [`SESSION_HEADER`].
///
/// ```text
/// {"type":"task_updated","task":{…},"session_id":"019a…"}
/// ```
///
/// An older client reads it as a plain [`Event`], which ignores the extra key; an older
/// server's data reads as an envelope without a session or a cursor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct EventEnvelope {
    #[serde(flatten)]
    pub event: Event,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<Uuid>,
    /// Where the event is in the server's event log, `<seq>.<tag>`: what a client sends back
    /// as `Last-Event-ID` to resume the stream after it. The same as the SSE `id:`. An event
    /// that was not logged, such as `resync`, has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl From<Event> for EventEnvelope {
    fn from(event: Event) -> Self {
        Self {
            event,
            session_id: None,
            cursor: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use serde_json::json;

    use super::*;
    use crate::model::{CommentId, ProjectKind};

    #[test]
    fn an_error_body_carries_its_reason_only_when_it_has_one() {
        let old: ErrorBody = serde_json::from_value(json!({ "error": "e", "code": "c" })).unwrap();
        assert_eq!(old.reason, None);
        assert!(old.args.is_empty());
        assert_eq!(
            serde_json::to_value(&old).unwrap(),
            json!({ "error": "e", "code": "c" })
        );

        let body = ErrorBody {
            reason: Some("title_too_long".into()),
            args: BTreeMap::from([("max".to_string(), "230".to_string())]),
            ..old
        };
        let value = serde_json::to_value(&body).unwrap();
        assert_eq!(value["reason"], "title_too_long");
        assert_eq!(value["args"], json!({ "max": "230" }));
        assert_eq!(serde_json::from_value::<ErrorBody>(value).unwrap(), body);
    }

    fn task() -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::now_v7(),
            project_id: ProjectId::now_v7(),
            parent_id: None,
            title: "a task".into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.5,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    fn project() -> Project {
        Project {
            id: ProjectId::now_v7(),
            key: "/tmp/a".into(),
            name: "a".into(),
            kind: ProjectKind::Dir,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            archived_at: None,
            stages: Vec::new(),
            role: Role::Owner,
            shared: false,
        }
    }

    fn events() -> [Event; 8] {
        [
            Event::TaskCreated { task: task() },
            Event::TaskUpdated { task: task() },
            Event::TaskDeleted {
                id: TaskId::now_v7(),
                project_id: ProjectId::now_v7(),
            },
            Event::ProjectUpdated { project: project() },
            Event::ProjectDeleted {
                id: ProjectId::now_v7(),
            },
            Event::Resync,
            Event::LabelsChanged {
                project_id: ProjectId::now_v7(),
            },
            Event::CommentAdded {
                comment: Comment {
                    id: CommentId::now_v7(),
                    task_id: TaskId::now_v7(),
                    body_md: "a comment".into(),
                    author: "someone".into(),
                    created_at: Utc::now(),
                    ..Comment::default()
                },
                project_id: ProjectId::now_v7(),
                parent_id: Some(TaskId::now_v7()),
            },
        ]
    }

    #[test]
    fn events_round_trip_with_their_name_as_type() {
        for event in events() {
            let json = serde_json::to_value(&event).unwrap();
            assert_eq!(json["type"], event.name());
            assert_eq!(serde_json::from_value::<Event>(json).unwrap(), event);
        }
    }

    #[test]
    fn every_event_but_resync_is_about_a_project() {
        for event in events() {
            assert_eq!(event.project_id().is_none(), event == Event::Resync);
        }
        let task = task();
        let id = task.project_id;
        assert_eq!(Event::TaskUpdated { task }.project_id(), Some(id));
    }

    #[test]
    fn envelopes_round_trip_with_and_without_a_session() {
        for event in events() {
            for (session_id, cursor) in [
                (None, None),
                (Some(Uuid::now_v7()), None),
                (Some(Uuid::now_v7()), Some("42.7".to_owned())),
            ] {
                let envelope = EventEnvelope {
                    event: event.clone(),
                    session_id,
                    cursor,
                };
                let json = serde_json::to_value(&envelope).unwrap();
                assert_eq!(json["type"], event.name());
                let parsed: EventEnvelope = serde_json::from_value(json).unwrap();
                assert_eq!(parsed, envelope);
            }
        }
    }

    #[test]
    fn an_envelope_is_the_event_with_the_session_beside_its_fields() {
        let session = Uuid::now_v7();
        for event in events() {
            let plain = serde_json::to_value(&event).unwrap();
            let without = serde_json::to_value(EventEnvelope::from(event.clone())).unwrap();
            assert_eq!(without, plain, "no session_id or cursor key without them");

            let envelope = EventEnvelope {
                event,
                session_id: Some(session),
                cursor: Some("42.7".to_owned()),
            };
            let mut with = serde_json::to_value(&envelope).unwrap();
            assert_eq!(with["session_id"], json!(session));
            assert_eq!(with["cursor"], json!("42.7"));
            with.as_object_mut().unwrap().remove("session_id");
            with.as_object_mut().unwrap().remove("cursor");
            assert_eq!(with, plain);
        }
    }

    #[test]
    fn old_clients_and_old_servers_read_each_other() {
        let session = Uuid::now_v7();
        for event in events() {
            // An old client reads a new server's envelope as a plain event.
            let envelope = EventEnvelope {
                event: event.clone(),
                session_id: Some(session),
                cursor: Some("42.7".to_owned()),
            };
            let new = serde_json::to_string(&envelope).unwrap();
            assert_eq!(serde_json::from_str::<Event>(&new).unwrap(), event);

            // A new client reads an old server's event as an envelope without a session.
            let old = serde_json::to_string(&event).unwrap();
            let parsed: EventEnvelope = serde_json::from_str(&old).unwrap();
            assert_eq!(parsed, EventEnvelope::from(event));
        }
    }

    #[test]
    fn deletions_and_reorders_keep_their_wire_form() {
        let deleted = Event::TaskDeleted {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
        };
        let json = serde_json::to_string(&deleted).unwrap();
        assert_eq!(
            json,
            r#"{"type":"task_deleted","id":"00000000-0000-0000-0000-000000000001","project_id":"00000000-0000-0000-0000-000000000002"}"#
        );
        assert_eq!(serde_json::from_str::<Event>(&json).unwrap(), deleted);

        let gone = Event::ProjectDeleted {
            id: ProjectId::from_uuid(Uuid::from_u128(2)),
        };
        let json = serde_json::to_string(&gone).unwrap();
        assert_eq!(
            json,
            r#"{"type":"project_deleted","id":"00000000-0000-0000-0000-000000000002"}"#
        );
        assert_eq!(serde_json::from_str::<Event>(&json).unwrap(), gone);

        let after = ReorderRequest::after(TaskId::from_uuid(Uuid::from_u128(1)));
        let json = serde_json::to_string(&after).unwrap();
        assert_eq!(json, r#"{"after":"00000000-0000-0000-0000-000000000001"}"#);
        assert_eq!(
            serde_json::from_str::<ReorderRequest>(&json).unwrap(),
            after
        );
        let before = ReorderRequest::before(TaskId::from_uuid(Uuid::from_u128(1)));
        let json = serde_json::to_string(&before).unwrap();
        assert_eq!(json, r#"{"before":"00000000-0000-0000-0000-000000000001"}"#);
        assert_eq!(
            serde_json::from_str::<ReorderRequest>(&json)
                .unwrap()
                .anchor()
                .unwrap(),
            Anchor::Before(TaskId::from_uuid(Uuid::from_u128(1)))
        );
    }

    #[test]
    fn resolve_request_is_flat_and_creates_by_default() {
        let wire = json!({
            "key": "/tmp/a",
            "name": "a",
            "kind": "dir",
            "root": "/tmp/a",
            "machine": "laptop",
        });
        let request: ResolveRequest = serde_json::from_value(wire.clone()).unwrap();
        assert!(request.create);
        assert_eq!(request.identity.root, PathBuf::from("/tmp/a"));

        let mut expected = wire;
        expected["create"] = json!(true);
        assert_eq!(serde_json::to_value(&request).unwrap(), expected);
    }
}
