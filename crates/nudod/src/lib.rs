//! nudod: HTTP/JSON API over the nudo store, plus a server-sent events stream.
//!
//! # Status codes
//!
//! New routes follow the same rule as the existing ones:
//!
//! - `201 Created`: a `POST` to a collection that always creates a new resource and
//!   returns it (`POST /tasks`, `POST /tasks/{id}/comments`). `POST /tasks` and
//!   `POST /projects` with an id that already exists answer 200 (ADR 0068).
//! - `200 OK`: any other success with a body: reads, `PATCH` (`PATCH /comments/{id}`
//!   among them), and action or idempotent `POST`s (`/projects/resolve`, `/projects/init`, `/tasks/{id}/complete`,
//!   `POST /backup`). `init` is 200 because running it again on the same directory
//!   creates nothing; `POST /tasks/{id}/links` is 201 for a new link and 200 for one the
//!   task already had.
//! - `204 No Content`: a write with nothing to return (`POST /projects/{id}/paths`,
//!   `DELETE /tasks/{id}`, `DELETE /comments/{id}`,
//!   `DELETE /tasks/{id}/links/{link}`).
//! - `202 Accepted`: accepted, but it finishes after the response (`POST /shutdown`).
//!
//! Errors go through [`ApiError`]: 400, 401, 403, 404, 405, 408, 409, 413, 429 or 500 with a JSON
//! `{"error", "code"}` body, including unknown routes (404) and wrong methods (405).
//! With a `NUDO_TOKEN` or any session in the database, every route but `/health` needs the
//! token of a session (401 `unauthorized`, or `session_revoked` for a revoked one; ADR 0048).
//! Without either, requests a web page could make are refused with 403 `cross_site`
//! (see [`cross_site`]). A client that fails 10 times in 10 minutes to give a valid token or
//! pairing code is refused with 429 `too_many_attempts` and `Retry-After` until the window
//! ends (the pairing attempts in progress count toward the limit), and a body over 1 MiB is
//! 413 `payload_too_large` (ADR 0050). A body that has not arrived in full after 30 s is
//! 408 `request_timeout`, and nothing is written. `POST /pair`, which turns a single-use
//! code into a session, is the one route that needs no session; it has its own guard.
//!
//! # Writes and events
//!
//! A route that changes data takes a `Writer` (`writes.rs`) and writes through its
//! helpers, which announce every change on `GET /events` once the store has it. The store
//! a route gets with `AppState::store` only reads. A few writes are deliberately not
//! announced: creating a project or a path alias in `POST /projects/resolve`, creating the
//! inbox in `GET /projects/inbox`, and the purge of deleted tasks. They go through
//! `AppState::write_unannounced`.
//!
//! A write that sends a `Nudo-Session-Id` header with a UUID has it echoed as `session_id`
//! in the data of its event ([`EventEnvelope`]), so that a client can tell its own writes
//! from the others' (ADR 0026). A missing or malformed header is ignored.
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/nudo-app/nudo/main/art/nudo-256.png",
    html_favicon_url = "https://raw.githubusercontent.com/nudo-app/nudo/main/art/nudo-256.png"
)]

mod attempts;
mod auth;
mod backup;
pub mod cli;
mod client_ip;
mod connections;
mod cross_site;
mod device_add;
mod error;
mod extract;
mod purge;
mod routes;
mod sessions;
mod store_guard;
mod user_rm;
mod writes;

pub use backup::{BackupError, BackupSettings};
pub use client_ip::Cidr;
pub use error::ApiError;
pub use nudo_core::api::{Event, EventEnvelope};
pub use nudo_core::backup::BackupStatus;

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post, put};
use nudo_core::Store;
use tokio::sync::{broadcast, watch};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::compression::CompressionLayer;

use crate::routes::{
    comments, dependencies, devices, events, labels, links, members, projects, server, tasks, users,
};

#[derive(Clone)]
pub struct AppState {
    // One connection behind an async mutex: a request that waits for it yields its worker
    // thread. The long calls (VACUUM, snapshots) run on blocking threads and hold it meanwhile.
    store: Arc<tokio::sync::Mutex<Store>>,
    /// Store change counter, published whenever a store call changed something.
    changes: watch::Sender<u64>,
    events: broadcast::Sender<EventEnvelope>,
    /// Requests need a session; see [`AppState::session_required`]. Set at startup, and
    /// by the first redemption of a pairing (`POST /pair`), which makes sessions required
    /// while the server runs. A `watch`, so that the `/events` streams opened without a
    /// session hear of the change and end.
    session_required: watch::Sender<bool>,
    /// The admin, who acts for every request in open mode, where there are no sessions.
    admin: uuid::Uuid,
    /// Every session by token hash, so that authenticating does not wait for the store; see
    /// [`sessions::SessionCache`].
    sessions: Arc<std::sync::RwLock<sessions::SessionCache>>,
    /// What became of `NUDO_TOKEN` at startup.
    env_token: sessions::EnvToken,
    /// When each session was last used, until [`AppState::flush_session_use`] writes it.
    session_use: Arc<Mutex<sessions::SessionUse>>,
    /// The ids of the sessions revoked while the server runs, so that each open `/events`
    /// stream of one can end at once. A channel, not a `watch`, which would lose one of two
    /// revocations that come in a row.
    revoked: broadcast::Sender<uuid::Uuid>,
    /// The ids of the users whose projects changed (they were added to one or removed from
    /// one), so that each open `/events` stream of theirs reloads what it reaches and
    /// tells its client to resync. See [`AppState::membership_changed`].
    membership: broadcast::Sender<uuid::Uuid>,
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
    /// The proxies whose `X-Forwarded-For` is believed; see [`AppState::with_trusted_proxies`].
    trusted_proxies: Arc<client_ip::TrustedProxies>,
    /// Failed attempts per client address (ADR 0050).
    attempts: Arc<Mutex<attempts::Attempts>>,
}

