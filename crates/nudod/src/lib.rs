//! nudod: HTTP/JSON API over the nudo store, plus a server-sent events stream.
//!
//! # Status codes
//!
//! New routes follow the same rule as the existing ones:
//!
//! - `201 Created`: a `POST` to a collection that always creates a new resource and
//!   returns it (`POST /tasks`).
//! - `200 OK`: any other success with a body: reads, `PATCH`, and action or idempotent
//!   `POST`s (`/projects/resolve`, `/projects/init`, `/tasks/{id}/complete`,
//!   `POST /backup`). `init` is 200 because running it again on the same directory
//!   creates nothing.
//! - `204 No Content`: a write with nothing to return (`POST /projects/{id}/paths`,
//!   `DELETE /tasks/{id}`).
//! - `202 Accepted`: accepted, but it finishes after the response (`POST /shutdown`).
//!
//! Errors go through [`ApiError`]: 400, 401, 403, 404, 405, 409 or 500 with a JSON
//! `{"error", "code"}` body, including unknown routes (404) and wrong methods (405).
//! Without a token, requests a web page could make are refused with 403 `cross_site`
//! (see [`cross_site`]).

mod backup;
pub mod cli;
mod cross_site;
mod purge;

pub use backup::{BackupError, BackupSettings};
pub use nudo_core::api::Event;
pub use nudo_core::backup::BackupStatus;

use std::convert::Infallible;
use std::net::SocketAddr;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{
    ConnectInfo, FromRequest, FromRequestParts, OptionalFromRequest, Path, Query, Request, State,
};
use axum::http::request::Parts;
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{self, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use nudo_core::api::{
    ErrorBody, Health, LinkPathRequest, MoveProjectRequest, ProjectPathsQuery, ProjectsQuery,
    RenameProjectRequest, ReorderRequest, ResolveRequest, SearchQuery,
};
use nudo_core::model::{
    Completion, InitOutcome, NewTask, Project, ProjectPath, ProjectSummary, SearchHit, Task,
    TaskCount, TaskFilter, TaskPatch,
};
use nudo_core::{Error, Store};
use serde::de::DeserializeOwned;
use tokio::sync::{broadcast, watch};
use tokio_stream::wrappers::{BroadcastStream, WatchStream};
use tokio_stream::{Stream, StreamExt};
use tower_http::compression::CompressionLayer;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    // SQLite calls take microseconds, so a plain mutex is enough for a single-user server.
    store: Arc<Mutex<Store>>,
    /// Store change counter, published whenever a store call changed something.
    changes: watch::Sender<u64>,
    events: broadcast::Sender<Event>,
    token: Option<Arc<str>>,
    /// Flips to `true` once the server should stop.
    shutdown: watch::Sender<bool>,
    backups: Option<Arc<backup::Backups>>,
    /// Added to every request; see [`AppState::with_delay`].
    delay: Duration,
    /// How long deleted tasks are kept before the purge removes them; `None` disables it.
    /// See [`AppState::with_purge`].
    purge: Option<chrono::TimeDelta>,
    /// Accept any `Host` without a token; see [`AppState::with_any_host`].
    any_host: bool,
}

impl AppState {
    pub fn new(store: Store, token: Option<String>) -> Self {
        let (events, _) = broadcast::channel(256);
        AppState {
            changes: watch::Sender::new(store.change_counter()),
            store: Arc::new(Mutex::new(store)),
            events,
            token: token.filter(|t| !t.is_empty()).map(Into::into),
            shutdown: watch::Sender::new(false),
            backups: None,
            delay: Duration::ZERO,
            purge: None,
            any_host: false,
        }
    }

    /// Without a token, accepts requests addressed to any name, not only to `localhost` or
    /// a loopback IP. For a server that listens beyond loopback, which clients reach by a
    /// tailnet or LAN name. The `Origin` and client-header checks still apply.
    pub fn with_any_host(mut self) -> Self {
        self.any_host = true;
        self
    }

    /// Makes every request but `/health` take this much longer, to try clients on a slow
    /// connection. See [`slow_down`].
    pub fn with_delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Enables automatic snapshots (see [`AppState::run_backups`]).
    pub fn with_backups(mut self, settings: BackupSettings) -> Self {
        let saved_changes = self.store().change_counter();
        self.backups = Some(Arc::new(backup::Backups::new(settings, saved_changes)));
        self
    }

