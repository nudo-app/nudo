//! A device revoked while its request is still on its way writes nothing: the headers were let
//! in, and the session is checked again when the write starts. Requests go straight to the
//! router, no sockets involved.

use std::convert::Infallible;
use std::net::SocketAddr;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode, header};
use futures_util::stream;
use http_body_util::BodyExt;
use nudo_core::Store;
use nudo_core::api::CLIENT_HEADER;
use nudo_core::store::hash_token;
use nudod::{AppState, router};
use serde_json::{Value, json};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tower::ServiceExt;

const LAPTOP: &str = "token-of-the-laptop-0123456789abcdef";
const PHONE: &str = "token-of-the-phone-0123456789abcdefg";

/// A server where the admin has a laptop and a phone.
fn app() -> Router {
    let mut store = Store::open_in_memory().unwrap();
    let admin = store.ensure_admin().unwrap();
    for (device, token) in [("laptop", LAPTOP), ("phone", PHONE)] {
        store
            .add_session_for(admin, device, &hash_token(token), false)
            .unwrap();
    }
    router(AppState::new(store, None)).layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0))))
}

async fn send(
    app: &Router,
    token: Option<&str>,
    method: &str,
    uri: &str,
    body: Body,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(CLIENT_HEADER, "test")
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn laptop(app: &Router, method: &str, uri: &str, body: Value) -> Value {
    let body = Body::from(body.to_string());
    let (status, answer) = send(app, Some(LAPTOP), method, uri, body).await;
    assert!(status.is_success(), "{method} {uri}: {status} {answer}");
    answer
}

/// A request whose headers have arrived and whose body has not.
struct Pending {
    body: oneshot::Sender<Bytes>,
    answer: JoinHandle<(StatusCode, Value)>,
}

impl Pending {
    async fn open(app: &Router, token: Option<&'static str>, method: &str, uri: &str) -> Self {
        let (body, arrives) = oneshot::channel::<Bytes>();
        let (asked, waits) = oneshot::channel();
        let stream = stream::once(async move {
            // Only polled once the request is past the headers.
            asked.send(()).unwrap();
            Ok::<_, Infallible>(arrives.await.unwrap())
        });
        let (app, method, uri) = (app.clone(), method.to_string(), uri.to_string());
        let answer = tokio::spawn(async move {
            send(&app, token, &method, &uri, Body::from_stream(stream)).await
        });
        waits.await.unwrap();
        Self { body, answer }
    }

    async fn finish(self, body: Value) -> (StatusCode, Value) {
        self.body.send(body.to_string().into()).unwrap();
        self.answer.await.unwrap()
    }
}

async fn revoke_phone(app: &Router) {
    let devices = laptop(app, "GET", "/devices", json!({})).await;
    let phone = devices
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["device_name"] == "phone")
        .unwrap();
    let uri = format!("/devices/{}", phone["id"].as_str().unwrap());
    laptop(app, "DELETE", &uri, json!({})).await;
}

fn repo() -> Value {
    json!({
        "key": "forgejo/xleon/foo",
        "name": "foo",
        "kind": "git",
        "root": "/src/foo",
        "machine": "phone",
    })
}

#[tokio::test]
async fn a_write_that_ends_after_its_device_was_revoked_changes_nothing() {
    let app = app();
    let inbox = laptop(&app, "GET", "/projects/inbox", json!({})).await;
    let new = json!({ "project_id": inbox["id"], "title": "before" });
    let task = laptop(&app, "POST", "/tasks", new).await;
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());

    let edit = Pending::open(&app, Some(PHONE), "PATCH", &uri).await;
    let resolve = Pending::open(&app, Some(PHONE), "POST", "/projects/resolve").await;
    let code = Pending::open(&app, Some(PHONE), "POST", "/devices/pairings").await;
    let invitation = Pending::open(&app, Some(PHONE), "POST", "/users/invitations").await;
    revoke_phone(&app).await;

    for (pending, body) in [
        (edit, json!({ "title": "after" })),
        (resolve, repo()),
        (code, json!({ "device_name": "tablet" })),
        (invitation, json!({ "name": "ana" })),
    ] {
        let (status, err) = pending.finish(body).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{err}");
        assert_eq!(err["code"], "session_revoked");
    }
    assert_eq!(
        laptop(&app, "GET", &uri, json!({})).await["title"],
        "before"
    );
    let projects = laptop(&app, "GET", "/projects", json!({})).await;
    assert_eq!(projects.as_array().unwrap().len(), 1, "{projects}");
}

#[tokio::test]
async fn a_slow_write_of_a_device_that_is_still_paired_goes_in() {
    let app = app();
    let resolve = Pending::open(&app, Some(PHONE), "POST", "/projects/resolve").await;
    let (status, project) = resolve.finish(repo()).await;
    assert_eq!(status, StatusCode::OK, "{project}");
    assert_eq!(project["name"], "foo");
}

/// A server that starts without sessions, and the code of its first device.
fn open_app() -> (Router, String) {
    let mut store = Store::open_in_memory().unwrap();
    let admin = store.ensure_admin().unwrap();
    let code = store
        .create_pairing_for(admin, "laptop", chrono::Utc::now())
        .unwrap()
        .code;
    let app = router(AppState::new(store, None))
        .layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0))));
    (app, code)
}

#[tokio::test]
async fn a_write_let_in_without_a_session_ends_when_sessions_start_to_be_required() {
    let (app, code) = open_app();
    let resolve = Pending::open(&app, None, "POST", "/projects/resolve").await;
    let pairing = Pending::open(&app, None, "POST", "/devices/pairings").await;
    let invitation = Pending::open(&app, None, "POST", "/users/invitations").await;

    let body = Body::from(json!({ "code": code }).to_string());
    let (status, paired) = send(&app, None, "POST", "/pair", body).await;
    assert_eq!(status, StatusCode::OK, "{paired}");

    for (pending, body) in [
        (resolve, repo()),
        (pairing, json!({ "device_name": "tablet" })),
        (invitation, json!({ "name": "ana" })),
    ] {
        let (status, err) = pending.finish(body).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{err}");
        assert_eq!(err["code"], "unauthorized");
    }
}