impl AppState {
    /// [`AppState::try_new`] for callers that cannot do anything about a database that fails
    /// at this point (tests, mostly).
    ///
    /// # Panics
    ///
    /// If the database cannot be read or written while the token is imported or the
    /// sessions are counted.
    pub fn new(store: Store, token: Option<String>) -> Self {
        Self::try_new(store, token).expect("the sessions can be read and NUDO_TOKEN imported")
    }

    /// A `token` that is not empty is imported as the admin's session (ADR 0048, R3), and
    /// sessions are required if there is one or the database has any (R1).
    ///
    /// # Errors
    ///
    /// If the database cannot be read or written while doing so.
    pub fn try_new(mut store: Store, token: Option<String>) -> Result<Self, nudo_core::Error> {
        let token = token.filter(|t| !t.is_empty());
        let env_token = match &token {
            Some(token) if store.import_env_token(token)?.is_revoked() => {
                sessions::EnvToken::Revoked
            }
            Some(_) => sessions::EnvToken::Valid,
            None => sessions::EnvToken::Unset,
        };
        let admin = store.ensure_admin()?;
        let cache: sessions::SessionCache = store.sessions_by_hash()?.into_iter().collect();
        let sessions = cache.len();
        let (events, _) = broadcast::channel(256);
        Ok(Self {
            changes: watch::Sender::new(store.change_counter()),
            store: Arc::new(tokio::sync::Mutex::new(store)),
            events,
            session_required: watch::Sender::new(token.is_some() || sessions > 0),
            admin,
            sessions: Arc::new(std::sync::RwLock::new(cache)),
            env_token,
            session_use: Arc::new(Mutex::new(HashMap::new())),
            revoked: broadcast::channel(64).0,
            membership: broadcast::channel(64).0,
            shutdown: watch::Sender::new(false),
            backups: None,
            delay: Duration::ZERO,
            purge: None,
            any_host: false,
            trusted_proxies: Arc::new(client_ip::TrustedProxies::loopback()),
            attempts: Arc::new(Mutex::new(attempts::Attempts::default())),
        })
    }

    /// Tells the open `/events` streams of `user` that the projects they reach changed, after
    /// the change was committed: each reloads the set, sends `resync` and goes on with the
    /// new set. Whatever shares or unshares a project calls it for the user it concerns.
    pub fn membership_changed(&self, user: uuid::Uuid) {
        // No stream open is the usual case, and not an error.
        let _ = self.membership.send(user);
    }

    /// Without a token, accepts requests addressed to any name, not only to `localhost` or
    /// a loopback IP. For a server that listens beyond loopback, which clients reach by a
    /// tailnet or LAN name. The `Origin` and client-header checks still apply.
    #[must_use]
    pub fn with_any_host(mut self) -> Self {
        self.any_host = true;
        self
    }

    /// Believes the `X-Forwarded-For` of requests from these addresses or networks, which
    /// replace the default (loopback). The client of a request, for the limit on failed
    /// attempts and for `/shutdown`, is then the address that header names (ADR 0050).
    #[must_use]
    pub fn with_trusted_proxies(mut self, proxies: Vec<Cidr>) -> Self {
        self.trusted_proxies = Arc::new(client_ip::TrustedProxies::new(proxies));
        self
    }

    pub(crate) fn trusted_proxies(&self) -> Arc<client_ip::TrustedProxies> {
        Arc::clone(&self.trusted_proxies)
    }

