//! Blocking HTTP client for the nudod API: one typed method per route, so routes and
//! their types are written here and nowhere else in the CLI or the TUI. The exception is
//! the `/events` stream, which `events` follows on its own long-lived connection.

use std::cell::Cell;
use std::sync::LazyLock;
use std::time::Duration;

use chrono::{DateTime, NaiveDate, Utc};
use nudo_core::api::{
    API_VERSION_NOTES_EXTEND, API_VERSION_NOTES_HISTORY, API_VERSION_NOTES_PRECONDITION,
    API_VERSION_QUESTIONS, AddComment, AddDependency, AddLink, CLIENT_HEADER, CompletionHistory,
    CompletionsQuery, CreatePairing, Device, EditComment, ErrorBody, Health, LabelsQuery,
    LinkPathRequest, LinkQuery, MoveProjectRequest, PairRequest, Paired, Pairing,
    ProjectPathsQuery, ProjectsQuery, RekeyProjectRequest, RenameProjectRequest, ReorderRequest,
    ResolveRequest, SESSION_HEADER, SearchQuery, SetStages,
};
use nudo_core::backup::{BackupStatus, Snapshot};
use nudo_core::model::{
    Comment, CommentKind, Completion, InitOutcome, LabelSummary, NewTask, NotesVersion, Project,
    ProjectId, ProjectPath, ProjectSummary, SearchHit, Task, TaskCount, TaskFilter, TaskId,
    TaskLink, TaskPatch,
};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::http::Response;
use ureq::{Agent, RequestBuilder};
use uuid::Uuid;

use crate::autostart::Starter;
use crate::client_settings::{Config, normalize_server_url};
use crate::error::{Error, Reason, Result, Subject};

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// `POST /backup` runs `VACUUM INTO` and an integrity check, which on a large database
/// can take well beyond the default timeout.
const BACKUP_TIMEOUT: Duration = Duration::from_secs(600);

/// `nudo export` reads every task of a large database in one response, which can take
/// well beyond the default timeout.
const EXPORT_TIMEOUT: Duration = Duration::from_secs(600);

/// The most of a response that is read. ureq stops at 10 MiB by default, which cuts a large
/// export short; the server is our own nudod, so the cap only guards against a runaway body.
const MAX_RESPONSE_BYTES: u64 = 1 << 30;

/// The session of this process: one per run of `nudo`, a TUI or a CLI command. It goes
/// with every request, and nudod echoes it in the events the request causes, so that the
/// TUI can tell its own writes from the others' (ADR 0026).
static SESSION: LazyLock<Uuid> = LazyLock::new(Uuid::now_v7);

/// What `add_comment` writes: a note, or a reply, a question or both.
#[derive(Debug, Clone, Copy, Default)]
pub struct NewComment<'a> {
    pub author: &'a str,
    pub body: &'a str,
    /// The comment of the task this one replies to, by its ID or a fragment of it.
    pub reply_to: Option<&'a str>,
    pub question: bool,
    /// The answers a question suggests; they make it a question too.
    pub options: &'a [String],
}

impl<'a> NewComment<'a> {
    /// A plain comment.
    pub fn note(author: &'a str, body: &'a str) -> Self {
        Self {
            author,
            body,
            ..Self::default()
        }
    }
}

#[derive(Clone)]
pub struct Client {
    agent: Agent,
    server: String,
    auth: Option<String>,
    /// Sent in [`SESSION_HEADER`]: [`SESSION`], except for a test's other session.
    session: Uuid,
    /// Starts a local server when a request finds nobody listening; see [`Client::send`].
    starter: Option<Starter>,
    /// Whether the client has already tried to start the server, so that a request does
    /// not start it twice. It is marked before the start, because the start polls
    /// `health` on this same client, and [`Client::may_start_again`] clears it.
    start_tried: Cell<bool>,
    /// The API level the server reported, once [`Client::require_api_version`] has asked:
    /// a command reads `/health` once.
    api_version: Cell<Option<u32>>,
}

impl Client {
    pub fn new(config: &Config) -> Self {
        Self::with_timeout(
            config.server().to_string(),
            config.token().map(|t| format!("Bearer {t}")),
            DEFAULT_TIMEOUT,
        )
    }

    pub(crate) fn with_timeout(server: String, auth: Option<String>, timeout: Duration) -> Self {
        let agent = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build()
            .into();
        Self {
            agent,
            // The same normalization as the config's; a URL it refuses was refused there.
            server: normalize_server_url(&server).unwrap_or(server),
            auth,
            session: *SESSION,
            starter: None,
            start_tried: Cell::new(false),
            api_version: Cell::new(None),
        }
    }

    /// The session id this client sends, which comes back in the events of its writes.
    pub fn session_id(&self) -> Uuid {
        self.session
    }

    /// The same client as another `nudo` process, with a session of its own: for tests that
    /// need a write from someone else.
    #[cfg(test)]
    pub(crate) fn as_another_session(&self) -> Self {
        Self {
            session: Uuid::now_v7(),
            ..self.clone()
        }
    }

    /// A client with no token, for `nudo login`: it asks for no session and never starts a
    /// server. `server` must be normalized by the caller, because [`Client::with_timeout`]
    /// keeps a URL it cannot normalize as it is.
    pub(crate) fn anonymous(server: &str) -> Self {
        Self::with_timeout(server.to_string(), None, DEFAULT_TIMEOUT)
    }

    /// A client for `server`, sending this one's token, that waits up to `timeout` and never
    /// starts a server: to ask another server whether this token is good there.
    pub(crate) fn probe(&self, server: &str, timeout: Duration) -> Self {
        Self::with_timeout(server.to_string(), self.auth.clone(), timeout)
    }

    /// The server's URL.
    pub(crate) fn server(&self) -> &str {
        &self.server
    }

    /// Lets the next request that finds nobody listening try to start the server again.
    pub fn may_start_again(&self) {
        self.start_tried.set(false);
    }

    /// Whether the client has already tried to start the server.
    #[cfg(test)]
    pub(crate) fn start_tried(&self) -> bool {
        self.start_tried.get()
    }

    /// Marks the client as having tried to start the server, or as free to try again.
    #[cfg(test)]
    pub(crate) fn set_start_tried(&self, tried: bool) {
        self.start_tried.set(tried);
    }

    /// Lets requests start the local server if it is down. Does nothing for remote
    /// servers or when autostart is disabled.
    pub fn with_autostart(mut self, config: &Config) -> Self {
        self.starter = Starter::new(config);
        self
    }

    pub fn health(&self) -> Result<Health> {
        self.get("/health")
    }

    /// Refuses with `server_too_old` unless the server speaks API level `needed` or later
    /// (ADR 0051). The commands that need a route an older server does not have call it
    /// first, because that server would answer a 404 `not_found`, which looks like a task
    /// that does not exist. It asks `/health` once per client.
    pub fn require_api_version(&self, needed: u32) -> Result<()> {
        let have = match self.api_version.get() {
            Some(have) => have,
            None => {
                let have = self.health()?.api_version;
                self.api_version.set(Some(have));
                have
            }
        };
        if have >= needed {
            return Ok(());
        }
        Err(Error::Refused {
            code: "server_too_old",
            message: fl!(
                "cli-err-server-too-old",
                server = self.server.as_str(),
                have = have,
                need = needed
            ),
        })
    }

    /// Projects with their counts; given `today`, with the overdue ones too.
    pub fn projects(&self, today: Option<NaiveDate>) -> Result<Vec<ProjectSummary>> {
        self.get(&format!(
            "/projects?{}",
            query_string(&ProjectsQuery { today })
        ))
    }

    pub fn inbox(&self) -> Result<Project> {
        self.get("/projects/inbox")
    }

    pub fn project_paths(&self, machine: &str) -> Result<Vec<ProjectPath>> {
        let query = query_string(&ProjectPathsQuery {
            machine: machine.to_string(),
        });
        self.get(&format!("/projects/paths?{query}"))
    }