    fn store(&self) -> StoreGuard<'_> {
        // A panic while holding the lock leaves SQLite consistent (each call is atomic).
        let guard = self
            .store
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        StoreGuard {
            before: guard.change_counter(),
            guard,
            changes: &self.changes,
        }
    }

    fn emit(&self, event: Event) {
        // No subscribers is not an error.
        let _ = self.events.send(event);
    }

    /// Asks the server to stop. Open `/events` streams end, so a graceful shutdown
    /// does not wait on them forever.
    pub fn shutdown(&self) {
        self.shutdown.send_replace(true);
    }

    /// Resolves once [`AppState::shutdown`] has been called.
    pub async fn shutdown_requested(&self) {
        let mut rx = self.shutdown.subscribe();
        let _ = rx.wait_for(|stop| *stop).await;
    }
}

/// The locked store. Publishes the change counter on release if anything was written,
/// so every write, with or without an event, wakes the backup loop.
pub(crate) struct StoreGuard<'a> {
    guard: MutexGuard<'a, Store>,
    before: u64,
    changes: &'a watch::Sender<u64>,
}

impl Deref for StoreGuard<'_> {
    type Target = Store;

    fn deref(&self) -> &Store {
        &self.guard
    }
}

impl DerefMut for StoreGuard<'_> {
    fn deref_mut(&mut self) -> &mut Store {
        &mut self.guard
    }
}

impl Drop for StoreGuard<'_> {
    fn drop(&mut self) {
        // Still under the lock: the mutex guard is dropped after this.
        let now = self.guard.change_counter();
        if now != self.before {
            self.changes.send_replace(now);
        }
    }
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/projects", get(list_projects))
        .route("/projects/resolve", post(resolve_project))
        .route("/projects/init", post(init_project))
        .route("/projects/inbox", get(inbox))
        .route("/projects/paths", get(project_paths))
        .route(
            "/projects/{id}",
            patch(rename_project).delete(delete_project),
        )
        .route("/projects/{id}/paths", post(link_path))
        .route("/projects/{id}/move", post(move_project))
        .route("/tasks", get(list_tasks).post(add_task))
        .route("/tasks/count", get(count_tasks))
        .route(
            "/tasks/{task}",
            get(get_task).patch(update_task).delete(delete_task),
        )
        .route("/tasks/{task}/complete", post(complete_task))
        .route("/tasks/{task}/uncomplete", post(uncomplete_task))
        .route("/tasks/{task}/reorder", post(reorder_task))
        .route("/tasks/{task}/restore", post(restore_task))
        .route("/search", get(search))
        .route("/events", get(events))
        .route("/shutdown", post(shutdown))
        .route("/backup", get(backup_status).post(backup_now))
        .route_layer(middleware::from_fn_with_state(state.clone(), authorize));

    // Gzip when the client asks for it; the default predicate leaves `/events` alone.
    Router::new()
        .route("/health", get(health))
        .merge(api)
        .fallback(no_route)
        .method_not_allowed_fallback(wrong_method)
        .with_state(state.clone())
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn_with_state(state, slow_down))
}

/// Waits half the delay on the way in and half on the way out, as a slow link does: a write
/// lands and its event goes out before the response arrives. `/events` is only delayed
/// when it opens, not event by event. `/health` is left alone: the health check and the
/// CLI's autostart read a late answer as a dead or foreign server.
async fn slow_down(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if state.delay.is_zero() || req.uri().path() == "/health" {
        return next.run(req).await;
    }
    tokio::time::sleep(state.delay / 2).await;
    let response = next.run(req).await;
    tokio::time::sleep(state.delay / 2).await;
    response
}

// ---- Errors and auth ----

