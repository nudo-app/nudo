//! A request body has 30 seconds to arrive in full; after that the request is refused and
//! nothing is written. Requests go straight to the router, and tokio's clock is paused, so
//! the waits take no real time.

use std::convert::Infallible;
use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use futures_util::{StreamExt, stream};
use http_body_util::BodyExt;
use nudo_core::Store;
use nudo_core::api::CLIENT_HEADER;
use nudod::{AppState, router};
use serde_json::{Value, json};
use tokio::time::{Instant, sleep, timeout};
use tower::ServiceExt;

const LIMIT: Duration = Duration::from_secs(30);

fn local(store: Store) -> Router {
    router(AppState::new(store, None)).layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0))))
}

/// A server in open mode.
fn app() -> Router {
    let mut store = Store::open_in_memory().unwrap();
    store.ensure_admin().unwrap();
    local(store)
}

async fn open(app: &Router, method: &str, uri: &str, body: Body) -> Response {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(CLIENT_HEADER, "test")
        .header(header::CONTENT_TYPE, "application/json")
        .body(body)
        .unwrap();
    app.clone().oneshot(req).await.unwrap()
}

async fn send(app: &Router, method: &str, uri: &str, body: Body) -> (StatusCode, Value) {
    let res = open(app, method, uri, body).await;
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn ok(app: &Router, method: &str, uri: &str, body: Value) -> Value {
    let (status, answer) = send(app, method, uri, Body::from(body.to_string())).await;
    assert!(status.is_success(), "{method} {uri}: {status} {answer}");
    answer
}

/// A new task of the inbox.
async fn new_task(app: &Router) -> Value {
    let inbox = ok(app, "GET", "/projects/inbox", json!({})).await;
    json!({ "project_id": inbox["id"], "title": "slow" })
}

/// A body of which nothing ever arrives.
fn endless() -> Body {
    Body::from_stream(stream::pending::<Result<Bytes, Infallible>>())
}

/// A body that arrives in full after `wait`.
fn after(wait: Duration, body: &Value) -> Body {
    let bytes = Bytes::from(body.to_string());
    Body::from_stream(stream::once(async move {
        sleep(wait).await;
        Ok::<_, Infallible>(bytes)
    }))
}

/// A body that never ends and sends a space every 5 seconds.
fn drip() -> Body {
    Body::from_stream(stream::unfold((), |()| async {
        sleep(Duration::from_secs(5)).await;
        Some((Ok::<_, Infallible>(Bytes::from_static(b" ")), ()))
    }))
}

/// Sends `body` and expects the refusal, once the limit is up and not before.
async fn refused(app: &Router, method: &str, uri: &str, body: Body) {
    let start = Instant::now();
    let (status, err) = send(app, method, uri, body).await;
    assert_eq!(status, StatusCode::REQUEST_TIMEOUT, "{method} {uri}: {err}");
    assert_eq!(err["code"], "request_timeout");
    let waited = start.elapsed();
    assert!(
        waited >= LIMIT && waited < LIMIT + Duration::from_secs(1),
        "{waited:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_body_that_never_ends_is_408_and_stores_nothing() {
    let app = app();
    new_task(&app).await;
    refused(&app, "POST", "/tasks", endless()).await;
    let tasks = ok(&app, "GET", "/tasks", json!({})).await;
    assert_eq!(tasks, json!([]));
}

#[tokio::test(start_paused = true)]
async fn a_drip_of_bytes_does_not_restart_the_limit() {
    refused(&app(), "POST", "/projects/resolve", drip()).await;
}

#[tokio::test(start_paused = true)]
async fn a_body_that_ends_within_the_limit_goes_in() {
    let app = app();
    let new = new_task(&app).await;
    let body = after(Duration::from_secs(29), &new);
    let (status, task) = send(&app, "POST", "/tasks", body).await;
    assert_eq!(status, StatusCode::CREATED, "{task}");
}

#[tokio::test(start_paused = true)]
async fn pairing_has_the_same_limit_and_keeps_the_code() {
    let mut store = Store::open_in_memory().unwrap();
    let admin = store.ensure_admin().unwrap();
    let code = store
        .create_pairing_for(admin, "laptop", chrono::Utc::now())
        .unwrap()
        .code;
    let app = local(store);
    refused(&app, "POST", "/pair", endless()).await;
    ok(&app, "POST", "/pair", json!({ "code": code })).await;
}

#[tokio::test(start_paused = true)]
async fn the_optional_body_of_completing_a_task_has_the_same_limit() {
    let app = app();
    let new = new_task(&app).await;
    let task = ok(&app, "POST", "/tasks", new).await;
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());
    refused(&app, "POST", &format!("{uri}/complete"), endless()).await;
    let task = ok(&app, "GET", &uri, json!({})).await;
    assert!(task["completed_at"].is_null(), "{task}");
}

#[tokio::test(start_paused = true)]
async fn events_stay_open_past_the_limit() {
    let app = app();
    let new = new_task(&app).await;
    let res = open(&app, "GET", "/events", Body::empty()).await;
    assert_eq!(res.status(), StatusCode::OK);
    let mut events = res.into_body().into_data_stream();
    sleep(LIMIT * 2).await;
    ok(&app, "POST", "/tasks", new).await;
    let created = async {
        let mut seen = String::new();
        while !seen.contains("task_created") {
            let chunk = events.next().await.expect("the stream ended").unwrap();
            seen.push_str(std::str::from_utf8(&chunk).unwrap());
        }
    };
    timeout(LIMIT, created).await.expect("no event");
}