    pub fn resolve(&self, request: &ResolveRequest) -> Result<Project> {
        self.post("/projects/resolve", request)
    }

    pub fn init(&self, request: &ResolveRequest) -> Result<InitOutcome> {
        self.post("/projects/init", request)
    }

    /// Adds a path to a project without removing the others.
    pub fn link_path(&self, id: ProjectId, request: &LinkPathRequest) -> Result<()> {
        self.post(&format!("/projects/{id}/paths"), request)
    }

    pub fn move_project(&self, id: ProjectId, request: &MoveProjectRequest) -> Result<Project> {
        self.post(&format!("/projects/{id}/move"), request)
    }

    /// Gives a repo project the keys of the clone at `request.identity.root`.
    pub fn rekey_project(&self, id: ProjectId, request: &RekeyProjectRequest) -> Result<Project> {
        self.post(&format!("/projects/{id}/rekey"), request)
    }

    /// The quarter hours in which the project completed tasks, from `since` on (ADR 0088).
    pub fn completions(
        &self,
        id: ProjectId,
        since: Option<DateTime<Utc>>,
    ) -> Result<CompletionHistory> {
        let query = query_string(&CompletionsQuery { since });
        self.get(&format!("/projects/{id}/completions?{query}"))
    }

    /// The quarter hours in which any project completed tasks, from `since` on (ADR 0123).
    pub fn all_completions(&self, since: Option<DateTime<Utc>>) -> Result<CompletionHistory> {
        let query = query_string(&CompletionsQuery { since });
        self.get(&format!("/completions?{query}"))
    }

    pub fn rename_project(&self, id: ProjectId, request: &RenameProjectRequest) -> Result<Project> {
        self.patch(&format!("/projects/{id}"), request)
    }

    /// Sets the stages of the project, moving the tasks of the ones that go (ADR 0112).
    pub fn set_stages(&self, id: ProjectId, request: &SetStages) -> Result<Project> {
        self.put(&format!("/projects/{id}/stages"), request)
    }

    /// Removes the project and all its tasks for good.
    pub fn delete_project(&self, id: ProjectId) -> Result<()> {
        self.delete(&format!("/projects/{id}"))
    }

    pub fn tasks(&self, filter: &TaskFilter) -> Result<Vec<Task>> {
        self.get(&format!("/tasks?{}", query_string(filter)))
    }

    /// Like [`Client::tasks`], but waiting up to [`EXPORT_TIMEOUT`] for a large answer.
    pub fn export_tasks(&self, filter: &TaskFilter) -> Result<Vec<Task>> {
        self.get_with_timeout(&format!("/tasks?{}", query_string(filter)), EXPORT_TIMEOUT)
    }

    pub fn count_tasks(&self, filter: &TaskFilter) -> Result<TaskCount> {
        self.get(&format!("/tasks/count?{}", query_string(filter)))
    }

    /// `reference` is what users type: a full ID or a fragment of one.
    pub fn task(&self, reference: &str) -> Result<Task> {
        self.get(&format!("/tasks/{}", path_segment(reference)))
    }

    pub fn add_task(&self, task: &NewTask) -> Result<Task> {
        self.post("/tasks", task)
    }

    /// `reference` as in [`Client::task`].
    ///
    /// Adding to the notes needs a server that knows how, which would otherwise ignore it
    /// and still succeed; so does `if_notes_hash`, which an old server would ignore and
    /// overwrite the notes.
    pub fn edit_task(&self, reference: &str, patch: &TaskPatch) -> Result<Task> {
        if patch.notes_prepend.is_some() || patch.notes_append.is_some() {
            self.require_api_version(API_VERSION_NOTES_EXTEND)?;
        }
        if patch.if_notes_hash.is_some() {
            self.require_api_version(API_VERSION_NOTES_PRECONDITION)?;
        }
        self.patch(&format!("/tasks/{}", path_segment(reference)), patch)
    }

    /// The versions of the notes of a task, given as in [`Client::task`], that changes
    /// replaced, newest first (ADR 0116).
    pub fn notes_history(&self, reference: &str) -> Result<Vec<NotesVersion>> {
        self.require_api_version(API_VERSION_NOTES_HISTORY)?;
        self.get(&format!("/tasks/{}/notes/history", path_segment(reference)))
    }

    pub fn delete_task(&self, id: TaskId) -> Result<()> {
        self.delete(&format!("/tasks/{id}"))
    }

    /// Without a body, the task is completed now.
    pub fn complete(&self, id: TaskId, body: Option<&Completion>) -> Result<Task> {
        let path = format!("/tasks/{id}/complete");
        match body {
            Some(body) => self.post(&path, body),
            None => self.post_empty(&path),
        }
    }

    pub fn uncomplete(&self, id: TaskId) -> Result<Task> {
        self.post_empty(&format!("/tasks/{id}/uncomplete"))
    }

    /// Places a task right after or before one of its siblings.
    pub fn reorder(&self, id: TaskId, request: &ReorderRequest) -> Result<Task> {
        self.post(&format!("/tasks/{id}/reorder"), request)
    }

    /// Brings back a deleted task and the subtasks deleted with it.
    pub fn restore_task(&self, id: TaskId) -> Result<Task> {
        self.post_empty(&format!("/tasks/{id}/restore"))
    }

    /// Adds a comment to a task, given as in [`Client::task`]. Comments are read with
    /// their task.
    ///
    /// A reply, a question or options need a server that knows them, which would
    /// otherwise ignore them and add a plain comment.
    pub fn add_comment(&self, task: &str, new: &NewComment<'_>) -> Result<Comment> {
        if new.reply_to.is_some() || new.question || !new.options.is_empty() {
            self.require_api_version(API_VERSION_QUESTIONS)?;
        }
        let kind = if new.question {
            CommentKind::Question
        } else {
            CommentKind::Note
        };
        let body = AddComment {
            body_md: new.body.to_string(),
            author: new.author.to_string(),
            reply_to: new.reply_to.map(str::to_string),
            kind,
            options: new.options.to_vec(),
        };
        self.post(&format!("/tasks/{}/comments", path_segment(task)), &body)
    }

    /// Withdraws a question, which `comment`, a full ID or a fragment of one, names.
    /// Returns the comment.
    pub fn withdraw_comment(&self, comment: &str) -> Result<Comment> {
        self.require_api_version(API_VERSION_QUESTIONS)?;
        self.post_empty(&format!("/comments/{}/withdraw", path_segment(comment)))
    }

    /// The comment that `comment`, a full ID or a fragment of one, names.
    pub fn comment(&self, comment: &str) -> Result<Comment> {
        self.get(&format!("/comments/{}", path_segment(comment)))
    }

    /// Replaces the body of a comment, which `comment`, a full ID or a fragment of one,
    /// names. Returns the comment.
    pub fn edit_comment(&self, comment: &str, body: &str) -> Result<Comment> {
        let body = EditComment {
            body_md: body.to_string(),
        };
        self.patch(&format!("/comments/{}", path_segment(comment)), &body)
    }

    /// Deletes a comment for good. `comment` is a full ID or a fragment of one.
    pub fn delete_comment(&self, comment: &str) -> Result<()> {
        self.delete(&format!("/comments/{}", path_segment(comment)))
    }

    /// Links a task, given as in [`Client::task`], to the issue or pull request at `url`,
    /// and returns the link, which is the task's own if it already had the item.
    pub fn add_link(&self, task: &str, link: &AddLink) -> Result<TaskLink> {
        self.post(&format!("/tasks/{}/links", path_segment(task)), link)
    }

    /// Makes a task wait for another, both given as in [`Client::task`], and returns the
    /// waiting task with the dependency, which it already had if the call changed nothing.
    pub fn add_dependency(&self, task: &str, depends_on: &str) -> Result<Task> {
        let body = AddDependency {
            depends_on: depends_on.to_owned(),
        };
        self.post(
            &format!("/tasks/{}/dependencies", path_segment(task)),
            &body,
        )
    }