pub enum ApiError {
    Core(Error),
    Unauthorized,
    Forbidden(&'static str),
    /// A request to a server without a token that a web page could have made.
    CrossSite(String),
    Backup(BackupError),
    /// A request axum could not extract (bad path, query or body).
    BadRequest(String),
    /// No route matches the path.
    NoRoute,
    /// The path exists, but not for this method.
    MethodNotAllowed,
}

impl From<Error> for ApiError {
    fn from(err: Error) -> Self {
        ApiError::Core(err)
    }
}

impl From<BackupError> for ApiError {
    fn from(err: BackupError) -> Self {
        ApiError::Backup(err)
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        ApiError::BadRequest(rejection.body_text())
    }
}

impl From<QueryRejection> for ApiError {
    fn from(rejection: QueryRejection) -> Self {
        ApiError::BadRequest(rejection.body_text())
    }
}

impl From<PathRejection> for ApiError {
    fn from(rejection: PathRejection) -> Self {
        ApiError::BadRequest(rejection.body_text())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "missing or invalid token".into(),
            ),
            ApiError::Forbidden(message) => (StatusCode::FORBIDDEN, "forbidden", message.into()),
            ApiError::CrossSite(message) => (StatusCode::FORBIDDEN, "cross_site", message),
            ApiError::Backup(err @ BackupError::Disabled) => {
                (StatusCode::BAD_REQUEST, "invalid", err.to_string())
            }
            ApiError::Backup(err) => {
                // `backup_now` already logs snapshot failures.
                if matches!(err, BackupError::Join(_)) {
                    tracing::error!("backup: {err}");
                }
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "backup_failed",
                    err.to_string(),
                )
            }
            ApiError::BadRequest(message) => (StatusCode::BAD_REQUEST, "invalid", message),
            ApiError::NoRoute => (StatusCode::NOT_FOUND, "not_found", "no such route".into()),
            ApiError::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                "method_not_allowed",
                "method not allowed".into(),
            ),
            ApiError::Core(err) => {
                let status = match &err {
                    Error::NotFound(_) | Error::NoProject(_) => StatusCode::NOT_FOUND,
                    Error::Ambiguous(_)
                    | Error::NestedProject { .. }
                    | Error::PathTaken { .. }
                    | Error::ProjectExists { .. } => StatusCode::CONFLICT,
                    Error::Invalid(_) | Error::ControlCharacter { .. } => StatusCode::BAD_REQUEST,
                    Error::Db(_)
                    | Error::Migration(_)
                    | Error::Config(_)
                    | Error::Corrupt(_)
                    | Error::SearchIndex(_)
                    | Error::Io(_) => {
                        tracing::error!("{err}");
                        StatusCode::INTERNAL_SERVER_ERROR
                    }
                };
                (status, err.code(), err.to_string())
            }
        };
        let body = ErrorBody {
            error: message,
            code: code.to_string(),
        };
        (status, Json(body)).into_response()
    }
}

async fn no_route() -> ApiError {
    ApiError::NoRoute
}

async fn wrong_method() -> ApiError {
    ApiError::MethodNotAllowed
}

type ApiResult<T> = Result<T, ApiError>;

/// When a token is configured, every existing route except `/health` needs `Authorization: Bearer <token>`.
/// Without one, the requests a web page could make are refused instead ([`cross_site`]).
/// Unknown paths and wrong methods never reach this layer, so they answer 404/405 without it.
async fn authorize(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if let Some(expected) = &state.token {
        let given = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "));
        if !given.is_some_and(|g| constant_time_eq(g.as_bytes(), expected.as_bytes())) {
            return ApiError::Unauthorized.into_response();
        }
    } else if let Some(refusal) =
        cross_site::refusal(req.method(), req.headers(), req.uri(), !state.any_host)
    {
        // Not logged above debug: a page that keeps trying would fill the log.
        tracing::debug!("refused {} {}: {refusal}", req.method(), req.uri());
        return ApiError::CrossSite(refusal.to_string()).into_response();
    }
    next.run(req).await
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// A task can be addressed by its full UUID or by a short fragment of it.
fn task_id(store: &Store, reference: &str) -> nudo_core::Result<Uuid> {
    match Uuid::parse_str(reference) {
        Ok(id) => Ok(id),
        Err(_) => Ok(store.find_task(reference)?.id),
    }
}

// ---- Extractors ----
// axum's own extractors reject with `text/plain`; these answer with an `ApiError` instead.

struct ApiJson<T>(T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for ApiJson<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = <Json<T> as FromRequest<S>>::from_request(req, state).await?;
        Ok(ApiJson(value))
    }
}

/// `Option<ApiJson<T>>` is `None` without a `Content-Type`, like `Option<Json<T>>`.
impl<T: DeserializeOwned, S: Send + Sync> OptionalFromRequest<S> for ApiJson<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Option<Self>, Self::Rejection> {
        let json = <Json<T> as OptionalFromRequest<S>>::from_request(req, state).await?;
        Ok(json.map(|Json(value)| ApiJson(value)))
    }
}

struct ApiQuery<T>(T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequestParts<S> for ApiQuery<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Query(value) = Query::<T>::from_request_parts(parts, state).await?;
        Ok(ApiQuery(value))
    }
}