    /// Makes every request but `/health` take this much longer, to try clients on a slow
    /// connection. See [`slow_down`].
    #[must_use]
    pub fn with_delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Enables automatic snapshots (see [`AppState::run_backups`]).
    #[must_use]
    pub fn with_backups(mut self, settings: BackupSettings) -> Self {
        // The watch holds the store counter, so the store is not locked here (this runs in async
        // code, where a blocking lock panics).
        let saved_changes = *self.changes.borrow();
        self.backups = Some(Arc::new(backup::Backups::new(settings, saved_changes)));
        self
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

/// The largest request body, larger than the 100,000 characters of notes the model allows.
const MAX_BODY_BYTES: usize = 1 << 20;

/// The routes of devices and users: who the caller is and who else is on the instance.
fn account_routes() -> Router<AppState> {
    Router::new()
        .route("/devices", get(devices::list_devices))
        .route("/devices/{id}", delete(devices::revoke_device))
        .route("/devices/pairings", post(devices::create_pairing))
        .route("/me", get(users::me))
        .route("/users", get(users::list_users))
        .route("/users/invitations", post(users::invite_user))
        .route("/users/{id}", delete(users::remove_user))
        .route("/invitations", get(members::list_invitations))
        .route(
            "/invitations/{project}/accept",
            post(members::accept_invitation),
        )
        .route(
            "/invitations/{project}",
            delete(members::decline_invitation),
        )
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route(
            "/projects",
            get(projects::list_projects).post(projects::create_project),
        )
        .route("/projects/resolve", post(projects::resolve_project))
        .route("/projects/init", post(projects::init_project))
        .route("/projects/inbox", get(projects::inbox))
        .route("/projects/paths", get(projects::project_paths))
        .route(
            "/projects/{id}",
            patch(projects::rename_project).delete(projects::delete_project),
        )
        .route(
            "/projects/{id}/members",
            get(members::list_members).post(members::add_member),
        )
        .route(
            "/projects/{id}/members/{user}",
            delete(members::remove_member),
        )
        .route("/projects/{id}/paths", post(projects::link_path))
        .route("/projects/{id}/move", post(projects::move_project))
        .route("/projects/{id}/rekey", post(projects::rekey_project))
        .route("/projects/{id}/stages", put(projects::set_stages))
        .route("/projects/{id}/completions", get(projects::completions))
        .route("/completions", get(projects::all_completions))
        .route("/tasks", get(tasks::list_tasks).post(tasks::add_task))
        .route("/tasks/count", get(tasks::count_tasks))
        .route(
            "/tasks/{task}",
            get(tasks::get_task)
                .patch(tasks::update_task)
                .delete(tasks::delete_task),
        )
        .route("/tasks/{task}/notes/history", get(tasks::notes_history))
        .route("/tasks/{task}/complete", post(tasks::complete_task))
        .route("/tasks/{task}/uncomplete", post(tasks::uncomplete_task))
        .route("/tasks/{task}/reorder", post(tasks::reorder_task))
        .route("/tasks/{task}/restore", post(tasks::restore_task))
        .route("/tasks/{task}/comments", post(comments::add_comment))
        .route(
            "/comments/{comment}",
            get(comments::get_comment)
                .patch(comments::edit_comment)
                .delete(comments::delete_comment),
        )
        .route(
            "/comments/{comment}/withdraw",
            post(comments::withdraw_comment),
        )
        .route("/tasks/{task}/links", post(links::add_link))
        .route("/tasks/{task}/links/{link}", delete(links::delete_link))
        .route(
            "/tasks/{task}/dependencies",
            post(dependencies::add_dependency),
        )
        .route(
            "/tasks/{task}/dependencies/{depends_on}",
            delete(dependencies::remove_dependency),
        )
        .route("/links", get(links::task_for_url))
        .route("/links/tasks", get(links::tasks_for_url))
        .route("/labels", get(labels::list_labels))
        .route(
            "/labels/{id}",
            patch(labels::update_label).delete(labels::delete_label),
        )
        .route("/search", get(tasks::search))
        .route("/events", get(events::events))
        .merge(account_routes())
        .route("/shutdown", post(server::shutdown))
        .route(
            "/backup",
            get(server::backup_status).post(server::backup_now),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::authorize,
        ));

    // `/pair` is how a device without a session gets one, so it has its own guard instead
    // of the session check.
    let pair = Router::new()
        .route("/pair", post(devices::pair))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::guard_pair,
        ));

    // Gzip when the client asks for it; the default predicate leaves `/events` alone.
    Router::new()
        .route("/health", get(server::health))
        .merge(pair)
        .merge(api)
        .fallback(error::no_route)
        .method_not_allowed_fallback(error::wrong_method)
        .with_state(state.clone())
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn_with_state(state.clone(), slow_down))
        .layer(middleware::from_fn_with_state(state, client_ip::resolve))
        .layer(catch_panics())
}

/// Answers a panic in a handler with a 500 `internal` instead of dropping the connection.
pub(crate) fn catch_panics() -> CatchPanicLayer<fn(Box<dyn Any + Send>) -> Response> {
    CatchPanicLayer::custom(panic_response as fn(_) -> _)
}

/// The panic's payload goes to the log, never to the client.
#[allow(
    clippy::needless_pass_by_value,
    reason = "the layer's handler type takes it by value"
)]
fn panic_response(payload: Box<dyn Any + Send>) -> Response {
    let message = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a non-text payload");
    tracing::error!("a handler panicked: {message}");
    error::ApiError::Panicked.into_response()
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

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;

    async fn boom() -> &'static str {
        panic!("boom");
    }

    #[tokio::test]
    async fn a_panicking_handler_answers_500_internal() {
        let app = Router::new()
            .route("/boom", get(boom))
            .layer(catch_panics());
        let response = app
            .oneshot(Request::get("/boom").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("\"code\":\"internal\""), "{body}");
        assert!(!body.contains("boom"), "{body}");
    }
}