    /// Stops a task waiting for another, both given as in [`Client::task`].
    pub fn remove_dependency(&self, task: &str, depends_on: &str) -> Result<()> {
        let (task, depends_on) = (path_segment(task), path_segment(depends_on));
        self.delete(&format!("/tasks/{task}/dependencies/{depends_on}"))
    }

    /// Unlinks a link of a task. `task` is given as in [`Client::task`] and `link` is a
    /// full ID or a fragment of one, looked for among that task's links only.
    pub fn detach_link(&self, task: &str, link: &str) -> Result<()> {
        let (task, link) = (path_segment(task), path_segment(link));
        self.delete(&format!("/tasks/{task}/links/{link}"))
    }

    /// The task of the oldest live link to the item at `url`, deleted or not; a
    /// `not_found` error if no task has it. For the list of every task, see
    /// [`Client::tasks_for_url`].
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "`nudo remote find` lists every task now; this keeps the route typed"
        )
    )]
    pub fn task_for_url(&self, url: &str, service: Option<&str>) -> Result<Task> {
        let query = LinkQuery {
            url: url.to_string(),
            service: service.map(str::to_string),
        };
        self.get(&format!("/links?{}", query_string(&query)))
    }

    /// Every task with a live link to the item at `url`, deleted or not, the oldest link
    /// first; empty if there is none. Needs `API_VERSION_SHARED_LINKS` (ADR 0094).
    pub fn tasks_for_url(&self, url: &str, service: Option<&str>) -> Result<Vec<Task>> {
        let query = LinkQuery {
            url: url.to_string(),
            service: service.map(str::to_string),
        };
        self.get(&format!("/links/tasks?{}", query_string(&query)))
    }

    /// The labels of a project, by name, with their open tasks.
    pub fn labels(&self, project: ProjectId) -> Result<Vec<LabelSummary>> {
        let query = query_string(&LabelsQuery { project });
        self.get(&format!("/labels?{query}"))
    }

    /// Two query strings joined: nudod reads them as two extractors too.
    pub fn search(&self, query: &str, filter: &TaskFilter) -> Result<Vec<SearchHit>> {
        let q = query_string(&SearchQuery {
            q: query.to_string(),
        });
        self.get(&format!("/search?{q}&{}", query_string(filter)))
    }

    pub fn backup_status(&self) -> Result<BackupStatus> {
        self.get("/backup")
    }

    pub fn backup(&self) -> Result<Snapshot> {
        self.post_empty_with_timeout("/backup", BACKUP_TIMEOUT)
    }

    pub fn shutdown(&self) -> Result<()> {
        self.post_empty("/shutdown")
    }

    /// The devices with a session that is not revoked. 403 `auth_disabled` from a server
    /// that requires no session.
    pub fn devices(&self) -> Result<Vec<Device>> {
        self.get("/devices")
    }

    /// Revokes a device, which `device` names by its full ID or a fragment of it. Revoking
    /// one that already was is not an error.
    pub fn revoke_device(&self, device: &str) -> Result<()> {
        self.delete(&format!("/devices/{}", path_segment(device)))
    }

    /// A single-use code that pairs a new device called `device_name`. Needs a session:
    /// 403 `auth_disabled` from a server that requires none.
    pub fn create_pairing(&self, device_name: &str) -> Result<Pairing> {
        self.post(
            "/devices/pairings",
            &CreatePairing {
                device_name: device_name.to_string(),
            },
        )
    }

    /// Redeems a pairing code, which needs no session, for the token of a new device's
    /// session. 400 `invalid_code` for a code that is wrong, expired or used.
    pub fn pair(&self, code: &str) -> Result<Paired> {
        self.post(
            "/pair",
            &PairRequest {
                code: code.to_string(),
            },
        )
    }

    fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.send(|| self.prepare(self.agent.get(self.url(path))).call())
    }

    /// Like [`Client::get`], but waiting up to `timeout` instead of the default.
    fn get_with_timeout<T: DeserializeOwned>(&self, path: &str, timeout: Duration) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.get(self.url(path)))
                .config()
                .timeout_global(Some(timeout))
                .build()
                .call()
        })
    }

    fn post<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.post(self.url(path)))
                .send_json(body)
        })
    }

    fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.send(|| self.prepare(self.agent.post(self.url(path))).send_empty())
    }

    /// Like [`Client::post_empty`], but waiting up to `timeout` instead of the default.
    fn post_empty_with_timeout<T: DeserializeOwned>(
        &self,
        path: &str,
        timeout: Duration,
    ) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.post(self.url(path)))
                .config()
                .timeout_global(Some(timeout))
                .build()
                .send_empty()
        })
    }

    fn patch<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.patch(self.url(path)))
                .send_json(body)
        })
    }

    fn put<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T> {
        self.send(|| self.prepare(self.agent.put(self.url(path))).send_json(body))
    }

    fn delete(&self, path: &str) -> Result<()> {
        self.send(|| self.prepare(self.agent.delete(self.url(path))).call())
    }

    /// Sends the request built by `request`. If it could not even connect and this client
    /// may start the server, starts it, at most once per client, and sends it again.
    /// Only a request that never left is retried, so the server never sees one twice: a
    /// connection reset after sending is returned as it is, because the server may have
    /// acted on the request.
    fn send<T: DeserializeOwned>(
        &self,
        request: impl Fn() -> std::result::Result<Response<ureq::Body>, ureq::Error>,
    ) -> Result<T> {
        let response = request();
        let retry = matches!(&response, Err(e) if failed_before_sending(e));
        let result = self.finish(response);
        if retry
            && let Some(starter) = &self.starter
            // Marked before starting: the start polls `health` on this same client.
            && !self.start_tried.replace(true)
        {
            starter.start(self)?;
            return self.finish(request());
        }
        result
    }

    /// Adds what every request carries: [`CLIENT_HEADER`], without which a server with
    /// no token refuses writes, [`SESSION_HEADER`], and the bearer token, if any.
    fn prepare<B>(&self, req: RequestBuilder<B>) -> RequestBuilder<B> {
        let req = req
            .header(CLIENT_HEADER, client_id(nudo_core::VERSION))
            .header(SESSION_HEADER, self.session.to_string());
        match &self.auth {
            Some(auth) => req.header("Authorization", auth),
            None => req,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.server)
    }

    fn finish<T: DeserializeOwned>(
        &self,
        response: std::result::Result<Response<ureq::Body>, ureq::Error>,
    ) -> Result<T> {
        let mut response = response.map_err(|e| {
            if is_unreachable(&e) {
                Error::Unreachable(fl!(
                    "cli-err-unreachable",
                    server = self.server.as_str(),
                    reason = e.to_string()
                ))
            } else {
                Error::Transport(fl!(
                    "cli-err-no-valid-answer",
                    server = self.server.as_str(),
                    reason = e.to_string()
                ))
            }
        })?;
        let status = response.status();
        let text = response
            .body_mut()
            .with_config()
            .limit(MAX_RESPONSE_BYTES)
            .read_to_string();
        if !status.is_success() {
            // Something in between, such as a proxy, may answer with a page of its own, or
            // with a body that cannot be read: any of them falls back to the status.
            let body = text
                .ok()
                .and_then(|t| serde_json::from_str::<ErrorBody>(&t).ok());
            return Err(match body {
                Some(body) => Error::Api {
                    code: body.code,
                    message: body.error,
                    subject: body
                        .entity
                        .zip(body.reference)
                        .map(|(entity, reference)| Subject { entity, reference }),
                    reason: body.reason.map(|name| {
                        Box::new(Reason {
                            name,
                            args: body.args,
                        })
                    }),
                },
                None => Error::Api {
                    code: status.as_u16().to_string(),
                    message: fl!("cli-err-answered", status = status.to_string()),
                    subject: None,
                    reason: None,
                },
            });
        }
        let text = text.map_err(|e| bad_response(&e))?;
        // An empty body (a 204, or `delete()`) reads as `null`, so `()` deserializes from it.
        if text.is_empty() {
            return serde_json::from_value(Value::Null).map_err(|e| unexpected_response(&e));
        }
        serde_json::from_str(&text).map_err(|e| match e.classify() {
            serde_json::error::Category::Data => unexpected_response(&e),
            _ => bad_response(&e),
        })
    }
}