struct ApiPath<T>(T);

impl<T: DeserializeOwned + Send, S: Send + Sync> FromRequestParts<S> for ApiPath<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Path(value) = Path::<T>::from_request_parts(parts, state).await?;
        Ok(ApiPath(value))
    }
}

// ---- Handlers ----

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok".into(),
        version: nudo_core::VERSION.into(),
    })
}

async fn list_projects(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<ProjectsQuery>,
) -> ApiResult<Json<Vec<ProjectSummary>>> {
    Ok(Json(state.store().list_projects(query.today)?))
}

/// Project for an identity resolved by a client. Git repos are created on demand, unless
/// the request says otherwise; plain directories must have been initialized
/// (404 `no_project` otherwise).
async fn resolve_project(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<ResolveRequest>,
) -> ApiResult<Json<Project>> {
    let mut store = state.store();
    let project = if req.create {
        store.resolve_project(&req.identity, &req.machine)?
    } else {
        store.resolve_existing_project(&req.identity, &req.machine)?
    };
    Ok(Json(project))
}

/// Turns a directory into a project (409 `nested_project` if a git repo contains it,
/// `project_exists` if its key belongs to a project that has no path here).
async fn init_project(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<ResolveRequest>,
) -> ApiResult<Json<InitOutcome>> {
    let outcome = state.store().init_project(&req.identity, &req.machine)?;
    state.emit(Event::ProjectUpdated {
        project: outcome.project.clone(),
    });
    Ok(Json(outcome))
}

async fn inbox(State(state): State<AppState>) -> ApiResult<Json<Project>> {
    Ok(Json(state.store().inbox()?))
}

/// Adds a path to a project (409 `path_taken` if another project has it, `nested_project`
/// if that puts a directory inside a repo).
async fn link_path(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(req): ApiJson<LinkPathRequest>,
) -> ApiResult<StatusCode> {
    let project = state
        .store()
        .link_path(id, &req.machine, &req.path.to_string_lossy())?;
    state.emit(Event::ProjectUpdated { project });
    Ok(StatusCode::NO_CONTENT)
}

/// Replaces a path of a project (404 if it isn't one; 409 `path_taken` or `nested_project`
/// if the new one can't be used).
async fn move_project(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(req): ApiJson<MoveProjectRequest>,
) -> ApiResult<Json<Project>> {
    let project = state.store().move_project(
        id,
        &req.machine,
        &req.from.to_string_lossy(),
        &req.to.to_string_lossy(),
    )?;
    state.emit(Event::ProjectUpdated {
        project: project.clone(),
    });
    Ok(Json(project))
}

/// Changes a project's name (400 for the inbox or an invalid name).
async fn rename_project(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(req): ApiJson<RenameProjectRequest>,
) -> ApiResult<Json<Project>> {
    let project = state.store().rename_project(id, &req.name)?;
    state.emit(Event::ProjectUpdated {
        project: project.clone(),
    });
    Ok(Json(project))
}

/// Removes a project and all its tasks for good (400 for the inbox).
async fn delete_project(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    state.store().delete_project(id)?;
    state.emit(Event::ProjectDeleted { id });
    Ok(StatusCode::NO_CONTENT)
}

/// Paths of every project on a machine. The server can't see that machine's disk: telling
/// which paths are gone is up to the client.
async fn project_paths(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<ProjectPathsQuery>,
) -> ApiResult<Json<Vec<ProjectPath>>> {
    Ok(Json(state.store().project_paths(&query.machine)?))
}

async fn list_tasks(
    State(state): State<AppState>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<Vec<Task>>> {
    Ok(Json(state.store().list_tasks(&filter)?))
}

async fn count_tasks(
    State(state): State<AppState>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<TaskCount>> {
    Ok(Json(state.store().count_tasks(&filter)?))
}

async fn add_task(
    State(state): State<AppState>,
    ApiJson(new): ApiJson<NewTask>,
) -> ApiResult<(StatusCode, Json<Task>)> {
    let task = state.store().add_task(new)?;
    state.emit(Event::TaskCreated { task: task.clone() });
    Ok((StatusCode::CREATED, Json(task)))
}

async fn get_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let store = state.store();
    let id = task_id(&store, &reference)?;
    Ok(Json(store.live_task(id)?))
}

async fn update_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
    ApiJson(patch): ApiJson<TaskPatch>,
) -> ApiResult<Json<Task>> {
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        store.update_task(id, patch)?
    };
    state.emit(Event::TaskUpdated { task: task.clone() });
    Ok(Json(task))
}

/// The body is optional: without one, or without `completed_at`, the task is completed now.
async fn complete_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
    body: Option<ApiJson<Completion>>,
) -> ApiResult<Json<Task>> {
    let at = body.and_then(|ApiJson(c)| c.completed_at);
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        match at {
            Some(at) => store.complete_task_at(id, at)?,
            None => store.complete_task(id)?,
        }
    };
    state.emit(Event::TaskUpdated { task: task.clone() });
    Ok(Json(task))
}

async fn uncomplete_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        store.uncomplete_task(id)?
    };
    state.emit(Event::TaskUpdated { task: task.clone() });
    Ok(Json(task))
}

/// Moves a task next to one of its siblings. Renumbering the siblings, when the gap between
/// two positions runs out, is not announced: the event carries only the moved task, so a
/// consumer that tracks positions should reload the list.
async fn reorder_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
    ApiJson(request): ApiJson<ReorderRequest>,
) -> ApiResult<Json<Task>> {
    let anchor = request.anchor()?;
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        store.reorder_task(id, anchor)?
    };
    state.emit(Event::TaskUpdated { task: task.clone() });
    Ok(Json(task))
}

/// Undoes a delete. Short IDs don't reach deleted tasks, so this takes a full ID.
async fn restore_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<Json<Task>> {
    let id = Uuid::parse_str(&reference)
        .map_err(|_| nudo_core::Error::Invalid(format!("invalid ID: '{reference}'")))?;
    let task = state.store().restore_task(id)?;
    state.emit(Event::TaskCreated { task: task.clone() });
    Ok(Json(task))
}

async fn delete_task(
    State(state): State<AppState>,
    ApiPath(reference): ApiPath<String>,
) -> ApiResult<StatusCode> {
    let task = {
        let mut store = state.store();
        let id = task_id(&store, &reference)?;
        let task = store.live_task(id)?;
        store.delete_task(id)?;
        task
    };
    state.emit(Event::TaskDeleted {
        id: task.id,
        project_id: task.project_id,
    });
    Ok(StatusCode::NO_CONTENT)
}

async fn search(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<SearchQuery>,
    ApiQuery(filter): ApiQuery<TaskFilter>,
) -> ApiResult<Json<Vec<SearchHit>>> {
    Ok(Json(state.store().search(&query.q, &filter)?))
}

async fn events(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<sse::Event, Infallible>>> {
    let events = BroadcastStream::new(state.events.subscribe())
        .map(|received| Some(received.unwrap_or(Event::Resync)));
    // `None` marks shutdown and ends the stream.
    let stop = WatchStream::new(state.shutdown.subscribe())
        .filter(|stop| *stop)
        .map(|_| None);
    let stream = events.merge(stop).take_while(Option::is_some).map(|event| {
        let event = event.expect("take_while stops at None");
        let data = serde_json::to_string(&event).expect("events always serialize");
        Ok(sse::Event::default().event(event.name()).data(data))
    });
    Sse::new(stream).keep_alive(sse::KeepAlive::default())
}

/// Stops the server. Only accepted from this machine: a remote server is stopped
/// where it runs (e.g. `docker stop`).
async fn shutdown(State(state): State<AppState>, req: Request) -> ApiResult<StatusCode> {
    // Present when served by `nudod`; absent only when the router is called directly (tests).
    if let Some(ConnectInfo(peer)) = req.extensions().get::<ConnectInfo<SocketAddr>>()
        && !peer.ip().is_loopback()
    {
        return Err(ApiError::Forbidden(
            "the server can only be stopped from its own machine",
        ));
    }
    tracing::info!("shutdown requested");
    state.shutdown();
    Ok(StatusCode::ACCEPTED)
}

async fn backup_status(State(state): State<AppState>) -> Json<BackupStatus> {
    Json(state.backup_status())
}

/// Takes a snapshot right away, whether or not there are changes.
async fn backup_now(State(state): State<AppState>) -> ApiResult<Json<nudo_core::backup::Snapshot>> {
    let snapshot = tokio::task::spawn_blocking(move || state.backup_now())
        .await
        .map_err(|e| BackupError::Join(e.to_string()))??;
    Ok(Json(snapshot))
}