/// The value of [`CLIENT_HEADER`]: `nudo/` and the version, keeping only what a header
/// value can hold (the commit in the version can come from the build environment).
fn client_id(version: &str) -> String {
    format!("nudo/{version}")
        .chars()
        .filter(char::is_ascii_graphic)
        .collect()
}

fn unexpected_response(reason: &dyn std::fmt::Display) -> Error {
    Error::Transport(fl!(
        "cli-err-unexpected-response",
        reason = reason.to_string()
    ))
}

fn bad_response(reason: &dyn std::fmt::Display) -> Error {
    Error::Transport(fl!("cli-err-bad-response", reason = reason.to_string()))
}

/// Everything but the characters of an ID, so user input stays within its path segment.
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-');

fn path_segment(input: &str) -> String {
    utf8_percent_encode(input, PATH_SEGMENT).to_string()
}

/// Encodes `query` for a URL, leaving out what is `None`.
fn query_string<Q: Serialize>(query: &Q) -> String {
    serde_urlencoded::to_string(query).expect("API queries always serialize")
}

/// Whether the request failed before any connection was made, i.e. nothing is listening.
/// A server that accepted the connection but answered late or badly is not unreachable.
/// It does not decide retries: a reset may come after the request was sent, see
/// [`failed_before_sending`].
fn is_unreachable(err: &ureq::Error) -> bool {
    use std::io::ErrorKind;
    match err {
        ureq::Error::Io(e) => matches!(
            e.kind(),
            ErrorKind::ConnectionRefused
                | ErrorKind::ConnectionReset
                | ErrorKind::ConnectionAborted
                | ErrorKind::AddrNotAvailable
                | ErrorKind::HostUnreachable
                | ErrorKind::NetworkUnreachable
                | ErrorKind::NotConnected
        ),
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => true,
        ureq::Error::Timeout(timeout) => {
            matches!(timeout, ureq::Timeout::Resolve | ureq::Timeout::Connect)
        }
        _ => false,
    }
}

/// Whether the request certainly never reached a server, so sending it again cannot
/// repeat it. Narrower than [`is_unreachable`]: a reset, an abort or a missing connection
/// can happen after the request was written.
fn failed_before_sending(err: &ureq::Error) -> bool {
    use std::io::ErrorKind;
    match err {
        ureq::Error::Io(e) => matches!(
            e.kind(),
            ErrorKind::ConnectionRefused
                | ErrorKind::AddrNotAvailable
                | ErrorKind::HostUnreachable
                | ErrorKind::NetworkUnreachable
        ),
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => true,
        ureq::Error::Timeout(timeout) => {
            matches!(timeout, ureq::Timeout::Resolve | ureq::Timeout::Connect)
        }
        _ => false,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use chrono::{Days, Utc};
    use nudo_core::Store;
    use nudo_core::api::{
        API_VERSION, API_VERSION_DEVICES, CLIENT_HEADER, MoveProjectRequest, ReorderRequest,
        ResolveRequest, SESSION_HEADER, SetStages,
    };
    use nudo_core::model::{
        Completion, DueFilter, NewTask, ProjectId, ProjectKind, StageDef, StageId, StatusFilter,
        TaskFilter, TaskId, TaskPatch,
    };
    use nudo_core::project::ProjectIdentity;
    use serde_json::{Value, json};
    use ureq::{Error, Timeout};

    use super::{
        Client, NewComment, client_id, failed_before_sending, is_unreachable, query_string,
    };
    use crate::error::Error as ClientError;
    use nudo_core::model::CommentKind;

    /// Serves `requests` connections, each answering `{}` after `delay`.
    fn slow_server(delay: Duration, requests: usize) -> String {
        body_server(delay, requests, "{}".to_string())
    }

    /// Serves `requests` connections, each answering `body` after `delay`.
    fn body_server(delay: Duration, requests: usize, body: String) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            for stream in listener.incoming().take(requests) {
                let mut stream = stream.unwrap();
                let mut buf = [0; 1024];
                let _ = stream.read(&mut buf);
                thread::sleep(delay);
                let head = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(body.as_bytes());
            }
        });
        format!("http://{addr}")
    }

    /// Answers `requests` connections with an empty 200, and sends the head of each
    /// request, lowercased, down the channel.
    fn recording_server(requests: usize) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let (heads, received) = mpsc::channel();
        thread::spawn(move || {
            for stream in listener.incoming().take(requests) {
                let mut stream = stream.unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut head = String::new();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                    head.push_str(&line.to_ascii_lowercase());
                }
                stream
                    .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                    .unwrap();
                // Read the body, if any, until the client hangs up: closing with unread
                // data would reset the connection under it.
                let _ = std::io::copy(&mut reader, &mut std::io::sink());
                heads.send(head).unwrap();
            }
        });
        (server, received)
    }

    #[test]
    fn every_request_carries_the_client_header_the_session_and_the_token() {
        let (server, heads) = recording_server(6);
        let auth = Some("Bearer secret".to_string());
        let client = Client::with_timeout(server, auth, Duration::from_secs(5));
        client.get::<Value>("/health").unwrap();
        client.post::<_, Value>("/tasks", &json!({})).unwrap();
        client.post_empty::<Value>("/shutdown").unwrap();
        client
            .post_empty_with_timeout::<Value>("/backup", Duration::from_secs(5))
            .unwrap();
        client.patch::<_, Value>("/tasks/abc", &json!({})).unwrap();
        client.delete("/tasks/abc").unwrap();

        let heads: Vec<String> = heads.iter().take(6).collect();
        assert_eq!(heads.len(), 6);
        let id = format!("{CLIENT_HEADER}: nudo/{}\r\n", nudo_core::VERSION);
        let session = format!("{SESSION_HEADER}: {}\r\n", client.session_id());
        for head in heads {
            assert!(head.contains(&id.to_ascii_lowercase()), "{head}");
            assert!(head.contains(&session), "{head}");
            assert!(head.contains("authorization: bearer secret\r\n"), "{head}");
        }
    }

    #[test]
    fn a_process_has_one_session_and_another_client_another() {
        let one = Client::with_timeout("http://a".into(), None, Duration::from_secs(1));
        let two = Client::with_timeout("http://b".into(), None, Duration::from_secs(1));
        assert_eq!(one.session_id(), two.session_id());
        let other = one.as_another_session();
        assert_ne!(other.session_id(), one.session_id());
        assert_eq!(other.server(), "http://a");
    }

    #[test]
    fn the_client_id_is_a_valid_header_value() {
        assert_eq!(client_id("0.1.0+4485354"), "nudo/0.1.0+4485354");
        assert_eq!(client_id("0.1.0+ab c\nd\u{e9}"), "nudo/0.1.0+abcd");
    }

    /// A real nudod on a free local port, for as long as the test process lives.
    pub(crate) fn nudod() -> Client {
        nudod_under("")
    }

    /// Like [`nudod`], mounted under `prefix` (`/nudo`), as behind a proxy that does not
    /// strip it: the one that does reaches `nudod` without the prefix, which is `nudod()`.
    /// Here the prefix is stripped by nesting the router, so a request outside it is a 404.
    pub(crate) fn nudod_under(prefix: &str) -> Client {
        let prefix = prefix.to_string();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}{prefix}", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                let state = nudod::AppState::new(Store::open_in_memory().unwrap(), None);
                let router = nudod::router(state);
                let router = if prefix.is_empty() {
                    router
                } else {
                    axum::Router::new().nest(&prefix, router)
                };
                axum::serve(listener, router).await.unwrap();
            });
        });
        Client::with_timeout(server, None, Duration::from_secs(5))
    }

    #[test]
    fn a_server_mounted_under_a_path_answers_every_kind_of_route() {
        // With a trailing slash too, which is how a person copies the URL.
        for suffix in ["", "/"] {
            let client = nudod_under("/nudo");
            let client = Client::with_timeout(
                format!("{}{suffix}", client.server()),
                None,
                Duration::from_secs(5),
            );
            assert!(client.server().ends_with("/nudo"), "{}", client.server());
            assert_eq!(client.health().unwrap().api_version, API_VERSION);
            let project = client.init(&resolve_request("/tmp/under")).unwrap().project;
            let found = client.resolve(&resolve_request("/tmp/under")).unwrap();
            assert_eq!(found.id, project.id);
        }
        // Outside the prefix there is nothing.
        let client = nudod_under("/nudo");
        let bare = client.server().trim_end_matches("/nudo").to_string();
        let bare = Client::with_timeout(bare, None, Duration::from_secs(5));
        assert_eq!(bare.health().unwrap_err().code(), "404");
    }

    #[test]
    fn requests_never_double_the_slash_before_a_route() {
        let (server, heads) = recording_server(1);
        let client = Client::with_timeout(format!("{server}/nudo//"), None, Duration::from_secs(5));
        client.get::<Value>("/pair").unwrap();
        let head = heads.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(head.starts_with("get /nudo/pair http/1.1\r\n"), "{head}");
    }

    /// Answers every connection with `/health` saying `body`, until the process ends.
    fn health_saying(body: &'static str) -> Client {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                }
                let reply = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(reply.as_bytes()).unwrap();
            }
        });
        Client::with_timeout(server, None, Duration::from_secs(5))
    }

    #[test]
    fn a_server_without_an_api_version_is_level_zero_and_too_old() {
        let client = health_saying(r#"{"status":"ok","version":"0.1.0"}"#);
        assert_eq!(client.health().unwrap().api_version, 0);
        let err = client.require_api_version(API_VERSION_DEVICES).unwrap_err();
        assert_eq!(err.code(), "server_too_old");
        assert!(err.to_string().contains(client.server()), "{err}");
        assert!(err.to_string().contains("level 0"), "{err}");
        assert!(client.require_api_version(0).is_ok());
    }

    #[test]
    fn a_server_at_or_above_the_needed_level_is_accepted_and_asked_once() {
        let client = health_saying(r#"{"status":"ok","version":"9","api_version":7}"#);
        client.require_api_version(API_VERSION_DEVICES).unwrap();
        client.require_api_version(7).unwrap();
        let err = client.require_api_version(8).unwrap_err();
        assert_eq!(err.code(), "server_too_old");
        // Asked once: the answer is kept by the client.
        assert_eq!(client.api_version.get(), Some(7));
    }

    #[test]
    fn the_real_server_publishes_the_api_level_it_is_built_with() {
        let client = nudod();
        assert_eq!(client.health().unwrap().api_version, API_VERSION);
        client.require_api_version(API_VERSION_DEVICES).unwrap();
        let err = client.require_api_version(API_VERSION + 1).unwrap_err();
        assert_eq!(err.code(), "server_too_old");
    }

    #[test]
    fn a_client_may_try_to_start_the_server_again() {
        let client = nudod();
        client.set_start_tried(true);
        client.may_start_again();
        assert!(!client.start_tried());
    }

    pub(crate) fn resolve_request(path: &str) -> ResolveRequest {
        ResolveRequest {
            identity: ProjectIdentity {
                aliases: Vec::new(),
                key: path.into(),
                name: "project".into(),
                kind: ProjectKind::Dir,
                root: path.into(),
            },
            machine: "laptop".into(),
            create: true,
        }
    }

    #[test]
    fn every_filter_field_survives_the_query_string() {
        let now = Utc::now();
        let filter = TaskFilter {
            stage: Some(StageId::ON_REVIEW),
            project_id: Some(ProjectId::now_v7()),
            parent_id: Some(TaskId::now_v7()),
            status: StatusFilter::Completed,
            due: Some(DueFilter::NoDate),
            today: Some(now.date_naive()),
            completed_since: Some(now),
            completed_before: Some(now),
            limit: Some(20),
            unblocked: true,
        };
        let parsed: TaskFilter = serde_urlencoded::from_str(&query_string(&filter)).unwrap();

        assert_eq!(parsed.project_id, filter.project_id);
        assert_eq!(parsed.parent_id, filter.parent_id);
        assert_eq!(parsed.status, filter.status);
        assert_eq!(parsed.due, filter.due);
        assert_eq!(parsed.today, filter.today);
        assert_eq!(parsed.completed_since, filter.completed_since);
        assert_eq!(parsed.completed_before, filter.completed_before);
        assert_eq!(parsed.limit, filter.limit);
        assert_eq!(parsed.unblocked, filter.unblocked);
        assert_eq!(parsed.stage, Some(StageId::ON_REVIEW));
    }

    #[test]
    fn ids_go_in_the_query_string_as_hyphenated_uuids() {
        let project = "0190a8a0-0000-7000-8000-00000000000a";
        let parent = "0190a8a0-0000-7000-8000-00000000000b";
        let filter = TaskFilter {
            project_id: Some(project.parse().unwrap()),
            parent_id: Some(parent.parse().unwrap()),
            ..Default::default()
        };
        let query = query_string(&filter);
        let pairs: Vec<&str> = query.split('&').collect();
        assert!(
            pairs.contains(&format!("project_id={project}").as_str()),
            "{query}"
        );
        assert!(
            pairs.contains(&format!("parent_id={parent}").as_str()),
            "{query}"
        );
    }

    /// Each assertion would fail if the server didn't read that field.
    #[test]
    fn every_filter_field_reaches_the_server() {
        let client = nudod();
        let project = client.init(&resolve_request("/tmp/one")).unwrap().project;
        let other = client.init(&resolve_request("/tmp/two")).unwrap().project;
        let today = Utc::now().date_naive();
        let new = |title: &str| NewTask {
            project_id: project.id,
            title: title.into(),
            ..Default::default()
        };
        let parent = NewTask {
            due_date: Some(today),
            ..new("parent")
        };
        let parent = client.add_task(&parent).unwrap();
        let child = NewTask {
            parent_id: Some(parent.id),
            ..new("child")
        };
        client.add_task(&child).unwrap();
        let elsewhere = NewTask {
            project_id: other.id,
            ..new("elsewhere")
        };
        client.add_task(&elsewhere).unwrap();
        let done = client.add_task(&new("done")).unwrap();
        let completed_at = Utc::now() - Days::new(2);
        let body = Completion {
            completed_at: Some(completed_at),
        };
        client.complete(done.id, Some(&body)).unwrap();

        let titles = |filter: &TaskFilter| -> Vec<String> {
            let tasks = client.tasks(filter).unwrap();
            let mut titles: Vec<String> = tasks.into_iter().map(|t| t.title).collect();
            titles.sort();
            titles
        };
        let in_project = TaskFilter {
            project_id: Some(project.id),
            ..Default::default()
        };
        assert_eq!(titles(&in_project), ["child", "parent"]);
        let children = TaskFilter {
            parent_id: Some(parent.id),
            ..Default::default()
        };
        assert_eq!(titles(&children), ["child"]);
        let due_today = TaskFilter {
            due: Some(DueFilter::Today),
            today: Some(today),
            ..Default::default()
        };
        assert_eq!(titles(&due_today), ["parent"]);
        let limited = TaskFilter {
            limit: Some(1),
            ..Default::default()
        };
        assert_eq!(titles(&limited).len(), 1);

        let completed = TaskFilter {
            status: StatusFilter::Completed,
            ..Default::default()
        };
        assert_eq!(titles(&completed), ["done"]);
        let (before, after) = (completed_at - Days::new(1), completed_at + Days::new(1));
        let since = |at| TaskFilter {
            completed_since: Some(at),
            ..completed.clone()
        };
        assert_eq!(titles(&since(before)), ["done"]);
        assert_eq!(titles(&since(after)), Vec::<String>::new());
        let until = |at| TaskFilter {
            completed_before: Some(at),
            ..completed.clone()
        };
        assert_eq!(titles(&until(after)), ["done"]);
        assert_eq!(titles(&until(before)), Vec::<String>::new());
        assert_eq!(client.count_tasks(&until(after)).unwrap().total, 1);
        assert_eq!(client.count_tasks(&until(before)).unwrap().total, 0);
    }

    /// Search can't tell `+` from a space, so those are checked on a literal value.
    #[test]
    fn query_values_reach_the_server_intact() {
        let client = nudod();
        let machine = "lap+top %41&x=y";
        let mut request = resolve_request("/tmp/project");
        request.machine = machine.into();
        let project = client.init(&request).unwrap().project;
        assert_eq!(client.project_paths(machine).unwrap().len(), 1);
        let today = chrono::NaiveDate::from_ymd_opt(2026, 10, 19);
        assert_eq!(client.projects(today).unwrap()[0].overdue_tasks, 0);
        for other in ["lap top %41&x=y", "lap+top %41", "lap+top A&x=y"] {
            assert!(client.project_paths(other).unwrap().is_empty(), "{other}");
        }

        for title in ["alpha", "alpha & beta"] {
            let task = NewTask {
                project_id: project.id,
                title: title.into(),
                ..Default::default()
            };
            client.add_task(&task).unwrap();
        }
        let filter = TaskFilter {
            project_id: Some(project.id),
            ..Default::default()
        };
        // Cut at the `&`, the query would be just `alpha`, which matches both.
        let hits = client.search("alpha & beta", &filter).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].task.title, "alpha & beta");
    }

    #[test]
    fn the_rest_of_the_routes_answer_with_their_types() {
        let client = nudod();
        assert_eq!(client.health().unwrap().version, nudo_core::VERSION);
        let project = client.resolve(&resolve_request("/tmp/old"));
        assert_eq!(project.unwrap_err().code(), "no_project");
        let project = client.init(&resolve_request("/tmp/old")).unwrap().project;
        assert_eq!(
            client.resolve(&resolve_request("/tmp/old")).unwrap().id,
            project.id
        );
        assert_eq!(client.projects(None).unwrap().len(), 1);
        client.inbox().unwrap();

        let moved = MoveProjectRequest {
            machine: "laptop".into(),
            from: "/tmp/old".into(),
            to: "/tmp/new".into(),
        };
        client.move_project(project.id, &moved).unwrap();
        let paths = client.project_paths("laptop").unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].path, "/tmp/new");

        let task = client
            .add_task(&NewTask {
                project_id: project.id,
                title: "a task".into(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(client.task(&task.short_id()).unwrap().id, task.id);
        let patch = TaskPatch {
            title: Some("renamed".into()),
            ..Default::default()
        };
        assert_eq!(
            client.edit_task(&task.short_id(), &patch).unwrap().title,
            "renamed"
        );
        assert!(client.complete(task.id, None).unwrap().is_completed());
        assert!(!client.uncomplete(task.id).unwrap().is_completed());
        let other = client
            .add_task(&NewTask {
                project_id: project.id,
                title: "another".into(),
                ..Default::default()
            })
            .unwrap();
        client
            .reorder(other.id, &ReorderRequest::before(task.id))
            .unwrap();
        let rejected = client
            .reorder(other.id, &ReorderRequest::default())
            .unwrap_err();
        assert_eq!(rejected.code(), "invalid");
        client.delete_task(other.id).unwrap();
        client.backup_status().unwrap();
        client.delete_task(task.id).unwrap();
        assert_eq!(client.restore_task(task.id).unwrap().id, task.id);
        client.delete_task(task.id).unwrap();
        client.delete_project(project.id).unwrap();
        assert!(
            client
                .projects(None)
                .unwrap()
                .iter()
                .all(|p| p.project.id != project.id)
        );
    }

    #[test]
    fn labels_go_through_tasks_and_come_back_listed() {
        let client = nudod();
        let project = client
            .init(&resolve_request("/tmp/labels"))
            .unwrap()
            .project;
        assert_eq!(client.labels(project.id).unwrap(), []);
        let new = NewTask {
            project_id: project.id,
            title: "labelled".into(),
            labels: vec!["type/bug".into(), "ui".into()],
            ..Default::default()
        };
        let task = client.add_task(&new).unwrap();
        let names = |task: &nudo_core::model::Task| -> Vec<String> {
            task.labels.iter().map(|l| l.name.clone()).collect()
        };
        assert_eq!(names(&task), ["type/bug", "ui"]);
        let patch = TaskPatch {
            add_labels: vec!["later".into()],
            remove_labels: vec!["UI".into()],
            ..Default::default()
        };
        let task = client.edit_task(&task.short_id(), &patch).unwrap();
        assert_eq!(names(&task), ["later", "type/bug"]);

        let labels = client.labels(project.id).unwrap();
        let listed: Vec<(&str, u64)> = labels
            .iter()
            .map(|l| (l.label.name.as_str(), l.open_tasks))
            .collect();
        assert_eq!(listed, [("later", 1), ("type/bug", 1), ("ui", 0)]);
        assert_eq!(labels[0].label.project_id, project.id);

        let missing = client.labels(nudo_core::model::ProjectId::now_v7());
        assert_eq!(missing.unwrap_err().code(), "not_found");
    }

    #[test]
    fn task_references_stay_in_their_path_segment() {
        let client = nudod();
        for reference in ["a/b", "a b", "a?b", "..", "%zz"] {
            match client.task(reference).unwrap_err() {
                ClientError::Api { code, message, .. } => {
                    assert_eq!(code, "invalid", "{reference}");
                    assert!(message.contains(reference), "{message}");
                }
                other => panic!("{reference}: {other:?}"),
            }
        }
    }

    #[test]
    fn stages_are_set_with_a_put_and_checked_by_the_server() {
        let client = nudod();
        let project = client
            .init(&resolve_request("/tmp/stages"))
            .unwrap()
            .project;
        assert_eq!(project.stages, StageDef::MANDATORY);
        let set = SetStages {
            stages: [StageDef::MANDATORY.to_vec(), StageDef::TEMPLATE.to_vec()].concat(),
            moves: std::collections::BTreeMap::new(),
        };
        let configured = client.set_stages(project.id, &set).unwrap();
        assert_eq!(configured.stages, set.stages);
        assert!(configured.has_factory());

        let mut without_open = set;
        without_open.stages.remove(0);
        let err = client.set_stages(project.id, &without_open).unwrap_err();
        assert_eq!(err.code(), "invalid");
    }

    #[test]
    fn questions_replies_and_withdrawals_go_through_the_server() {
        let client = nudod();
        let project = client
            .init(&resolve_request("/tmp/questions"))
            .unwrap()
            .project;
        let task = client
            .add_task(&NewTask {
                project_id: project.id,
                title: "t".into(),
                ..Default::default()
            })
            .unwrap();
        let options = ["yes".to_string(), "no".to_string()];
        let asked = client
            .add_comment(
                &task.short_id(),
                &NewComment {
                    author: "Agent",
                    body: "ship it?",
                    question: true,
                    options: &options,
                    ..NewComment::default()
                },
            )
            .unwrap();
        assert_eq!(asked.kind, CommentKind::Question);
        assert_eq!(asked.options, options);
        let held = client.task(&task.short_id()).unwrap();
        assert_eq!(held.stage, Some(nudo_core::model::StageId::NEEDS_INPUT));
        assert_eq!(held.open_questions().len(), 1);

        let reply = client
            .add_comment(
                &task.short_id(),
                &NewComment {
                    reply_to: Some(&asked.short_id()),
                    ..NewComment::note("Diego", "yes")
                },
            )
            .unwrap();
        assert_eq!(reply.reply_to, Some(asked.id));
        assert_eq!(
            client
                .task(&task.short_id())
                .unwrap()
                .open_questions()
                .len(),
            0
        );

        let again = client
            .add_comment(
                &task.short_id(),
                &NewComment {
                    question: true,
                    ..NewComment::note("Agent", "and then?")
                },
            )
            .unwrap();
        let withdrawn = client.withdraw_comment(&again.short_id()).unwrap();
        assert!(withdrawn.withdrawn_at.is_some());
        let err = client.withdraw_comment(&reply.short_id()).unwrap_err();
        assert_eq!(err.code(), "invalid");
    }

    #[test]
    fn a_server_that_predates_questions_is_not_sent_them() {
        let client = health_saying(r#"{"status":"ok","version":"9","api_version":10}"#);
        for new in [
            NewComment {
                question: true,
                ..NewComment::note("a", "b")
            },
            NewComment {
                reply_to: Some("abc"),
                ..NewComment::note("a", "b")
            },
            NewComment {
                options: &["x".to_string()],
                ..NewComment::note("a", "b")
            },
        ] {
            let err = client.add_comment("t", &new).unwrap_err();
            assert_eq!(err.code(), "server_too_old");
        }
        let err = client.withdraw_comment("abc").unwrap_err();
        assert_eq!(err.code(), "server_too_old");
    }

    #[test]
    fn comments_round_trip_through_the_server() {
        let client = nudod();
        let project = client
            .init(&resolve_request("/tmp/comments"))
            .unwrap()
            .project;
        let task = client
            .add_task(&NewTask {
                project_id: project.id,
                title: "t".into(),
                ..Default::default()
            })
            .unwrap();

        let comment = client
            .add_comment(
                &task.short_id(),
                &NewComment {
                    author: "Diego",
                    body: "an *idea*\nover two lines",
                    ..NewComment::default()
                },
            )
            .unwrap();
        assert_eq!(comment.task_id, task.id);
        assert_eq!(comment.body_md, "an *idea*\nover two lines");
        assert_eq!(comment.author, "Diego");
        assert_eq!(
            client.task(&task.short_id()).unwrap().comments,
            std::slice::from_ref(&comment)
        );
        assert_eq!(client.comment(&comment.short_id()).unwrap(), comment);

        let edited = client.edit_comment(&comment.short_id(), "changed").unwrap();
        assert_eq!(edited.id, comment.id);
        assert_eq!(edited.author, "Diego");
        assert_eq!(edited.body_md, "changed");
        assert_eq!(client.comment(&comment.short_id()).unwrap(), edited);
        match client.edit_comment("ffffff", "x").unwrap_err() {
            ClientError::Api { code, .. } => assert_eq!(code, "not_found"),
            other => panic!("{other:?}"),
        }

        client.delete_comment(&comment.short_id()).unwrap();
        assert_eq!(client.task(&task.short_id()).unwrap().comments, []);
        match client.delete_comment(&comment.id.to_string()).unwrap_err() {
            ClientError::Api { code, .. } => assert_eq!(code, "not_found"),
            other => panic!("{other:?}"),
        }
        match client.delete_comment("a/b").unwrap_err() {
            ClientError::Api { code, .. } => assert_eq!(code, "invalid"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn links_round_trip_through_the_server() {
        let client = nudod();
        let project = client.init(&resolve_request("/tmp/links")).unwrap().project;
        let add = |title: &str| {
            let task = NewTask {
                project_id: project.id,
                title: title.into(),
                ..Default::default()
            };
            client.add_task(&task).unwrap()
        };
        let (task, other) = (add("t"), add("other"));
        let item = nudo_core::api::AddLink {
            url: "https://github.com/acme/app/pull/7".into(),
            ..Default::default()
        };

        let link = client.add_link(&task.short_id(), &item).unwrap();
        assert_eq!(link.remote_id, "7");
        // Again on the same task: the same link.
        assert_eq!(client.add_link(&task.short_id(), &item).unwrap(), link);
        assert_eq!(
            client.task(&task.short_id()).unwrap().links,
            std::slice::from_ref(&link)
        );
        let found = client.task_for_url(&item.url, None).unwrap();
        assert_eq!(found.id, task.id);

        // A name is set by adding again, kept by adding without one, and removed by an empty one.
        let named = nudo_core::api::AddLink {
            name: Some("seven".into()),
            ..item.clone()
        };
        assert_eq!(
            client.add_link(&task.short_id(), &named).unwrap().name,
            "seven"
        );
        assert_eq!(
            client.add_link(&task.short_id(), &item).unwrap().name,
            "seven"
        );
        let cleared = nudo_core::api::AddLink {
            name: Some(String::new()),
            ..item.clone()
        };
        assert_eq!(
            client.add_link(&task.short_id(), &cleared).unwrap().name,
            ""
        );
        let bad = nudo_core::api::AddLink {
            name: Some("a\nb".into()),
            ..item.clone()
        };
        assert!(client.add_link(&task.short_id(), &bad).is_err());

        // On another task: its own link, and both are found.
        let shared = client.add_link(&other.short_id(), &item).unwrap();
        assert_ne!(shared.id, link.id);
        let found = client.tasks_for_url(&item.url, None).unwrap();
        let ids: Vec<_> = found.iter().map(|t| t.id).collect();
        assert_eq!(ids, [task.id, other.id]);

        client
            .detach_link(&task.short_id(), &link.short_id())
            .unwrap();
        assert_eq!(client.task(&task.short_id()).unwrap().links, []);
        let found = client.tasks_for_url(&item.url, None).unwrap();
        assert_eq!(found.iter().map(|t| t.id).collect::<Vec<_>>(), [other.id]);
        assert_eq!(client.task_for_url(&item.url, None).unwrap().id, other.id);
        client
            .detach_link(&other.short_id(), &shared.short_id())
            .unwrap();
        assert_eq!(client.tasks_for_url(&item.url, None).unwrap(), []);
        let err = client.task_for_url(&item.url, None).unwrap_err();
        assert_eq!(err.code(), "not_found");
        let err = client.detach_link(&task.short_id(), &link.short_id());
        assert_eq!(err.unwrap_err().code(), "not_found");
        // References stay in their path segment.
        let err = client.detach_link("a/b", "c/d").unwrap_err();
        assert_eq!(err.code(), "invalid");
    }

    #[test]
    fn dependencies_round_trip_through_the_server() {
        let client = nudod();
        let project = client.init(&resolve_request("/tmp/deps")).unwrap().project;
        let add = |title: &str| {
            let task = NewTask {
                project_id: project.id,
                title: title.into(),
                ..Default::default()
            };
            client.add_task(&task).unwrap()
        };
        let (task, first, second) = (add("t"), add("first"), add("second"));

        let waiting = client
            .add_dependency(&task.short_id(), &first.short_id())
            .unwrap();
        assert_eq!(waiting.depends_on[0].id, first.id);
        // Again: the same task, nothing changed.
        let again = client.add_dependency(&task.short_id(), &first.id.to_string());
        assert_eq!(again.unwrap(), waiting);
        client
            .add_dependency(&first.short_id(), &second.short_id())
            .unwrap();
        let unblocked = TaskFilter {
            unblocked: true,
            ..Default::default()
        };
        let ids: Vec<_> = client
            .tasks(&unblocked)
            .unwrap()
            .iter()
            .map(|t| t.id)
            .collect();
        assert_eq!(ids, [second.id]);

        // A cycle is refused.
        let err = client
            .add_dependency(&second.short_id(), &task.short_id())
            .unwrap_err();
        assert_eq!(err.code(), "dependency_cycle");

        client
            .remove_dependency(&task.short_id(), &first.short_id())
            .unwrap();
        assert_eq!(client.task(&task.short_id()).unwrap().depends_on, []);
        let err = client.remove_dependency(&task.short_id(), &first.short_id());
        assert_eq!(err.unwrap_err().code(), "not_found");
        // References stay in their path segment.
        let err = client.remove_dependency("a/b", "c/d").unwrap_err();
        assert_eq!(err.code(), "invalid");
    }

    #[test]
    fn completions_round_trip_through_the_server() {
        let client = nudod();
        let project = client.init(&resolve_request("/tmp/done")).unwrap().project;
        let task = NewTask {
            project_id: project.id,
            title: "t".into(),
            ..Default::default()
        };
        let task = client.add_task(&task).unwrap();
        assert_eq!(client.completions(project.id, None).unwrap().slots.len(), 0);
        client.complete(task.id, None).unwrap();
        let history = client.completions(project.id, None).unwrap();
        assert_eq!(history.slots.len(), 1);
        assert_eq!(history.slots[0].count, 1);
        let future = Utc::now() + chrono::TimeDelta::days(1);
        assert_eq!(
            client
                .completions(project.id, Some(future))
                .unwrap()
                .slots
                .len(),
            0
        );
    }

    #[test]
    fn every_projects_completions_round_trip_through_the_server() {
        let client = nudod();
        let first = client.init(&resolve_request("/tmp/all-a")).unwrap().project;
        let second = client.init(&resolve_request("/tmp/all-b")).unwrap().project;
        assert_eq!(client.all_completions(None).unwrap().slots.len(), 0);
        for project in [&first, &second] {
            let new = NewTask {
                project_id: project.id,
                title: "t".into(),
                ..Default::default()
            };
            let task = client.add_task(&new).unwrap();
            client.complete(task.id, None).unwrap();
        }
        let total: u32 = client
            .all_completions(None)
            .unwrap()
            .slots
            .iter()
            .map(|s| s.count)
            .sum();
        assert_eq!(total, 2);
        let future = Utc::now() + chrono::TimeDelta::days(1);
        assert_eq!(client.all_completions(Some(future)).unwrap().slots.len(), 0);
    }

    #[test]
    fn an_error_body_not_from_nudod_falls_back_to_the_status() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0; 1024];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(
                b"HTTP/1.1 502 Bad Gateway\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}",
            );
        });
        let client = Client::with_timeout(server, None, Duration::from_secs(5));

        let err = client.projects(None).unwrap_err();
        assert!(
            matches!(&err, ClientError::Api { code, .. } if code == "502"),
            "{err:?}"
        );
    }

    #[test]
    fn an_html_error_page_reports_the_status() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0; 1024];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(
                b"HTTP/1.1 502 Bad Gateway\r\ncontent-type: text/html\r\ncontent-length: 28\r\nconnection: close\r\n\r\n<html>502 Bad Gateway</html>",
            );
        });
        let client = Client::with_timeout(server, None, Duration::from_secs(5));

        let err = client.projects(None).unwrap_err();
        assert!(
            matches!(&err, ClientError::Api { code, .. } if code == "502"),
            "{err:?}"
        );
    }

    #[test]
    fn an_error_with_an_empty_body_reports_the_status() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0; 1024];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(
                b"HTTP/1.1 503 Service Unavailable\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
            );
        });
        let client = Client::with_timeout(server, None, Duration::from_secs(5));

        let err = client.projects(None).unwrap_err();
        assert!(
            matches!(&err, ClientError::Api { code, .. } if code == "503"),
            "{err:?}"
        );
    }

    #[test]
    fn per_request_timeout_overrides_the_default() {
        let server = slow_server(Duration::from_millis(300), 2);
        let client = Client::with_timeout(server, None, Duration::from_millis(100));

        let err = client.post_empty::<Value>("/backup").unwrap_err();
        assert!(matches!(err, crate::error::Error::Transport(_)), "{err:?}");

        client
            .post_empty_with_timeout::<Value>("/backup", Duration::from_secs(5))
            .unwrap();
    }

    #[test]
    fn a_response_over_ten_megabytes_is_read_whole() {
        let items = 11 * 1024 * 1024 / 4;
        let body = format!("[{}]", vec!["\"a\""; items].join(","));
        let server = body_server(Duration::ZERO, 1, body);
        let client = Client::with_timeout(server, None, Duration::from_secs(30));

        let result = client.get::<Vec<String>>("/x");
        assert_eq!(
            result.as_ref().map(Vec::len).ok(),
            Some(items),
            "{result:?}"
        );
    }

    #[test]
    fn a_body_of_another_shape_is_an_unexpected_response() {
        let server = body_server(Duration::ZERO, 1, r#"{"x":1}"#.to_string());
        let client = Client::with_timeout(server, None, Duration::from_secs(5));

        let err = client.get::<nudo_core::model::Task>("/x").unwrap_err();
        let crate::error::Error::Transport(message) = &err else {
            panic!("{err:?}");
        };
        assert!(message.contains("unexpected response"), "{message}");
        assert!(message.contains("line 1 column"), "{message}");
    }

    #[test]
    fn a_body_that_is_not_json_is_a_bad_response() {
        let server = body_server(Duration::ZERO, 1, "nope".to_string());
        let client = Client::with_timeout(server, None, Duration::from_secs(5));

        let err = client.get::<Value>("/x").unwrap_err();
        let crate::error::Error::Transport(message) = &err else {
            panic!("{err:?}");
        };
        assert!(message.contains("bad response"), "{message}");
    }

    #[test]
    fn an_empty_body_reads_as_null() {
        let server = body_server(Duration::ZERO, 1, String::new());
        let client = Client::with_timeout(server, None, Duration::from_secs(5));

        client.get::<()>("/x").unwrap();
    }

    #[test]
    fn export_tasks_waits_beyond_the_default_timeout() {
        let server = body_server(Duration::from_millis(300), 2, "[]".to_string());
        let client = Client::with_timeout(server, None, Duration::from_millis(100));
        let filter = TaskFilter::default();

        assert_eq!(client.tasks(&filter).unwrap_err().code(), "transport");
        let tasks = client.export_tasks(&filter).unwrap();
        assert_eq!(tasks.len(), 0, "{tasks:?}");
    }

    #[test]
    fn only_failed_connections_are_unreachable() {
        assert!(is_unreachable(&Error::Io(
            ErrorKind::ConnectionRefused.into()
        )));
        assert!(is_unreachable(&Error::HostNotFound));
        assert!(is_unreachable(&Error::Timeout(Timeout::Connect)));

        assert!(!is_unreachable(&Error::Timeout(Timeout::Global)));
        assert!(!is_unreachable(&Error::Timeout(Timeout::RecvResponse)));
        assert!(!is_unreachable(&Error::StatusCode(500)));
    }

    #[test]
    fn a_refused_connection_failed_before_sending() {
        assert!(failed_before_sending(&Error::Io(
            ErrorKind::ConnectionRefused.into()
        )));
        assert!(failed_before_sending(&Error::HostNotFound));
        assert!(failed_before_sending(&Error::Timeout(Timeout::Connect)));
    }

    #[test]
    fn a_reset_connection_may_have_been_sent() {
        for kind in [
            ErrorKind::ConnectionReset,
            ErrorKind::ConnectionAborted,
            ErrorKind::NotConnected,
        ] {
            assert!(!failed_before_sending(&Error::Io(kind.into())), "{kind:?}");
            assert!(is_unreachable(&Error::Io(kind.into())), "{kind:?}");
        }
        assert!(!failed_before_sending(&Error::Timeout(
            Timeout::RecvResponse
        )));
    }

    #[test]
    fn a_reset_after_sending_is_not_retried_nor_starts_the_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 16];
            let _ = stream.read(&mut buf);
            // Closing with unread data resets the connection.
        });
        let mut client = Client::with_timeout(server.clone(), None, Duration::from_secs(5));
        client.starter = crate::autostart::Starter::for_server(&server);
        assert!(client.starter.is_some());
        let task = NewTask {
            title: "t".into(),
            ..Default::default()
        };
        assert_eq!(client.add_task(&task).unwrap_err().code(), "transport");
        assert!(!client.start_tried());
    }
}
