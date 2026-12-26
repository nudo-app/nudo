//! API tests: requests go straight to the router, no sockets involved.

use std::net::SocketAddr;
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use nudo_core::Store;
use nudo_core::api::{CLIENT_HEADER, SESSION_HEADER};
use nudod::{AppState, router};
use serde_json::{Value, json};
use tower::ServiceExt;

/// The router as a loopback peer reaches it; a request that sets its own `ConnectInfo` wins.
fn serve(state: AppState) -> Router {
    router(state).layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0))))
}

fn app(token: Option<&str>) -> Router {
    serve(AppState::new(
        Store::open_in_memory().unwrap(),
        token.map(String::from),
    ))
}

/// Sends a request as `nudo` does, with the client header.
async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    call_with(app, method, uri, body, &[]).await
}

/// Like [`call`], with these headers too.
async fn call_with(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    headers: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(CLIENT_HEADER, "test");
    for (name, value) in headers {
        req = req.header(*name, *value);
    }
    let body = match body {
        Some(json) => {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    respond(app, req.body(body).unwrap()).await
}

/// Sends `req` as it is and returns the status and the JSON body (`null` if empty).
async fn respond(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, value)
}

async fn project(app: &Router) -> String {
    let (status, project) = call(
        app,
        "POST",
        "/projects/resolve",
        Some(json!({
            "key": "forgejo/xleon/foo",
            "name": "foo",
            "kind": "git",
            "root": "/src/foo",
            "machine": "laptop",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    project["id"].as_str().unwrap().to_string()
}

async fn add(app: &Router, project_id: &str, title: &str, due: Option<&str>) -> Value {
    let (status, task) = call(
        app,
        "POST",
        "/tasks",
        Some(json!({ "project_id": project_id, "title": title, "due_date": due })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    task
}

/// The stage definitions of a factory: the mandatory stages and the template, as JSON.
fn factory() -> Vec<Value> {
    let defs = [
        ("open", "5fafff", "blue", false),
        ("needs-input", "ff8787", "danger", false),
        ("planning", "5fffff", "accent", false),
        ("ready", "00d75f", "success", false),
        ("in-progress", "ffff00", "warning", true),
        ("on-review", "ff87d7", "magenta", true),
    ];
    defs.iter()
        .map(|(id, color, tone, blink)| {
            json!({ "id": id, "color": color, "tone": tone, "blink": blink })
        })
        .collect()
}

/// Gives the project the stages of a factory.
async fn give_factory(app: &Router, project_id: &str) {
    let uri = format!("/projects/{project_id}/stages");
    let (status, body) = call(app, "PUT", &uri, Some(json!({ "stages": factory() }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// A request with these headers and no body.
fn request(method: &str, uri: &str, headers: &[(&str, &str)]) -> Request<Body> {
    let mut req = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        req = req.header(*name, *value);
    }
    req.body(Body::empty()).unwrap()
}

/// A request with a JSON body and nothing else: no client header.
fn with_body(method: &str, uri: &str, body: &Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[track_caller]
fn assert_cross_site((status, err): (StatusCode, Value), what: &str) {
    assert_eq!(status, StatusCode::FORBIDDEN, "{what}");
    assert_eq!(err["code"], "cross_site", "{what}");
    assert!(err["error"].is_string(), "{what}");
}

#[tokio::test]
async fn health_is_open() {
    let (status, body) = call(&app(Some("secret")), "GET", "/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["version"], nudo_core::VERSION);
    assert_eq!(body["api_version"], nudo_core::api::API_VERSION);
    assert_eq!(body["api_version"], 27);
    // Anyone can read it, so a new field here is a decision.
    assert_eq!(body.as_object().unwrap().len(), 3, "{body}");

    // Neither the token nor the checks of a server without one apply to it.
    let foreign = [
        ("host", "attacker.example"),
        ("origin", "https://evil.example"),
    ];
    for app in [app(None), app(Some("secret"))] {
        let (status, body) = respond(&app, request("GET", "/health", &foreign)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
    }
}

#[tokio::test]
async fn a_tokenless_server_refuses_foreign_origins() {
    let state = AppState::new(Store::open_in_memory().unwrap(), None);
    let app = serve(state.clone());

    // The audit's request: a web page posting text to /shutdown. The client header, which
    // a page could not send, leaves the Origin as the only thing wrong with it.
    let req = Request::post("/shutdown")
        .header(header::ORIGIN, "https://evil.example")
        .header(header::CONTENT_TYPE, "text/plain")
        .header(CLIENT_HEADER, "test")
        .body(Body::from("stop"))
        .unwrap();
    assert_cross_site(respond(&app, req).await, "POST /shutdown");
    let requested =
        tokio::time::timeout(Duration::from_millis(100), state.shutdown_requested()).await;
    assert!(requested.is_err(), "shutdown was requested");

    for origin in ["https://evil.example", "null"] {
        let req = request("GET", "/tasks", &[("origin", origin)]);
        assert_cross_site(respond(&app, req).await, origin);
    }
    for origin in [
        "http://localhost:5173",
        "http://127.0.0.1:7878",
        "http://[::1]:7878",
    ] {
        let req = request("GET", "/tasks", &[("origin", origin)]);
        let (status, _) = respond(&app, req).await;
        assert_eq!(status, StatusCode::OK, "{origin}");
    }
}

#[tokio::test]
async fn a_tokenless_loopback_server_refuses_foreign_hosts() {
    let app = app(None);
    // What a page on a rebound domain sends.
    for host in [
        "attacker.example",
        "localhost.attacker.example",
        "127.0.0.1.nip.io",
    ] {
        let req = request("GET", "/tasks", &[("host", host)]);
        assert_cross_site(respond(&app, req).await, host);
    }
    for host in [
        "localhost",
        "LOCALHOST:7878",
        "127.0.0.1:7878",
        "[::1]:7878",
    ] {
        let (status, _) = respond(&app, request("GET", "/tasks", &[("host", host)])).await;
        assert_eq!(status, StatusCode::OK, "{host}");
    }

    // Beyond loopback (Tailscale, Docker, a LAN), clients use other names, but a web page
    // still cannot write or send its own Origin.
    let state = AppState::new(Store::open_in_memory().unwrap(), None).with_any_host();
    let any = serve(state);
    let tailnet = ("host", "nudo.tailnet.example");
    let (status, _) = respond(&any, request("GET", "/tasks", &[tailnet])).await;
    assert_eq!(status, StatusCode::OK);
    let page = request(
        "GET",
        "/tasks",
        &[tailnet, ("origin", "https://evil.example")],
    );
    assert_cross_site(respond(&any, page).await, "Origin beyond loopback");
    let write = request("POST", "/shutdown", &[tailnet]);
    assert_cross_site(respond(&any, write).await, "write beyond loopback");
}

#[tokio::test]
async fn tokenless_writes_need_the_client_header() {
    let state = AppState::new(Store::open_in_memory().unwrap(), None);
    let app = serve(state.clone());
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "keep me", None).await;
    let task_uri = format!("/tasks/{}", task["id"].as_str().unwrap());
    let (_, projects) = call(&app, "GET", "/projects", None).await;

    let identity = json!({
        "key": "forgejo/xleon/bar",
        "name": "bar",
        "kind": "git",
        "root": "/src/bar",
        "machine": "laptop",
    });
    let new_task = json!({ "project_id": project_id, "title": "planted" });
    let rename = json!({ "title": "changed" });
    let refused = [
        with_body("POST", "/projects/resolve", &identity),
        with_body("POST", "/tasks", &new_task),
        with_body("PATCH", &task_uri, &rename),
        request("POST", &format!("{task_uri}/complete"), &[]),
        request("DELETE", &task_uri, &[]),
        request("POST", "/shutdown", &[]),
    ];
    for req in refused {
        let what = format!("{} {}", req.method(), req.uri());
        assert_cross_site(respond(&app, req).await, &what);
    }

    // Nothing changed.
    let (_, tasks) = call(&app, "GET", "/tasks", None).await;
    let tasks = tasks.as_array().unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["title"], "keep me");
    assert!(tasks[0]["completed_at"].is_null());
    assert_eq!(call(&app, "GET", "/projects", None).await.1, projects);
    let requested =
        tokio::time::timeout(Duration::from_millis(100), state.shutdown_requested()).await;
    assert!(requested.is_err(), "shutdown was requested");

    // With the header, under any capitalization and with any value, the same writes work.
    let req = with_body("PATCH", &task_uri, &rename);
    let (mut parts, body) = req.into_parts();
    parts.headers.insert(
        header::HeaderName::from_bytes(b"Nudo-Client").unwrap(),
        header::HeaderValue::from_static(""),
    );
    let req = Request::from_parts(parts, body);
    assert_eq!(respond(&app, req).await.0, StatusCode::OK);
    let (status, _) = call(&app, "POST", "/projects/resolve", Some(identity)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(&app, "POST", "/tasks", Some(new_task)).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = call(&app, "POST", &format!("{task_uri}/complete"), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(&app, "DELETE", &task_uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call(&app, "POST", "/shutdown", None).await;
    assert_eq!(status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn with_a_token_host_origin_and_client_header_are_not_checked() {
    let app = app(Some("secret"));
    // A deployment behind Tailscale Serve: the tailnet name in Host. No client header, as
    // from an older client.
    let foreign = [
        ("host", "nudo.tailnet.example"),
        ("origin", "https://evil.example"),
    ];
    let authorized = [foreign[0], foreign[1], ("authorization", "Bearer secret")];
    let (status, _) = respond(&app, request("GET", "/tasks", &authorized)).await;
    assert_eq!(status, StatusCode::OK);
    let identity = json!({
        "key": "forgejo/xleon/foo",
        "name": "foo",
        "kind": "git",
        "root": "/src/foo",
        "machine": "laptop",
    });
    let (mut parts, body) = with_body("POST", "/projects/resolve", &identity).into_parts();
    for (name, value) in authorized {
        parts
            .headers
            .insert(name, header::HeaderValue::from_static(value));
    }
    let resolve = Request::from_parts(parts, body);
    assert_eq!(respond(&app, resolve).await.0, StatusCode::OK);

    // Without the bearer it is the token that is missing, not a check that fails.
    for req in [
        request("GET", "/tasks", &foreign),
        request("POST", "/shutdown", &foreign),
    ] {
        let (status, err) = respond(&app, req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(err["code"], "unauthorized");
    }
}

#[tokio::test]
async fn token_is_required_when_configured() {
    let app = app(Some("secret"));
    let (status, _) = call(&app, "GET", "/projects", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let req = |token: &str| {
        Request::get("/projects")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap()
    };
    let wrong = app.clone().oneshot(req("nope")).await.unwrap();
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
    let right = app.clone().oneshot(req("secret")).await.unwrap();
    assert_eq!(right.status(), StatusCode::OK);
}

#[tokio::test]
async fn token_is_required_on_events() {
    let app = app(Some("secret"));
    let (status, err) = call(&app, "GET", "/events", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "unauthorized");

    let req = |token: &str| {
        Request::get("/events")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap()
    };
    let wrong = app.clone().oneshot(req("nope")).await.unwrap();
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
    // The stream never ends, so only the status is checked.
    let right = app.clone().oneshot(req("secret")).await.unwrap();
    assert_eq!(right.status(), StatusCode::OK);
}

#[tokio::test]
async fn wrong_tokens_are_rejected_even_with_the_right_length() {
    let app = app(Some("secret"));
    let req = |token: &str| {
        Request::get("/projects")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap()
    };
    // The token is hashed and looked up, so each of these must be unknown, however near it
    // is to "secret": the first four have its length and differ in every byte, only the
    // last one, only the first one, or two bytes by the same bit; the last three differ in
    // length but share a prefix with it.
    for token in [
        "public", "secreT", "Secret", "SEcret", "secre", "secrets", "",
    ] {
        let res = app.clone().oneshot(req(token)).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{token:?}");
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let err: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(err["code"], "unauthorized", "{token:?}");
    }
    let right = app.clone().oneshot(req("secret")).await.unwrap();
    assert_eq!(right.status(), StatusCode::OK);
}

#[tokio::test]
async fn resolve_is_stable_and_projects_are_listed() {
    let app = app(None);
    let first = project(&app).await;
    assert_eq!(project(&app).await, first);

    let (_, projects) = call(&app, "GET", "/projects", None).await;
    assert_eq!(projects[0]["id"], first.as_str());
    assert_eq!(projects[0]["open_tasks"], 0);
}

#[tokio::test]
async fn projects_count_their_overdue_tasks_for_the_given_today() {
    let app = app(None);
    let project_id = project(&app).await;
    add(&app, &project_id, "late", Some("2026-10-18")).await;
    add(&app, &project_id, "today", Some("2026-10-19")).await;

    let (_, projects) = call(&app, "GET", "/projects", None).await;
    assert_eq!(projects[0]["overdue_tasks"], 0);
    assert_eq!(projects[0]["open_tasks"], 2);
    let (_, projects) = call(&app, "GET", "/projects?today=2026-10-19", None).await;
    assert_eq!(projects[0]["overdue_tasks"], 1);
    assert_invalid(&app, "GET", "/projects?today=soon", None, "").await;
}

#[tokio::test]
async fn task_lifecycle_with_short_ids() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "write the server", Some("2026-10-19")).await;
    let id = task["id"].as_str().unwrap();
    let short = task["short_id"].as_str().unwrap();
    assert!(id.ends_with(short));

    let (status, done) = call(&app, "POST", &format!("/tasks/{short}/complete"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(done["completed_at"].is_string());

    let (_, open) = call(&app, "GET", "/tasks", None).await;
    assert_eq!(open.as_array().unwrap().len(), 0);
    let (_, all) = call(&app, "GET", "/tasks?status=all", None).await;
    assert_eq!(all.as_array().unwrap().len(), 1);
    let since = |at: &str| format!("/tasks?status=all&completed_since={at}");
    let (_, recent) = call(&app, "GET", &since("2000-01-01T00:00:00Z"), None).await;
    assert_eq!(recent.as_array().unwrap().len(), 1);
    let (_, recent) = call(&app, "GET", &since("2999-01-01T00:00:00Z"), None).await;
    assert_eq!(recent.as_array().unwrap().len(), 0);

    let (_, undone) = call(&app, "POST", &format!("/tasks/{short}/uncomplete"), None).await;
    assert!(undone["completed_at"].is_null());

    let complete = format!("/tasks/{short}/complete");
    let at = json!({ "completed_at": "2026-10-18T21:30:00Z" });
    let (status, done) = call(&app, "POST", &complete, Some(at)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(done["completed_at"], "2026-10-18T21:30:00Z");
    let future = json!({ "completed_at": "2999-01-01T00:00:00Z" });
    let (status, err) = call(&app, "POST", &complete, Some(future)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
    call(&app, "POST", &format!("/tasks/{short}/uncomplete"), None).await;

    let (_, edited) = call(
        &app,
        "PATCH",
        &format!("/tasks/{id}"),
        Some(json!({ "title": "write nudod", "due_date": null })),
    )
    .await;
    assert_eq!(edited["title"], "write nudod");
    assert!(edited["due_date"].is_null());

    let (status, _) = call(&app, "DELETE", &format!("/tasks/{short}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call(&app, "POST", &format!("/tasks/{short}/complete"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    for reference in [id, short] {
        let (status, _) = call(&app, "GET", &format!("/tasks/{reference}"), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}

#[tokio::test]
async fn an_invalid_request_reports_its_reason_and_args() {
    let app = app(None);
    let project = project(&app).await;
    let post = |title: String| {
        let app = app.clone();
        let project = project.clone();
        async move {
            call(
                &app,
                "POST",
                "/tasks",
                Some(json!({ "project_id": project, "title": title })),
            )
            .await
        }
    };

    let (status, err) = post(" ".into()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
    assert_eq!(err["reason"], "title_empty");
    assert_eq!(err["error"], "a task needs a title");
    assert!(err.get("args").is_none(), "{err}");

    let (status, err) = post("x".repeat(231)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["reason"], "title_too_long");
    assert_eq!(err["args"], json!({ "max": "230", "chars": "231" }));

    let (status, err) = call(&app, "POST", "/tasks/ab/complete", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["reason"], "id_too_short");
    assert_eq!(err["args"], json!({ "id": "ab", "min": "4" }));
}

#[tokio::test]
async fn filters_by_project_and_due_date() {
    let app = app(None);
    let project_id = project(&app).await;
    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let inbox_id = inbox["id"].as_str().unwrap();

    add(&app, &project_id, "late", Some("2026-10-10")).await;
    add(&app, &project_id, "today", Some("2026-10-19")).await;
    add(&app, inbox_id, "inbox today", Some("2026-10-19")).await;

    let titles = |v: Value| -> Vec<String> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|t| t["title"].as_str().unwrap().to_string())
            .collect()
    };

    let (_, today) = call(&app, "GET", "/tasks?due=today&today=2026-10-19", None).await;
    assert_eq!(titles(today).len(), 2);

    let uri = format!("/tasks?project_id={project_id}&due=today&today=2026-10-19");
    assert_eq!(titles(call(&app, "GET", &uri, None).await.1), ["today"]);

    let (_, overdue) = call(&app, "GET", "/tasks?due=overdue&today=2026-10-19", None).await;
    assert_eq!(titles(overdue), ["late"]);

    let (status, err) = call(&app, "GET", "/tasks?due=today", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(err["error"].is_string());
}

#[tokio::test]
async fn adding_a_subtask_under_a_deleted_task_is_not_found() {
    let app = app(None);
    let project_id = project(&app).await;
    let parent = add(&app, &project_id, "parent", None).await;
    let id = parent["id"].as_str().unwrap();
    let (status, _) = call(&app, "DELETE", &format!("/tasks/{id}"), None).await;
    assert!(status.is_success());

    let (status, err) = call(
        &app,
        "POST",
        "/tasks",
        Some(json!({ "project_id": project_id, "parent_id": id, "title": "orphan" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(err["error"].is_string());
}

#[tokio::test]
async fn tasks_filter_by_parent() {
    let app = app(None);
    let project_id = project(&app).await;
    let parent = add(&app, &project_id, "parent", None).await;
    let other = add(&app, &project_id, "other", None).await;
    let sub = |parent: &Value, title: &str| json!({ "project_id": project_id, "parent_id": parent["id"], "title": title });
    let (_, done) = call(&app, "POST", "/tasks", Some(sub(&parent, "done child"))).await;
    call(&app, "POST", "/tasks", Some(sub(&parent, "open child"))).await;
    call(&app, "POST", "/tasks", Some(sub(&other, "other child"))).await;
    let done_id = done["id"].as_str().unwrap();
    call(&app, "POST", &format!("/tasks/{done_id}/complete"), None).await;

    let uri = format!(
        "/tasks?parent_id={}&status=all",
        parent["id"].as_str().unwrap()
    );
    let (status, children) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    let titles: Vec<&str> = children
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["done child", "open child"]);

    let (status, _) = call(&app, "GET", "/tasks?parent_id=nope", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn subtasks_nest_to_the_fifth_level_and_never_in_a_cycle() {
    let app = app(None);
    let project_id = project(&app).await;
    let top = add(&app, &project_id, "a", None).await;
    let mut above = top["id"].clone();
    for title in ["b", "c", "d", "e"] {
        let body = json!({"project_id": project_id, "parent_id": above, "title": title});
        let (status, task) = call(&app, "POST", "/tasks", Some(body)).await;
        assert_eq!(status, StatusCode::CREATED, "{task}");
        above = task["id"].clone();
    }

    let uri = format!("/tasks/{}", top["id"].as_str().unwrap());
    let body = json!({"parent_id": above});
    let (status, err) = call(&app, "PATCH", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert_eq!(err["reason"], "under_own_subtask", "{err}");
}

#[tokio::test]
async fn tasks_filter_by_parent_reaches_the_subtree_with_descendants() {
    let app = app(None);
    let project_id = project(&app).await;
    let a = add(&app, &project_id, "a", None).await;
    let mut above = a["id"].clone();
    for title in ["b", "c"] {
        let body = json!({"project_id": project_id, "parent_id": above, "title": title});
        above = call(&app, "POST", "/tasks", Some(body)).await.1["id"].clone();
    }

    for (query, expected) in [("", vec!["b"]), ("&descendants=true", vec!["b", "c"])] {
        let uri = format!("/tasks?parent_id={}{query}", a["id"].as_str().unwrap());
        let (status, found) = call(&app, "GET", &uri, None).await;
        assert_eq!(status, StatusCode::OK);
        let titles: Vec<&str> = found
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["title"].as_str().unwrap())
            .collect();
        assert_eq!(titles, expected, "{uri}");
    }
}

#[tokio::test]
async fn ambiguous_short_id_is_a_conflict() {
    let app = app(None);
    let project_id = project(&app).await;
    let first = add(&app, &project_id, "first", None).await;
    let second = add(&app, &project_id, "second", None).await;

    // UUIDv7 ids created back to back share their leading timestamp characters.
    let (a, b) = (
        first["id"].as_str().unwrap(),
        second["id"].as_str().unwrap(),
    );
    let common = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    assert!(common >= 4, "{a} and {b} share fewer than 4 characters");
    let prefix = &a[..4];

    let (status, err) = call(&app, "GET", &format!("/tasks/{prefix}"), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "ambiguous");
    assert_eq!(err["entity"], "task");
    assert_eq!(err["reference"], prefix);

    let complete = format!("/tasks/{prefix}/complete");
    let (status, err) = call(&app, "POST", &complete, None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "ambiguous");
    let (_, open) = call(&app, "GET", "/tasks", None).await;
    assert_eq!(open.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn comments_are_added_read_with_their_task_and_deleted() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "discuss", None).await;
    let short = task["short_id"].as_str().unwrap();
    assert_eq!(task["comments"], json!([]));

    let uri = format!("/tasks/{short}/comments");
    let body = json!({ "body_md": "first\n\n- point" });
    let (status, first) = call(&app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{first}");
    assert_eq!(first["task_id"], task["id"]);
    assert_eq!(first["body_md"], "first\n\n- point");
    let first_id = first["id"].as_str().unwrap();
    assert!(first_id.ends_with(first["short_id"].as_str().unwrap()));
    let (_, second) = call(&app, "POST", &uri, Some(json!({ "body_md": "second" }))).await;

    let (status, read) = call(&app, "GET", &format!("/tasks/{short}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(read["comments"], json!([first, second]));
    // Commenting is not editing the task.
    assert_eq!(read["updated_at"], task["updated_at"]);
    let (_, listed) = call(&app, "GET", "/tasks", None).await;
    assert_eq!(listed[0]["comments"], json!([first, second]));

    // Looked up by its short ID, in either case.
    let second_short = second["short_id"].as_str().unwrap();
    let uri = format!("/comments/{}", second_short.to_uppercase());
    let (status, found) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found, second);

    // Edited by its short ID: only the body changes, and the task is not touched.
    let uri = format!("/comments/{second_short}");
    let (status, edited) = call(&app, "PATCH", &uri, Some(json!({ "body_md": "2nd\nline" }))).await;
    assert_eq!(status, StatusCode::OK, "{edited}");
    assert_eq!(edited["body_md"], "2nd\nline");
    for key in ["id", "task_id", "author", "created_at"] {
        assert_eq!(edited[key], second[key], "{key}");
    }
    let (_, read) = call(&app, "GET", &format!("/tasks/{short}"), None).await;
    assert_eq!(read["comments"], json!([first, edited]));
    assert_eq!(read["updated_at"], task["updated_at"]);

    // By its short ID, then by its full ID.
    let (status, _) = call(&app, "DELETE", &format!("/comments/{second_short}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call(&app, "DELETE", &format!("/comments/{first_id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, read) = call(&app, "GET", &format!("/tasks/{short}"), None).await;
    assert_eq!(read["comments"], json!([]));

    let (status, err) = call(&app, "DELETE", &format!("/comments/{first_id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
    let (status, err) = call(&app, "GET", &format!("/comments/{first_id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
    assert_eq!(err["entity"], "comment");
    assert_eq!(err["reference"], first_id);
}

#[tokio::test]
async fn comment_errors_map_to_http_statuses() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "t", None).await;
    let uri = format!("/tasks/{}/comments", task["id"].as_str().unwrap());

    let (status, err) = call(&app, "POST", &uri, Some(json!({}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
    let body = json!({ "body_md": "escape \u{1b}[31m" });
    assert_control_character(
        call(&app, "POST", &uri, Some(body)).await,
        "U+001B",
        "comment",
    );

    let unknown = uuid::Uuid::now_v7();
    let body = json!({ "body_md": "x" });
    let (status, err) = call(
        &app,
        "POST",
        &format!("/tasks/{unknown}/comments"),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");

    // Two comments made back to back share their leading characters.
    let (_, one) = call(&app, "POST", &uri, Some(json!({ "body_md": "one" }))).await;
    let (_, two) = call(&app, "POST", &uri, Some(json!({ "body_md": "two" }))).await;
    let prefix = &one["id"].as_str().unwrap()[..4];
    assert!(two["id"].as_str().unwrap().starts_with(prefix));
    let (status, err) = call(&app, "DELETE", &format!("/comments/{prefix}"), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "ambiguous");
    assert_eq!(err["entity"], "comment");
    assert_eq!(err["reference"], prefix);
    let (status, err) = call(&app, "DELETE", "/comments/xyz", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");

    // Editing names the comment the same way, and checks the body as adding does.
    let edit = json!({ "body_md": "edited" });
    let (status, err) = call(&app, "PATCH", &format!("/comments/{prefix}"), Some(edit)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "ambiguous");
    let (status, err) = call(
        &app,
        "PATCH",
        "/comments/ffffff",
        Some(json!({ "body_md": "x" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
    let (status, err) = call(
        &app,
        "PATCH",
        "/comments/xyz",
        Some(json!({ "body_md": "x" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
    let one_id = one["id"].as_str().unwrap();
    let edit_uri = format!("/comments/{one_id}");
    let body = json!({ "body_md": "escape \u{1b}[31m" });
    assert_control_character(
        call(&app, "PATCH", &edit_uri, Some(body)).await,
        "U+001B",
        "comment",
    );

    // A deleted task takes no comments, and its own can't be deleted.
    let gone = format!("/tasks/{}", task["id"].as_str().unwrap());
    call(&app, "DELETE", &gone, None).await;
    let (status, _) = call(&app, "POST", &uri, Some(json!({ "body_md": "x" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let one = one["id"].as_str().unwrap();
    let (status, _) = call(&app, "DELETE", &format!("/comments/{one}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/comments/{one}"),
        Some(json!({ "body_md": "x" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn links_are_added_found_by_url_and_unlinked() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "fix", None).await;
    let short = task["short_id"].as_str().unwrap();
    let other = add(&app, &project_id, "other", None).await;
    let other_short = other["short_id"].as_str().unwrap();
    assert_eq!(task["links"], json!([]));

    let uri = format!("/tasks/{short}/links");
    let item = json!({ "url": "https://GitHub.com/Acme/App/pull/7?x=1#top" });
    let (status, link) = call(&app, "POST", &uri, Some(item)).await;
    assert_eq!(status, StatusCode::CREATED, "{link}");
    assert_eq!(link["source"], "github:github.com/acme/app");
    assert_eq!(link["kind"], "pull_request");
    assert_eq!(link["remote_id"], "7");
    assert_eq!(link["state"], "");

    // Again on the same task: the link it has, with 200.
    let again = json!({ "url": "https://github.com/acme/app/pull/7" });
    let (status, same) = call(&app, "POST", &uri, Some(again.clone())).await;
    assert_eq!(status, StatusCode::OK, "{same}");
    assert_eq!(same["id"], link["id"]);

    // On another task: its own link, with 201.
    let other_uri = format!("/tasks/{other_short}/links");
    let (status, shared) = call(&app, "POST", &other_uri, Some(again)).await;
    assert_eq!(status, StatusCode::CREATED, "{shared}");
    assert_ne!(shared["id"], link["id"]);

    // Links come with their task, and the task is found by any form of the URL.
    let (_, read) = call(&app, "GET", &format!("/tasks/{short}"), None).await;
    assert_eq!(read["links"], json!([link]));
    let find = "/links?url=https%3A%2F%2Fgithub.com%2Facme%2Fapp%2Fpulls%2F7";
    let (status, found) = call(&app, "GET", find, None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    assert_eq!(found["id"], task["id"]);
    // Every task of the item, the oldest link first.
    let all = "/links/tasks?url=https%3A%2F%2Fgithub.com%2Facme%2Fapp%2Fpulls%2F7";
    let (status, found) = call(&app, "GET", all, None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    let ids: Vec<_> = found.as_array().unwrap().iter().map(|t| &t["id"]).collect();
    assert_eq!(ids, [&task["id"], &other["id"]]);

    // Unlinking by a fragment, only among the task's own links.
    let fragment = &link["id"].as_str().unwrap()[26..];
    let wrong = format!("/tasks/{other_short}/links/{fragment}");
    let (status, err) = call(&app, "DELETE", &wrong, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{err}");
    let (status, _) = call(&app, "DELETE", &format!("{uri}/{fragment}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, read) = call(&app, "GET", &format!("/tasks/{short}"), None).await;
    assert_eq!(read["links"], json!([]));
    // The other task keeps its link: no tombstone is found, and `GET /links` answers it.
    let (_, found) = call(&app, "GET", all, None).await;
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["id"], other["id"]);
    let (status, found) = call(&app, "GET", find, None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    assert_eq!(found["id"], other["id"]);
    // Once it is detached too, nobody has it: `[]` and 404.
    let shared_id = shared["id"].as_str().unwrap();
    let (status, _) = call(&app, "DELETE", &format!("{other_uri}/{shared_id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, found) = call(&app, "GET", all, None).await;
    assert_eq!((status, &found), (StatusCode::OK, &json!([])));
    let (status, err) = call(&app, "GET", find, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{err}");
    assert_eq!(err["code"], "not_found");
}

#[tokio::test]
async fn a_web_page_is_linked_and_found_by_any_form_of_its_url() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "t", None).await;
    let uri = format!("/tasks/{}/links", task["id"].as_str().unwrap());

    let body = json!({ "url": "https://acme.atlassian.net/browse/CB-6015#c1" });
    let (status, link) = call(&app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{link}");
    assert_eq!(link["source"], "web:acme.atlassian.net");
    assert_eq!(link["kind"], "link");
    assert_eq!(link["remote_id"], "acme.atlassian.net/browse/CB-6015");
    assert_eq!(link["state"], "");

    let find = "/links?url=https%3A%2F%2FACME.atlassian.net%2Fbrowse%2FCB-6015%2F";
    let (status, found) = call(&app, "GET", find, None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    assert_eq!(found["id"], task["id"]);
}

#[tokio::test]
async fn link_errors_map_to_http_statuses() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "t", None).await;
    let uri = format!("/tasks/{}/links", task["id"].as_str().unwrap());

    let body = json!({ "url": "https://example.com/a/b/issues/1" });
    let (status, err) = call(&app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert_eq!(err["code"], "invalid");
    // An unknown host with its service.
    let body = json!({ "url": "https://git.example.com/a/b/issues/1", "service": "forgejo" });
    let (status, link) = call(&app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{link}");
    assert_eq!(link["source"], "forgejo:git.example.com/a/b");

    let unknown = uuid::Uuid::now_v7();
    let body = json!({ "url": "https://github.com/a/b/issues/1" });
    let (status, _) = call(&app, "POST", &format!("/tasks/{unknown}/links"), Some(body)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, err) = call(&app, "DELETE", &format!("{uri}/xyz"), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    let (status, err) = call(&app, "GET", "/links", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    let (status, err) = call(&app, "GET", "/links?url=nope", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
}

#[tokio::test]
async fn a_question_holds_its_task_in_needs_input_until_it_is_answered() {
    let app = app(None);
    let project = project(&app).await;
    give_factory(&app, &project).await;
    let task = add(&app, &project, "t", None).await;
    let short = task["short_id"].as_str().unwrap();
    let mut events = EventReader::open(&app).await;
    let inbox = {
        let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
        inbox["id"].as_str().unwrap().to_string()
    };

    let uri = format!("/tasks/{short}/comments");
    let ask = json!({ "body_md": "which?", "options": ["a", "b"], "author": "Opus" });
    let (status, question) = call(&app, "POST", &uri, Some(ask)).await;
    assert_eq!(status, StatusCode::CREATED, "{question}");
    assert_eq!(question["kind"], "question");
    assert_eq!(question["options"], json!(["a", "b"]));
    assert_eq!(question["reply_to"], Value::Null);

    // The task left `needs-input` is refused, with the question named.
    let task_uri = format!("/tasks/{short}");
    for stage in [json!("in-progress"), json!("open")] {
        let (status, err) = call(&app, "PATCH", &task_uri, Some(json!({ "stage": stage }))).await;
        assert_eq!(status, StatusCode::CONFLICT, "{err}");
        assert_eq!(err["code"], "open_questions");
        assert!(
            err["error"]
                .as_str()
                .unwrap()
                .contains(question["short_id"].as_str().unwrap()),
            "{err}"
        );
    }

    // Losing the stage is allowed and keeps the question open; `open` is still refused.
    let (status, parked) = call(&app, "PATCH", &task_uri, Some(json!({ "stage": null }))).await;
    assert_eq!(status, StatusCode::OK, "{parked}");
    assert_eq!(parked["stage"], Value::Null);
    let (status, err) = call(&app, "PATCH", &task_uri, Some(json!({ "stage": "open" }))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    let (status, back) = call(
        &app,
        "PATCH",
        &task_uri,
        Some(json!({ "stage": "needs-input" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{back}");

    // The answer to the last open question, by fragment, sends the task to `open`; leaving
    // is then allowed.
    let reply = json!({ "body_md": "a", "reply_to": question["short_id"] });
    let (status, answer) = call(&app, "POST", &uri, Some(reply)).await;
    assert_eq!(status, StatusCode::CREATED, "{answer}");
    assert_eq!(answer["reply_to"], question["id"]);
    let (_, read) = call(&app, "GET", &task_uri, None).await;
    assert_eq!(read["stage"], "open");
    let (status, left) = call(
        &app,
        "PATCH",
        &task_uri,
        Some(json!({ "stage": "in-progress" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{left}");

    // A reply to a comment that does not exist, and a note withdrawn, are refused.
    let missing = json!({ "body_md": "x", "reply_to": uuid::Uuid::now_v7() });
    let (status, _) = call(&app, "POST", &uri, Some(missing)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let withdraw = format!(
        "/comments/{}/withdraw",
        answer["short_id"].as_str().unwrap()
    );
    let (status, err) = call(&app, "POST", &withdraw, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert_eq!(err["reason"], "not_a_question");

    // The question's creation announced its task already in `needs-input`.
    let seen = events.until_sentinel(&app, &inbox).await;
    assert_eq!(seen[0].0, "task_updated");
    assert_eq!(seen[0].1["task"]["stage"], "needs-input");
    assert_eq!(seen[1].0, "comment_added");
    assert_eq!(seen[1].1["comment"]["kind"], "question");
    // The answer announced its task already in `open`.
    let answered = seen
        .iter()
        .find(|(name, data)| name == "task_updated" && data["task"]["stage"] == "open")
        .expect("a task_updated with stage open");
    assert_eq!(answered.1["task"]["id"], seen[0].1["task"]["id"]);
}

#[tokio::test]
async fn a_comment_event_carries_the_task_with_its_comments() {
    let app = app(None);
    let setup = WriteSetup::new(&app).await;
    let mut events = EventReader::open(&app).await;

    let uri = format!("/tasks/{}/comments", setup.short);
    let (status, _) = call(&app, "POST", &uri, Some(json!({ "body_md": "new" }))).await;
    assert_eq!(status, StatusCode::CREATED);
    let uri = format!("/comments/{}", setup.comment);
    let (status, _) = call(&app, "PATCH", &uri, Some(json!({ "body_md": "changed" }))).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(&app, "DELETE", &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let seen = events.until_sentinel(&app, &setup.inbox).await;
    let bodies = |data: &Value| -> Vec<String> {
        let comments = data["task"]["comments"].as_array().unwrap();
        comments
            .iter()
            .map(|c| c["body_md"].as_str().unwrap().to_string())
            .collect()
    };
    let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "task_updated",
            "comment_added",
            "task_updated",
            "task_updated"
        ]
    );
    assert_eq!(bodies(&seen[0].1), ["a comment", "which one?", "new"]);
    let added = &seen[1].1;
    assert_eq!(added["comment"]["body_md"], "new");
    assert_eq!(added["comment"]["task_id"], seen[0].1["task"]["id"]);
    assert_eq!(added["project_id"], seen[0].1["task"]["project_id"]);
    assert_eq!(bodies(&seen[2].1), ["changed", "which one?", "new"]);
    assert_eq!(bodies(&seen[3].1), ["which one?", "new"]);
}

#[tokio::test]
async fn patch_rejects_an_empty_title() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "keep me", None).await;
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());

    for title in ["   ", ""] {
        let (status, err) = call(&app, "PATCH", &uri, Some(json!({ "title": title }))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{title:?}");
        assert_eq!(err["code"], "invalid");
    }
    let (_, unchanged) = call(&app, "GET", &uri, None).await;
    assert_eq!(unchanged["title"], "keep me");
}

#[tokio::test]
async fn a_task_has_a_stage_that_the_api_sets_filters_and_completing_clears() {
    let app = app(None);
    let project_id = project(&app).await;
    give_factory(&app, &project_id).await;
    let task = add(&app, &project_id, "staged", None).await;
    let other = add(&app, &project_id, "plain", None).await;
    assert_eq!(task["stage"], Value::Null);
    assert_eq!(task["stage_entered_at"], Value::Null);
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());

    let (status, staged) = call(&app, "PATCH", &uri, Some(json!({ "stage": "on-review" }))).await;
    assert_eq!(status, StatusCode::OK, "{staged}");
    assert_eq!(staged["stage"], "on-review");
    // The task carries when it entered the stage, and an edit does not change it.
    assert_eq!(staged["stage_entered_at"], staged["updated_at"]);
    let (_, edited) = call(&app, "PATCH", &uri, Some(json!({ "title": "renamed" }))).await;
    assert_eq!(edited["stage_entered_at"], staged["stage_entered_at"]);
    assert_ne!(edited["updated_at"], staged["updated_at"]);
    let (_, listed) = call(&app, "GET", "/tasks?stage=on-review", None).await;
    let ids: Vec<&Value> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|t| &t["id"])
        .collect();
    assert_eq!(ids, [&task["id"]]);
    assert_ne!(task["id"], other["id"]);

    // A stage this build does not know is refused, and the stored one stays.
    let (status, err) = call(&app, "PATCH", &uri, Some(json!({ "stage": "bogus" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
    let (_, read) = call(&app, "GET", &uri, None).await;
    assert_eq!(read["stage"], "on-review");

    let (_, done) = call(&app, "POST", &format!("{uri}/complete"), None).await;
    assert_eq!(done["stage"], Value::Null);
    assert_eq!(done["stage_entered_at"], Value::Null);
    let (status, err) = call(&app, "PATCH", &uri, Some(json!({ "stage": "in-progress" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
    let (_, undone) = call(&app, "POST", &format!("{uri}/uncomplete"), None).await;
    assert_eq!(undone["stage"], Value::Null);

    // An old id is no longer written, and the error lists the valid ones.
    let (status, err) = call(&app, "PATCH", &uri, Some(json!({ "stage": "wip" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert!(
        err["error"].as_str().unwrap().contains("in-progress"),
        "{err}"
    );
    // Filtering by an id no stage has is an empty list, not an error; only a text that is
    // not an id is refused.
    let (status, none) = call(&app, "GET", "/tasks?stage=grooming", None).await;
    assert_eq!(status, StatusCode::OK, "{none}");
    assert_eq!(none, json!([]));
    let (status, err) = call(&app, "GET", "/tasks?stage=Not%20An%20Id", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");

    // A new task may carry one, and a patch with `null` clears it.
    let body = json!({ "project_id": project_id, "title": "born", "stage": "planning" });
    let (status, born) = call(&app, "POST", "/tasks", Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{born}");
    assert_eq!(born["stage"], "planning");
    let uri = format!("/tasks/{}", born["id"].as_str().unwrap());
    let (_, cleared) = call(&app, "PATCH", &uri, Some(json!({ "stage": null }))).await;
    assert_eq!(cleared["stage"], Value::Null);
}

/// The ids of the stages of a project, as the API sends them.
fn stage_ids(project: &Value) -> Vec<String> {
    let stages = project["stages"].as_array().unwrap();
    stages
        .iter()
        .map(|s| s["id"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn a_project_has_the_mandatory_stages_until_it_sets_its_own() {
    let app = app(None);
    let project_id = project(&app).await;
    let uri = format!("/projects/{project_id}/stages");
    let listed = async |app: &Router| -> Value {
        let (_, all) = call(app, "GET", "/projects", None).await;
        let all = all.as_array().unwrap().clone();
        all.into_iter()
            .find(|p| p["id"] == project_id.as_str())
            .unwrap()
    };
    assert_eq!(stage_ids(&listed(&app).await), ["open", "needs-input"]);

    let (status, set) = call(&app, "PUT", &uri, Some(json!({ "stages": factory() }))).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(stage_ids(&set).len(), 6);
    assert_eq!(set["stages"][4]["blink"], true);
    // The server writes the fallback colours of the tone.
    assert_eq!(set["stages"][0]["tone"], "blue");
    assert_eq!(set["stages"][0]["color_light"], "005fd7");
    assert_eq!(stage_ids(&listed(&app).await), stage_ids(&set));

    // The project's stages are what a task may have.
    let task = add(&app, &project_id, "t", None).await;
    let task_uri = format!("/tasks/{}", task["id"].as_str().unwrap());
    let (status, staged) = call(&app, "PATCH", &task_uri, Some(json!({ "stage": "ready" }))).await;
    assert_eq!(status, StatusCode::OK, "{staged}");
    let (status, err) = call(&app, "PATCH", &task_uri, Some(json!({ "stage": "qa" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert_eq!(err["reason"], "stage_not_in_project");
    assert_eq!(
        err["args"]["valid"],
        "open, needs-input, planning, ready, in-progress, on-review"
    );

    // Back to the mandatory ones: the task must say where it goes.
    let mandatory: Vec<Value> = factory().into_iter().take(2).collect();
    let (status, err) = call(&app, "PUT", &uri, Some(json!({ "stages": mandatory }))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "stage_in_use");
    let moves = json!({ "ready": null, "planning": null, "in-progress": null, "on-review": null });
    let body = json!({ "stages": mandatory, "moves": moves });
    let (status, set) = call(&app, "PUT", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(stage_ids(&set), ["open", "needs-input"]);
    let (_, read) = call(&app, "GET", &task_uri, None).await;
    assert_eq!(read["stage"], Value::Null);
}

#[tokio::test]
async fn setting_stages_refuses_what_is_not_a_valid_list() {
    let app = app(None);
    let project_id = project(&app).await;
    let uri = format!("/projects/{project_id}/stages");
    let put =
        async |stages: Vec<Value>| call(&app, "PUT", &uri, Some(json!({ "stages": stages }))).await;
    let without =
        |id: &str| -> Vec<Value> { factory().into_iter().filter(|s| s["id"] != id).collect() };
    for id in ["open", "needs-input"] {
        let (status, err) = put(without(id)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
        assert_eq!(err["reason"], "mandatory_stage");
        assert_eq!(err["args"]["stage"], id);
    }
    // An id that is not one reads as `unknown`, so both are refused the same way.
    for id in ["unknown", "Not An Id"] {
        let mut stages = factory();
        stages.push(json!({ "id": id, "color": "000000" }));
        let (status, err) = put(stages).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
        assert_eq!(err["reason"], "invalid_stage_id");
    }
    let mut repeated = factory();
    repeated.push(json!({ "id": "ready", "color": "000000" }));
    assert_eq!(put(repeated).await.0, StatusCode::BAD_REQUEST);
    let mut long = factory();
    long[2]["name"] = json!("n".repeat(33));
    assert_eq!(put(long).await.0, StatusCode::BAD_REQUEST);
    let mut control = factory();
    control[2]["name"] = json!("a\u{7}");
    let (status, err) = put(control).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert_eq!(err["code"], "control_character");
    let mut many = factory();
    many.extend((0..30).map(|i| json!({ "id": format!("s{i}"), "color": "000000" })));
    let (status, err) = put(many).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert_eq!(err["reason"], "too_many_stages");
    let missing = format!("/projects/{}/stages", uuid::Uuid::now_v7());
    let body = json!({ "stages": factory() });
    assert_eq!(
        call(&app, "PUT", &missing, Some(body)).await.0,
        StatusCode::NOT_FOUND
    );

    // A move from a stage that stays, or to one that goes, is refused.
    give_factory(&app, &project_id).await;
    let body = json!({ "stages": without("ready"), "moves": { "planning": null } });
    assert_eq!(
        call(&app, "PUT", &uri, Some(body)).await.0,
        StatusCode::BAD_REQUEST
    );
    let body = json!({ "stages": without("ready"), "moves": { "ready": "ready" } });
    let (status, err) = call(&app, "PUT", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert_eq!(err["reason"], "stage_not_in_project");
}

#[tokio::test]
async fn setting_stages_announces_the_project_and_then_each_task_it_moved() {
    let app = app(None);
    let project_id = project(&app).await;
    give_factory(&app, &project_id).await;
    let moving = add(&app, &project_id, "moving", None).await;
    let still = add(&app, &project_id, "still", None).await;
    for (task, stage) in [(&moving, "ready"), (&still, "planning")] {
        let uri = format!("/tasks/{}", task["id"].as_str().unwrap());
        let (status, _) = call(&app, "PATCH", &uri, Some(json!({ "stage": stage }))).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let inbox = inbox["id"].as_str().unwrap().to_string();
    let mut events = EventReader::open(&app).await;

    let stages: Vec<Value> = factory()
        .into_iter()
        .filter(|s| s["id"] != "ready")
        .collect();
    let body = json!({ "stages": stages, "moves": { "ready": "planning" } });
    let uri = format!("/projects/{project_id}/stages");
    let (status, set) = call(&app, "PUT", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{set}");

    let seen = events.until_sentinel(&app, &inbox).await;
    let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["project_updated", "task_updated"]);
    assert_eq!(seen[0].1["project"]["id"], project_id.as_str());
    assert_eq!(seen[1].1["task"]["id"], moving["id"]);
    assert_eq!(seen[1].1["task"]["stage"], "planning");
}

#[tokio::test]
async fn a_patch_adds_to_the_notes_and_announces_the_task() {
    let app = app(None);
    let project = project(&app).await;
    let task = add(&app, &project, "t", None).await;
    let uri = format!("/tasks/{}", task["short_id"].as_str().unwrap());
    let (status, _) = call(&app, "PATCH", &uri, Some(json!({ "notes_md": "first" }))).await;
    assert_eq!(status, StatusCode::OK);
    let mut events = EventReader::open(&app).await;
    let inbox = {
        let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
        inbox["id"].as_str().unwrap().to_string()
    };

    let patch = json!({ "notes_append": "last", "notes_prepend": "zero" });
    let (status, patched) = call(&app, "PATCH", &uri, Some(patch)).await;
    assert_eq!(status, StatusCode::OK, "{patched}");
    assert_eq!(patched["notes_md"], "zero\n\nfirst\n\nlast");

    let both = json!({ "notes_md": "x", "notes_append": "y" });
    let (status, err) = call(&app, "PATCH", &uri, Some(both)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert_eq!(err["code"], "invalid");

    let seen = events.until_sentinel(&app, &inbox).await;
    let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["task_updated"]);
    assert_eq!(seen[0].1["task"]["notes_md"], "zero\n\nfirst\n\nlast");
}

#[tokio::test]
async fn a_patch_with_stale_notes_is_a_conflict_and_writes_nothing() {
    let app = app(None);
    let project = project(&app).await;
    let task = add(&app, &project, "t", None).await;
    let uri = format!("/tasks/{}", task["short_id"].as_str().unwrap());
    let (status, patched) = call(&app, "PATCH", &uri, Some(json!({ "notes_md": "first" }))).await;
    assert_eq!(status, StatusCode::OK);
    let hash = patched["notes_hash"].as_str().unwrap().to_string();
    assert_eq!(hash, nudo_core::model::notes_hash("first"));

    let patch = json!({ "notes_md": "second", "if_notes_hash": hash });
    let (status, patched) = call(&app, "PATCH", &uri, Some(patch.clone())).await;
    assert_eq!(status, StatusCode::OK, "{patched}");
    assert_eq!(patched["notes_md"], "second");

    let (status, err) = call(&app, "PATCH", &uri, Some(patch)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "notes_changed");
    let (_, current) = call(&app, "GET", &uri, None).await;
    assert_eq!(current["notes_md"], "second");
}

#[tokio::test]
async fn the_saves_that_continue_an_edit_leave_one_version() {
    let app = app(None);
    let project = project(&app).await;
    let task = add(&app, &project, "t", None).await;
    let uri = format!("/tasks/{}", task["short_id"].as_str().unwrap());
    let history = format!("{uri}/notes/history");
    let (_, mut current) = call(&app, "PATCH", &uri, Some(json!({ "notes_md": "before" }))).await;
    let first_hash = current["notes_hash"].clone();

    // The first save of an edit does not say it continues, which keeps what was there.
    for save in 0..30 {
        let patch = json!({
            "notes_md": format!("save {save}"),
            "if_notes_hash": current["notes_hash"],
            "continues_edit": save > 0,
        });
        let (status, patched) = call(&app, "PATCH", &uri, Some(patch)).await;
        assert_eq!(status, StatusCode::OK, "{patched}");
        current = patched;
    }
    let (_, versions) = call(&app, "GET", &history, None).await;
    assert_eq!(versions.as_array().unwrap().len(), 1, "{versions}");
    assert_eq!(versions[0]["notes_md"], "before");

    let stale = json!({ "notes_md": "lost", "if_notes_hash": first_hash, "continues_edit": true });
    let (status, err) = call(&app, "PATCH", &uri, Some(stale)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "notes_changed");
    let (_, unchanged) = call(&app, "GET", &uri, None).await;
    assert_eq!(unchanged["notes_md"], "save 29");

    let unchecked = json!({ "notes_md": "no hash", "continues_edit": true });
    let (status, _) = call(&app, "PATCH", &uri, Some(unchecked)).await;
    assert_eq!(status, StatusCode::OK);
    let (_, versions) = call(&app, "GET", &history, None).await;
    assert_eq!(versions.as_array().unwrap().len(), 2, "{versions}");
    assert_eq!(versions[0]["notes_md"], "save 29");
}

#[tokio::test]
async fn an_edit_that_continues_after_its_first_change_keeps_the_original() {
    let app = app(None);
    let project = project(&app).await;
    let task = add(&app, &project, "t", None).await;
    let uri = format!("/tasks/{}", task["short_id"].as_str().unwrap());
    let (_, mut current) = call(&app, "PATCH", &uri, Some(json!({ "notes_md": "original" }))).await;

    // A first save that changes nothing records no version, so the next one still leaves
    // the field out.
    for (notes, continues) in [("original", false), ("typed", false), ("typed more", true)] {
        let patch = json!({
            "notes_md": notes,
            "if_notes_hash": current["notes_hash"],
            "continues_edit": continues,
        });
        let (status, patched) = call(&app, "PATCH", &uri, Some(patch)).await;
        assert_eq!(status, StatusCode::OK, "{patched}");
        current = patched;
    }
    assert_eq!(current["notes_md"], "typed more");
    let (_, versions) = call(&app, "GET", &format!("{uri}/notes/history"), None).await;
    assert_eq!(versions.as_array().unwrap().len(), 1, "{versions}");
    assert_eq!(versions[0]["notes_md"], "original");
}

#[tokio::test]
async fn the_history_lists_the_replaced_notes_newest_first() {
    let app = app(None);
    let project = project(&app).await;
    let task = add(&app, &project, "t", None).await;
    let uri = format!("/tasks/{}", task["short_id"].as_str().unwrap());
    let history = format!("{uri}/notes/history");
    let (status, none) = call(&app, "GET", &history, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(none, json!([]));

    for (notes, author) in [("one", "  "), ("two", "Opus"), ("three", "x\ny")] {
        let patch = json!({ "notes_md": notes, "author": author });
        let (status, _) = call(&app, "PATCH", &uri, Some(patch)).await;
        let expected = if author.contains('\n') {
            StatusCode::BAD_REQUEST
        } else {
            StatusCode::OK
        };
        assert_eq!(status, expected, "{notes}");
    }
    let (status, versions) = call(&app, "GET", &history, None).await;
    assert_eq!(status, StatusCode::OK);
    let versions = versions.as_array().unwrap();
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0]["seq"], 1);
    assert_eq!(versions[0]["notes_md"], "one");
    assert_eq!(versions[0]["replaced_by"], "Opus");
    assert!(versions[0]["replaced_at"].is_string());

    let (status, err) = call(&app, "GET", "/tasks/ffffffff/notes/history", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{err}");
    assert_eq!(err["code"], "not_found");
}

#[track_caller]
fn assert_control_character((status, err): (StatusCode, Value), found: &str, what: &str) {
    assert_eq!(status, StatusCode::BAD_REQUEST, "{what}");
    assert_eq!(err["code"], "control_character", "{what}");
    let message = err["error"].as_str().unwrap();
    assert!(
        message.contains(&format!("(found {found})")),
        "{what}: {message}"
    );
}

#[tokio::test]
async fn control_characters_in_titles_notes_and_project_names_are_refused() {
    let app = app(None);
    let project_id = project(&app).await;

    let new = |body: Value| call(&app, "POST", "/tasks", Some(body));
    let refused = new(json!({ "project_id": project_id, "title": "a\u{1b}[2Jb" })).await;
    assert_control_character(refused, "U+001B", "POST /tasks title");
    let refused = new(json!({ "project_id": project_id, "title": "evil\u{202e}exe" })).await;
    assert_control_character(refused, "U+202E", "POST /tasks bidi override");
    let refused = new(json!({ "project_id": project_id, "title": "t", "notes_md": "\u{7}" })).await;
    assert_control_character(refused, "U+0007", "POST /tasks notes");
    let (status, task) =
        new(json!({ "project_id": project_id, "title": "t", "notes_md": "a\n\tb\r\nc" })).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["notes_md"], "a\n\tb\nc");

    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());
    let patch = |body: Value| call(&app, "PATCH", &uri, Some(body));
    let refused = patch(json!({ "title": "x\u{1b}]0;pwned\u{7}" })).await;
    assert_control_character(refused, "U+001B", "PATCH /tasks title");
    let refused = patch(json!({ "notes_md": "x\u{1b}[31m" })).await;
    assert_control_character(refused, "U+001B", "PATCH /tasks notes");
    let (_, unchanged) = call(&app, "GET", &uri, None).await;
    assert_eq!(unchanged["title"], "t");
    assert_eq!(unchanged["notes_md"], "a\n\tb\nc");

    let uri = format!("/projects/{project_id}");
    let refused = call(&app, "PATCH", &uri, Some(json!({ "name": "a\u{1b}b" }))).await;
    assert_control_character(refused, "U+001B", "PATCH /projects name");

    let identity = json!({
        "key": "forgejo/xleon/evil",
        "name": "ev\u{1b}il",
        "kind": "git",
        "root": "/src/ev\u{1b}il",
        "machine": "laptop",
    });
    let refused = call(&app, "POST", "/projects/resolve", Some(identity)).await;
    assert_control_character(refused, "U+001B", "POST /projects/resolve");
    let (_, projects) = call(&app, "GET", "/projects", None).await;
    let names: Vec<&str> = projects
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["foo"]);
}

/// Sends `body` as is and expects a JSON `invalid` error back.
async fn assert_invalid(
    app: &Router,
    method: &str,
    uri: &str,
    content_type: Option<&str>,
    body: &str,
) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(CLIENT_HEADER, "test");
    if let Some(content_type) = content_type {
        req = req.header(header::CONTENT_TYPE, content_type);
    }
    let req = req.body(Body::from(body.to_string())).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{method} {uri}");
    assert_eq!(res.headers()[header::CONTENT_TYPE], "application/json");
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let error: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(error["code"], "invalid", "{method} {uri}");
    assert!(error["error"].is_string());
}

#[tokio::test]
async fn unknown_routes_and_wrong_methods_are_json_errors() {
    async fn assert_error(app: &Router, method: &str, uri: &str, status: StatusCode, code: &str) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), status, "{method} {uri}");
        assert_eq!(res.headers()[header::CONTENT_TYPE], "application/json");
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let error: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(error["code"], code, "{method} {uri}");
        assert!(error["error"].is_string());
    }

    let (open, locked) = (app(None), app(Some("secret")));
    let not_found = StatusCode::NOT_FOUND;
    let not_allowed = StatusCode::METHOD_NOT_ALLOWED;
    assert_error(&open, "GET", "/nope", not_found, "not_found").await;
    assert_error(
        &open,
        "DELETE",
        "/health",
        not_allowed,
        "method_not_allowed",
    )
    .await;
    assert_error(&open, "PUT", "/tasks", not_allowed, "method_not_allowed").await;
    assert_error(&open, "GET", "/shutdown", not_allowed, "method_not_allowed").await;

    // The token layer only wraps matching routes, so these answer without a token too.
    assert_error(&locked, "GET", "/nope", not_found, "not_found").await;
    assert_error(&locked, "PUT", "/tasks", not_allowed, "method_not_allowed").await;
}

#[tokio::test]
async fn malformed_requests_are_json_errors() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "Write docs", None).await;
    let complete = format!("/tasks/{}/complete", task["id"].as_str().unwrap());
    let json = Some("application/json");

    assert_invalid(&app, "GET", "/tasks?status=bogus", None, "").await;
    assert_invalid(&app, "GET", "/tasks/count?limit=abc", None, "").await;
    assert_invalid(&app, "GET", "/search", None, "").await;
    assert_invalid(&app, "POST", "/tasks", json, r#"{"title":"#).await;
    let body = json!({ "project_id": project_id, "title": "No content type" }).to_string();
    assert_invalid(&app, "POST", "/tasks", None, &body).await;
    let link = r#"{"machine":"laptop","path":"/src/foo"}"#;
    assert_invalid(&app, "POST", "/projects/not-a-uuid/paths", json, link).await;
    assert_invalid(&app, "POST", &complete, json, "{").await;

    // Without a body, completing still works.
    let (status, _) = call(&app, "POST", &complete, None).await;
    assert_eq!(status, StatusCode::OK);
}

fn dir_identity(root: &str) -> Value {
    json!({
        "key": root,
        "name": root.rsplit('/').next().unwrap(),
        "kind": "dir",
        "root": root,
        "machine": "laptop",
    })
}

#[tokio::test]
async fn plain_directories_need_init_and_can_nest() {
    let app = app(None);

    let (status, err) = call(
        &app,
        "POST",
        "/projects/resolve",
        Some(dir_identity("/docs/notes")),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "no_project");

    let (status, init) = call(
        &app,
        "POST",
        "/projects/init",
        Some(dir_identity("/docs/notes")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id = init["project"]["id"].clone();

    let (_, sub) = call(
        &app,
        "POST",
        "/projects/resolve",
        Some(dir_identity("/docs/notes/2026")),
    )
    .await;
    assert_eq!(sub["id"], id);

    let (status, inner) = call(
        &app,
        "POST",
        "/projects/init",
        Some(dir_identity("/docs/notes/2026")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(inner["project"]["id"], id);
    assert_eq!(inner["parent"]["id"], id);

    let (_, outer) = call(&app, "POST", "/projects/init", Some(dir_identity("/docs"))).await;
    assert_eq!(
        outer["nested_paths"],
        json!(["/docs/notes", "/docs/notes/2026"])
    );
    assert_eq!(outer["parent"], json!(null));
}

#[tokio::test]
async fn init_with_an_existing_key_conflicts_and_link_path_refuses_taken_paths() {
    let app = app(None);
    let (_, notes) = call(
        &app,
        "POST",
        "/projects/init",
        Some(dir_identity("/docs/notes")),
    )
    .await;

    // Same key from another machine: the project exists, it just has no path there.
    let mut other_machine = dir_identity("/docs/notes");
    other_machine["machine"] = json!("desktop");
    let (status, err) = call(&app, "POST", "/projects/init", Some(other_machine)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "project_exists");

    let (_, journal) = call(
        &app,
        "POST",
        "/projects/init",
        Some(dir_identity("/docs/journal")),
    )
    .await;
    let uri = format!(
        "/projects/{}/paths",
        journal["project"]["id"].as_str().unwrap()
    );
    let taken = json!({ "machine": "laptop", "path": "/docs/notes" });
    let (status, err) = call(&app, "POST", &uri, Some(taken)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "path_taken");

    // Its own path again is fine, and the other project keeps its path.
    let own = json!({ "machine": "laptop", "path": "/docs/journal" });
    let (status, _) = call(&app, "POST", &uri, Some(own)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, resolved) = call(
        &app,
        "POST",
        "/projects/resolve",
        Some(dir_identity("/docs/notes")),
    )
    .await;
    assert_eq!(resolved["id"], notes["project"]["id"]);
}

#[tokio::test]
async fn search_finds_tasks() {
    let app = app(None);
    let project_id = project(&app).await;
    add(&app, &project_id, "Revisar migración", None).await;

    let (_, found) = call(&app, "GET", "/search?q=migracion", None).await;
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert!(
        found[0]["short_id"].is_string(),
        "the task's fields stay at the top"
    );
    assert_eq!(found[0]["snippet"], Value::Null);
}

#[tokio::test]
async fn search_answers_long_and_nul_queries() {
    let app = app(None);
    let project_id = project(&app).await;
    add(&app, &project_id, "Target", None).await;

    for query in ["a".repeat(60_000), "%00".to_owned()] {
        let (status, found) = call(&app, "GET", &format!("/search?q={query}"), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(found, json!([]));
    }
}

#[tokio::test]
async fn search_finds_a_task_by_its_short_id() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "Target", None).await;
    add(&app, &project_id, "Other", None).await;

    let short_id = task["short_id"].as_str().unwrap();
    let (_, found) = call(&app, "GET", &format!("/search?q={short_id}"), None).await;
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["id"], task["id"]);
}

#[tokio::test]
async fn search_returns_a_snippet_of_matching_notes() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "Deploy", None).await;
    let id = task["id"].as_str().unwrap();
    call(
        &app,
        "PATCH",
        &format!("/tasks/{id}"),
        Some(json!({ "notes_md": "Push the docker image" })),
    )
    .await;

    let (_, found) = call(&app, "GET", "/search?q=docker", None).await;
    assert_eq!(found[0]["title"], "Deploy");
    assert_eq!(found[0]["snippet"], "Push the **docker** image");
}

#[tokio::test]
async fn search_takes_the_task_filter() {
    let app = app(None);
    let project_id = project(&app).await;
    let done = add(&app, &project_id, "Done docker task", None).await;
    let done_id = done["id"].as_str().unwrap();
    call(&app, "POST", &format!("/tasks/{done_id}/complete"), None).await;
    let (_, other) = call(
        &app,
        "POST",
        "/projects/resolve",
        Some(json!({
            "key": "forgejo/xleon/bar",
            "name": "bar",
            "kind": "git",
            "root": "/src/bar",
            "machine": "laptop",
        })),
    )
    .await;
    add(
        &app,
        other["id"].as_str().unwrap(),
        "Open docker task",
        None,
    )
    .await;

    let titles = |found: Value| {
        found
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["title"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    let (_, found) = call(&app, "GET", "/search?q=docker", None).await;
    assert_eq!(titles(found), ["Open docker task"]);
    let (_, found) = call(&app, "GET", "/search?q=docker&status=all", None).await;
    assert_eq!(titles(found).len(), 2);
    let uri = format!("/search?q=docker&status=all&project_id={project_id}");
    let (_, found) = call(&app, "GET", &uri, None).await;
    assert_eq!(titles(found), ["Done docker task"]);
}

#[tokio::test]
async fn events_stream_task_changes() {
    let app = app(None);
    let project_id = project(&app).await;

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let mut body = res.into_body();

    add(&app, &project_id, "live", None).await;

    let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
        .await
        .expect("an event within 2s")
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.starts_with("event: task_created\n"), "{text}");
    let data = text
        .lines()
        .find_map(|line| line.strip_prefix("data: "))
        .expect("a data line");
    let event: nudod::Event = serde_json::from_str(data).unwrap();
    assert_eq!(event.name(), "task_created");
    assert!(text.contains(r#""title":"live""#), "{text}");
}

#[tokio::test]
async fn an_event_carries_its_cursor_as_the_sse_id_and_in_its_data() {
    let app = app(None);
    let project_id = project(&app).await;
    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = res.into_body();

    let first = add(&app, &project_id, "first", None).await;
    let second = add(&app, &project_id, "second", None).await;

    let mut cursors = Vec::new();
    for title in ["first", "second"] {
        let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
            .await
            .expect("an event within 2s")
            .unwrap()
            .unwrap();
        let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
        let id = text
            .lines()
            .find_map(|line| line.strip_prefix("id: "))
            .unwrap_or_else(|| panic!("an id line in {text}"));
        let data = text
            .lines()
            .find_map(|line| line.strip_prefix("data: "))
            .expect("a data line");
        let envelope: nudod::EventEnvelope = serde_json::from_str(data).unwrap();
        assert!(text.contains(&format!(r#""title":"{title}""#)), "{text}");
        assert_eq!(envelope.cursor.as_deref(), Some(id), "{text}");
        cursors.push(id.parse::<nudo_core::store::Cursor>().unwrap());
    }
    assert_eq!(cursors[1].seq, cursors[0].seq + 1);
    assert_ne!(first["id"], second["id"]);
}

#[tokio::test]
async fn deleting_a_project_removes_it_and_tells_subscribers() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "goes with it", None).await;

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = res.into_body();

    let uri = format!("/projects/{project_id}");
    let (status, _) = call(&app, "DELETE", &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
        .await
        .expect("an event within 2s")
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.starts_with("event: project_deleted\n"), "{text}");
    assert!(text.contains(&project_id), "{text}");

    let (_, projects) = call(&app, "GET", "/projects", None).await;
    assert_eq!(projects, json!([]));
    let task_uri = format!("/tasks/{}", task["id"].as_str().unwrap());
    let (status, _) = call(&app, "GET", &task_uri, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, err) = call(&app, "DELETE", &uri, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
}

#[tokio::test]
async fn restoring_a_task_brings_it_back_and_tells_subscribers() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "back again", None).await;
    let id = task["id"].as_str().unwrap();
    let uri = format!("/tasks/{id}");
    let (status, _) = call(&app, "DELETE", &uri, None).await;
    assert!(status.is_success());
    let (status, _) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = res.into_body();

    let (status, restored) = call(&app, "POST", &format!("{uri}/restore"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(restored["id"], task["id"]);
    assert!(restored["deleted_at"].is_null());
    let (status, _) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK);

    let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
        .await
        .expect("an event within 2s")
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.starts_with("event: task_created\n"), "{text}");
    assert!(text.contains(r#""title":"back again""#), "{text}");
}

#[tokio::test]
async fn restoring_needs_a_deleted_task_and_a_full_id() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "alive", None).await;
    let id = task["id"].as_str().unwrap();

    let (status, err) = call(&app, "POST", &format!("/tasks/{id}/restore"), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(err["error"].is_string());

    let unknown = "00000000-0000-4000-8000-000000000000";
    let (status, _) = call(&app, "POST", &format!("/tasks/{unknown}/restore"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let short = &id[..8];
    let (status, _) = call(&app, "POST", &format!("/tasks/{short}/restore"), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn the_inbox_cannot_be_deleted() {
    let app = app(None);
    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let uri = format!("/projects/{}", inbox["id"].as_str().unwrap());

    let (status, err) = call(&app, "DELETE", &uri, None).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
}

#[tokio::test]
async fn resolve_cannot_turn_the_inbox_into_a_repo() {
    let app = app(None);
    call(&app, "GET", "/projects/inbox", None).await;

    let (status, err) = call(
        &app,
        "POST",
        "/projects/resolve",
        Some(json!({
            "key": "inbox",
            "name": "inbox",
            "kind": "git",
            "root": "/src/inbox",
            "machine": "laptop",
        })),
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
}

#[tokio::test]
async fn creating_a_project_answers_201_and_200_when_repeated() {
    let app = app(None);
    let id = uuid::Uuid::now_v7().to_string();
    let body = json!({ "id": id, "name": "Groceries" });

    let (status, created) = call(&app, "POST", "/projects", Some(body.clone())).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["id"], id);
    assert_eq!(created["name"], "Groceries");
    assert_eq!(created["kind"], "dir");
    assert_eq!(created["role"], "owner");

    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let inbox = inbox["id"].as_str().unwrap().to_string();
    let mut events = EventReader::open(&app).await;
    let (status, again) = call(&app, "POST", "/projects", Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(again, created);
    let seen = events.until_sentinel(&app, &inbox).await;
    assert_eq!(seen.len(), 0, "{seen:?}");

    let not_v7 = json!({ "id": "9f1c2b3a-4d5e-4f60-8a7b-1c2d3e4f5a6b", "name": "x" });
    let (status, err) = call(&app, "POST", "/projects", Some(not_v7)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
    assert_eq!(err["reason"], "invalid_id");

    let blank = json!({ "id": uuid::Uuid::now_v7(), "name": " " });
    let (status, err) = call(&app, "POST", "/projects", Some(blank)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
}

#[tokio::test]
async fn renaming_a_project_returns_it_and_tells_subscribers() {
    let app = app(None);
    let project_id = project(&app).await;

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = res.into_body();

    let uri = format!("/projects/{project_id}");
    let (status, renamed) = call(&app, "PATCH", &uri, Some(json!({"name": "New name"}))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renamed["name"], "New name");

    let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
        .await
        .expect("an event within 2s")
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.starts_with("event: project_updated\n"), "{text}");
    assert!(text.contains("New name"), "{text}");

    let (status, err) = call(&app, "PATCH", &uri, Some(json!({"name": "  "}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");

    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let uri = format!("/projects/{}", inbox["id"].as_str().unwrap());
    let (status, err) = call(&app, "PATCH", &uri, Some(json!({"name": "x"}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");

    let uri = format!("/projects/{}", uuid::Uuid::now_v7());
    let (status, err) = call(&app, "PATCH", &uri, Some(json!({"name": "x"}))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
}

#[tokio::test]
async fn deleting_a_project_needs_the_token() {
    let app = app(Some("secret"));
    let uri = format!("/projects/{}", uuid::Uuid::now_v7());
    let (status, _) = call(&app, "DELETE", &uri, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn link_path_emits_project_updated() {
    let app = app(None);
    let project_id = project(&app).await;

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let mut body = res.into_body();

    let (status, _) = call(
        &app,
        "POST",
        &format!("/projects/{project_id}/paths"),
        Some(json!({ "machine": "laptop", "path": "/moved/here" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
        .await
        .expect("an event within 2s")
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.starts_with("event: project_updated\n"), "{text}");
    assert!(text.contains(&project_id), "{text}");
}

#[tokio::test]
async fn link_path_adds_an_alias() {
    let app = app(None);
    let project_id = project(&app).await;
    let link = json!({ "machine": "laptop", "path": "/moved/foo" });

    let uri = format!("/projects/{project_id}/paths");
    let (status, body) = call(&app, "POST", &uri, Some(link.clone())).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, Value::Null);

    // A directory below the alias resolves to the same project.
    let identity = dir_identity("/moved/foo/sub");
    let (status, resolved) = call(&app, "POST", "/projects/resolve", Some(identity)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(resolved["id"], project_id.as_str());

    let unknown = format!("/projects/{}/paths", uuid::Uuid::now_v7());
    let (status, err) = call(&app, "POST", &unknown, Some(link)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
}

#[tokio::test]
async fn a_project_gives_its_completions_in_utc_quarter_hours() {
    let app = app(None);
    let id = project(&app).await;
    let uri = format!("/projects/{id}/completions");
    let (status, body) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "slots": [] }));

    let task = add(&app, &id, "done", None).await;
    let short = task["short_id"].as_str().unwrap();
    call(&app, "POST", &format!("/tasks/{short}/complete"), None).await;
    let (_, body) = call(&app, "GET", &uri, None).await;
    let slots = body["slots"].as_array().unwrap();
    assert_eq!(slots.len(), 1);
    assert_eq!(slots[0]["count"], 1);
    assert!(slots[0]["start"].as_str().unwrap().ends_with(":00Z"));

    let (_, body) = call(
        &app,
        "GET",
        &format!("{uri}?since=2999-01-01T00:00:00Z"),
        None,
    )
    .await;
    assert_eq!(body, json!({ "slots": [] }));
    assert_invalid(&app, "GET", &format!("{uri}?since=soon"), None, "").await;

    let unknown = format!("/projects/{}/completions", uuid::Uuid::now_v7());
    let (status, err) = call(&app, "GET", &unknown, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
}

#[tokio::test]
async fn every_projects_completions_come_together() {
    let app = app(None);
    let uri = "/completions";
    let (status, body) = call(&app, "GET", uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "slots": [] }));

    for _ in 0..2 {
        let id = project(&app).await;
        let task = add(&app, &id, "done", None).await;
        let short = task["short_id"].as_str().unwrap();
        call(&app, "POST", &format!("/tasks/{short}/complete"), None).await;
    }
    let (_, body) = call(&app, "GET", uri, None).await;
    let total: u64 = body["slots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["count"].as_u64().unwrap())
        .sum();
    assert_eq!(total, 2);

    let (_, body) = call(
        &app,
        "GET",
        &format!("{uri}?since=2999-01-01T00:00:00Z"),
        None,
    )
    .await;
    assert_eq!(body, json!({ "slots": [] }));
    assert_invalid(&app, "GET", &format!("{uri}?since=soon"), None, "").await;
}

#[tokio::test]
async fn rekeying_a_project_follows_its_new_remote_and_keeps_the_old_one() {
    let app = app(None);
    let id = project(&app).await;
    let rekey = |key: &str, root: &str| {
        json!({
            "key": key,
            "name": "foo",
            "kind": "git",
            "root": root,
            "machine": "laptop",
        })
    };
    let uri = format!("/projects/{id}/rekey");

    let mut body = rekey("github.com/xleon/bar", "/src/bar");
    body["from"] = json!("/src/foo");
    let (status, project) = call(&app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{project}");
    assert_eq!(project["key"], "github.com/xleon/bar");
    assert_eq!(project["name"], "bar");

    for identity in [
        rekey("github.com/xleon/bar", "/other/bar"),
        rekey("forgejo/xleon/foo", "/other/foo"),
    ] {
        let (status, resolved) = call(&app, "POST", "/projects/resolve", Some(identity)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(resolved["id"], id.as_str());
    }

    // Another project has this key now.
    let (status, other) = call(
        &app,
        "POST",
        "/projects/resolve",
        Some(rekey("github.com/xleon/third", "/src/third")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let taken = rekey("github.com/xleon/third", "/src/bar");
    let (status, err) = call(&app, "POST", &uri, Some(taken)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "project_exists");
    let _ = other;

    let unknown = format!("/projects/{}/rekey", uuid::Uuid::now_v7());
    let (status, err) = call(&app, "POST", &unknown, Some(rekey("x/y/z", "/z"))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
}

#[tokio::test]
async fn moving_a_project_replaces_its_path_and_notifies() {
    let app = app(None);
    let (_, project) = call(
        &app,
        "POST",
        "/projects/init",
        Some(dir_identity("/docs/notes")),
    )
    .await;
    let id = project["project"]["id"].as_str().unwrap().to_string();

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut events = res.into_body();

    let uri = format!("/projects/{id}/move");
    let body = json!({ "machine": "laptop", "from": "/docs/notes", "to": "/areas/journal" });
    let (status, moved) = call(&app, "POST", &uri, Some(body.clone())).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(moved["id"], id.as_str());
    assert_eq!(moved["key"], "/areas/journal");
    assert_eq!(moved["name"], "journal");

    let frame = tokio::time::timeout(Duration::from_secs(2), events.frame())
        .await
        .expect("an event within 2s")
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.starts_with("event: project_updated\n"), "{text}");

    // The old path is gone, so repeating the move finds nothing.
    let (status, err) = call(&app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");

    let (status, paths) = call(&app, "GET", "/projects/paths?machine=laptop", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        paths,
        json!([{ "project_id": id, "path": "/areas/journal" }])
    );
    let (_, paths) = call(&app, "GET", "/projects/paths?machine=other", None).await;
    assert_eq!(paths, json!([]));
    let (status, err) = call(&app, "GET", "/projects/paths", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
}

#[tokio::test]
async fn moving_a_project_onto_a_taken_path_is_a_conflict() {
    let app = app(None);
    let (_, notes) = call(
        &app,
        "POST",
        "/projects/init",
        Some(dir_identity("/docs/notes")),
    )
    .await;
    call(
        &app,
        "POST",
        "/projects/init",
        Some(dir_identity("/docs/other")),
    )
    .await;

    let uri = format!(
        "/projects/{}/move",
        notes["project"]["id"].as_str().unwrap()
    );
    let body = json!({ "machine": "laptop", "from": "/docs/notes", "to": "/docs/other" });
    let (status, err) = call(&app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "path_taken");

    let repo = json!({
        "key": "/src/foo", "name": "foo", "kind": "git", "root": "/src/foo", "machine": "laptop",
    });
    call(&app, "POST", "/projects/resolve", Some(repo)).await;
    let body = json!({ "machine": "laptop", "from": "/docs/notes", "to": "/src/foo/notes" });
    let (status, err) = call(&app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "nested_project");
    let (status, err) = call(
        &app,
        "POST",
        "/projects/init",
        Some(dir_identity("/src/foo/docs")),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "nested_project");

    let body = json!({ "machine": "laptop", "from": "/docs/notes", "to": "/docs/other/sub" });
    let (status, _) = call(&app, "POST", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn resolve_can_refuse_to_create_a_repo_project() {
    let app = app(None);
    let identity = json!({
        "key": "/src/foo", "name": "foo", "kind": "git", "root": "/src/foo", "machine": "laptop",
    });
    let mut no_create = identity.clone();
    no_create["create"] = json!(false);

    let (status, err) = call(&app, "POST", "/projects/resolve", Some(no_create.clone())).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "no_project");

    let (status, created) = call(&app, "POST", "/projects/resolve", Some(identity)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, found) = call(&app, "POST", "/projects/resolve", Some(no_create)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found["id"], created["id"]);
}

#[tokio::test]
async fn shutdown_ends_open_event_streams() {
    let state = AppState::new(Store::open_in_memory().unwrap(), None);
    let app = serve(state.clone());

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = res.into_body();

    let (status, _) = call(&app, "POST", "/shutdown", None).await;
    assert_eq!(status, StatusCode::ACCEPTED);

    // The stream finishes instead of staying open forever.
    let end = tokio::time::timeout(Duration::from_secs(2), async {
        while let Some(frame) = body.frame().await {
            frame.unwrap();
        }
    })
    .await;
    assert!(end.is_ok(), "the event stream did not end");
    tokio::time::timeout(Duration::from_secs(1), state.shutdown_requested())
        .await
        .expect("shutdown was requested");
}

/// A `POST /shutdown` from `nudo`, as `nudod` serves it, with the peer address attached.
fn shutdown_from(peer: &str) -> Request<Body> {
    let mut req = Request::post("/shutdown")
        .header(CLIENT_HEADER, "test")
        .body(Body::empty())
        .unwrap();
    let peer: SocketAddr = peer.parse().unwrap();
    req.extensions_mut().insert(ConnectInfo(peer));
    req
}

#[tokio::test]
async fn shutdown_is_refused_from_another_machine() {
    let state = AppState::new(Store::open_in_memory().unwrap(), None);
    let app = serve(state.clone());

    let res = app
        .clone()
        .oneshot(shutdown_from("192.0.2.1:4000"))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let err: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(err["code"], "forbidden");
    let requested =
        tokio::time::timeout(Duration::from_millis(100), state.shutdown_requested()).await;
    assert!(requested.is_err(), "shutdown was requested");

    let res = app
        .clone()
        .oneshot(shutdown_from("127.0.0.1:4000"))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::ACCEPTED);
    tokio::time::timeout(Duration::from_secs(1), state.shutdown_requested())
        .await
        .expect("shutdown was requested");
}

fn backed_up_app(dir: &std::path::Path, delay_ms: u64) -> (AppState, Router) {
    let state =
        AppState::new(Store::open_in_memory().unwrap(), None).with_backups(nudod::BackupSettings {
            dir: dir.to_path_buf(),
            keep: 10,
            days: 30,
            delay: Duration::from_millis(delay_ms),
        });
    let app = serve(state.clone());
    (state, app)
}

/// Polls `condition` every 10 ms until it holds; panics with `what` after `timeout`.
async fn wait_until(what: &str, timeout: Duration, mut condition: impl FnMut() -> bool) {
    let deadline = tokio::time::Instant::now() + timeout;
    while !condition() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "timed out waiting for {what}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn backup_on_demand_and_status() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (_, app) = backed_up_app(tmp.path(), 60_000);

    let (_, status) = call(&app, "GET", "/backup", None).await;
    assert_eq!(status["enabled"], true);
    assert_eq!(status["count"], 0);

    let project_id = project(&app).await;
    add(&app, &project_id, "something", None).await;
    let (_, status) = call(&app, "GET", "/backup", None).await;
    assert_eq!(status["pending"], true);

    let (code, snapshot) = call(&app, "POST", "/backup", None).await;
    assert_eq!(code, StatusCode::OK);
    assert!(std::path::Path::new(snapshot["path"].as_str().unwrap()).exists());

    let (_, status) = call(&app, "GET", "/backup", None).await;
    assert_eq!(status["count"], 1);
    assert_eq!(status["pending"], false);
    assert_eq!(status["latest"]["path"], snapshot["path"]);
}

#[tokio::test]
async fn resolve_does_not_make_backups_pending() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (_, app) = backed_up_app(tmp.path(), 60_000);

    project(&app).await;
    project(&app).await;
    let (code, _) = call(&app, "POST", "/backup", None).await;
    assert_eq!(code, StatusCode::OK);

    project(&app).await;
    let (_, status) = call(&app, "GET", "/backup", None).await;
    assert_eq!(status["pending"], false);
}

#[tokio::test]
async fn backup_disabled() {
    let app = app(None);
    let (_, status) = call(&app, "GET", "/backup", None).await;
    assert_eq!(status["enabled"], false);
    let (code, body) = call(&app, "POST", "/backup", None).await;
    assert_eq!(code, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "invalid");
    assert_eq!(body["error"], "backups are disabled");
}

#[tokio::test]
async fn a_failed_backup_reports_no_server_path() {
    let tmp = tempfile::TempDir::new().unwrap();
    let file = tmp.path().join("not-a-dir");
    std::fs::write(&file, "").unwrap();
    let (_, app) = backed_up_app(&file, 60_000);

    let (code, body) = call(&app, "POST", "/backup", None).await;
    assert_eq!(code, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["code"], "backup_failed");
    let message = body["error"].as_str().unwrap();
    assert_eq!(message, "the snapshot failed; see the server log");
    assert!(!message.contains(tmp.path().to_str().unwrap()), "{message}");

    let (_, status) = call(&app, "GET", "/backup", None).await;
    assert_eq!(status["last_error"], message);
}

#[tokio::test]
async fn backup_status_reports_a_rebuilt_search_index() {
    let tmp = tempfile::TempDir::new().unwrap();
    let db = tmp.path().join("nudo.db");
    let state =
        AppState::new(Store::open(&db).unwrap(), None).with_backups(nudod::BackupSettings {
            dir: tmp.path().join("backups"),
            keep: 10,
            days: 30,
            delay: Duration::from_secs(60),
        });
    let app = serve(state);
    let project_id = project(&app).await;
    add(&app, &project_id, "Deploy", None).await;

    let (code, _) = call(&app, "POST", "/backup", None).await;
    assert_eq!(code, StatusCode::OK);
    let (_, status) = call(&app, "GET", "/backup", None).await;
    assert_eq!(status["search_index_rebuilt_at"], Value::Null);

    // Renumbering rowids skips the triggers, which desyncs the index.
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.execute("UPDATE tasks SET rowid = rowid + 100", [])
        .unwrap();
    drop(conn);
    let (code, snapshot) = call(&app, "POST", "/backup", None).await;
    assert_eq!(code, StatusCode::OK);
    let (_, status) = call(&app, "GET", "/backup", None).await;
    assert_eq!(status["search_index_rebuilt_at"], snapshot["taken_at"]);
    assert_eq!(status["last_error"], Value::Null);
    assert_eq!(
        status["pending"], false,
        "the rebuild needs no other backup"
    );

    let (_, found) = call(&app, "GET", "/search?q=deploy", None).await;
    assert_eq!(found[0]["title"], "Deploy");
}

#[tokio::test]
async fn an_internal_error_hides_the_database_text() {
    let tmp = tempfile::TempDir::new().unwrap();
    let db = tmp.path().join("nudo.db");
    let app = serve(AppState::new(Store::open(&db).unwrap(), None));
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "discuss", None).await;

    // A missing table makes the next comment fail inside SQLite.
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.execute("DROP TABLE comments", []).unwrap();
    drop(conn);
    let uri = format!("/tasks/{}/comments", task["id"].as_str().unwrap());
    let (status, err) = call(&app, "POST", &uri, Some(json!({ "body_md": "hi" }))).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(err["code"], "internal");
    assert_eq!(err["error"], "internal server error; see the server log");
    assert!(!err.to_string().contains("no such table"), "{err}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn events_follow_the_commit_order() {
    const RENAMES: usize = 200;
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "start", None).await;
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());
    let mut events = EventReader::open(&app).await;

    // Concurrent renames: they must be announced in the order they were written, so
    // `updated_at` never goes back and the last event has the stored title.
    let renames: Vec<_> = (0..RENAMES)
        .map(|i| {
            let (app, uri) = (app.clone(), uri.clone());
            tokio::spawn(async move {
                let patch = json!({ "title": format!("title {i}") });
                let (status, _) = call(&app, "PATCH", &uri, Some(patch)).await;
                assert_eq!(status, StatusCode::OK);
            })
        })
        .collect();
    for rename in renames {
        rename.await.unwrap();
    }

    let mut last = Value::Null;
    let mut written_at = chrono::DateTime::<chrono::Utc>::MIN_UTC;
    for _ in 0..RENAMES {
        let (name, data) = events.next().await;
        assert_eq!(name, "task_updated");
        let updated_at = data["task"]["updated_at"].as_str().unwrap();
        let updated_at = chrono::DateTime::parse_from_rfc3339(updated_at)
            .unwrap()
            .to_utc();
        assert!(updated_at >= written_at, "{updated_at} after {written_at}");
        written_at = updated_at;
        last = data["task"]["title"].clone();
    }
    let (_, stored) = call(&app, "GET", &uri, None).await;
    assert_eq!(last, stored["title"]);
}

#[tokio::test]
async fn backups_follow_changes_and_shutdown() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (state, app) = backed_up_app(tmp.path(), 100);
    let count = || nudo_core::backup::list(tmp.path()).unwrap().len();
    let runner = tokio::spawn(state.clone().run_backups());

    // A first snapshot when the folder is empty.
    wait_until("the first snapshot", Duration::from_secs(5), || {
        count() == 1
    })
    .await;

    // Nothing changed: no new snapshots. A fixed sleep is fine for a negative check:
    // a slow machine can only make it miss a stray snapshot, never fail spuriously.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(count(), 1);

    // A change is saved once things are quiet for the delay.
    let project_id = project(&app).await;
    add(&app, &project_id, "first", None).await;
    wait_until(
        "the snapshot after a change",
        Duration::from_secs(5),
        || count() == 2,
    )
    .await;

    // A change right before shutdown is saved on the way out.
    add(&app, &project_id, "last", None).await;
    state.shutdown();
    tokio::time::timeout(Duration::from_secs(5), runner)
        .await
        .expect("the backup loop ends on shutdown")
        .unwrap();
    // The loop no longer takes the last snapshot: that is `finish_backups`, after every loop.
    assert_eq!(count(), 2);
    state.finish_backups(true).await;
    assert_eq!(count(), 3);
    let latest = &nudo_core::backup::list(tmp.path()).unwrap()[0];
    assert_eq!(nudo_core::backup::verify(&latest.path).unwrap(), 2);
}

const MARKER: &str = ".nudo-clean-shutdown";

/// Runs the backup loop of `state` until its first snapshot is settled, then stops it.
async fn start_and_stop(state: &AppState, dir: &std::path::Path) {
    let runner = tokio::spawn(state.clone().run_backups());
    // The folder may not exist until the first snapshot creates it.
    wait_until("the first snapshot", Duration::from_secs(5), || {
        nudo_core::backup::list(dir).map_or(0, |snapshots| snapshots.len()) == 1
    })
    .await;
    state.shutdown();
    tokio::time::timeout(Duration::from_secs(5), runner)
        .await
        .expect("the backup loop ends on shutdown")
        .unwrap();
}

#[tokio::test]
async fn a_clean_shutdown_leaves_nothing_pending_at_the_next_start() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (first, app) = backed_up_app(tmp.path(), 100);
    start_and_stop(&first, tmp.path()).await;
    let project_id = project(&app).await;
    add(&app, &project_id, "last", None).await;
    first.finish_backups(true).await;
    assert!(tmp.path().join(MARKER).exists());
    let count = nudo_core::backup::list(tmp.path()).unwrap().len();

    let (second, second_app) = backed_up_app(tmp.path(), 100);
    let runner = tokio::spawn(second.clone().run_backups());
    wait_until("the marker to go", Duration::from_secs(5), || {
        !tmp.path().join(MARKER).exists()
    })
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let (_, status) = call(&second_app, "GET", "/backup", None).await;
    let pending = status["pending"].as_bool().unwrap();
    assert!(!pending);
    assert_eq!(nudo_core::backup::list(tmp.path()).unwrap().len(), count);
    second.shutdown();
    runner.await.unwrap();
}

#[tokio::test]
async fn a_start_after_an_unclean_stop_backs_up() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (first, _) = backed_up_app(tmp.path(), 100);
    start_and_stop(&first, tmp.path()).await;
    assert!(!tmp.path().join(MARKER).exists());
    let count = || nudo_core::backup::list(tmp.path()).unwrap().len();
    let before = count();

    let (second, _) = backed_up_app(tmp.path(), 100);
    let runner = tokio::spawn(second.clone().run_backups());
    wait_until(
        "a backup after the unclean stop",
        Duration::from_secs(5),
        || count() == before + 1,
    )
    .await;
    second.shutdown();
    runner.await.unwrap();
}

#[tokio::test]
async fn a_drain_that_timed_out_leaves_no_clean_marker() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (state, app) = backed_up_app(tmp.path(), 100);
    start_and_stop(&state, tmp.path()).await;
    let project_id = project(&app).await;
    add(&app, &project_id, "last", None).await;
    let before = nudo_core::backup::list(tmp.path()).unwrap().len();
    state.finish_backups(false).await;
    assert_eq!(
        nudo_core::backup::list(tmp.path()).unwrap().len(),
        before + 1
    );
    assert!(!tmp.path().join(MARKER).exists());
}

#[tokio::test]
async fn a_failed_final_snapshot_leaves_no_clean_marker() {
    let tmp = tempfile::TempDir::new().unwrap();
    let dir = tmp.path().join("backups");
    let (state, app) = backed_up_app(&dir, 100);
    start_and_stop(&state, &dir).await;
    let project_id = project(&app).await;
    add(&app, &project_id, "last", None).await;
    // The folder is replaced by a file, so the snapshot fails whoever runs the test (a
    // read-only folder would not stop root).
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::write(&dir, b"not a folder").unwrap();
    state.finish_backups(true).await;
    assert!(dir.is_file());
    assert!(!dir.join(MARKER).exists());
    let (_, status) = call(&app, "GET", "/backup", None).await;
    assert!(status["last_error"].is_string(), "{status}");
    assert_eq!(status["pending"], true);
}

#[tokio::test]
async fn backups_wait_for_quiet_time() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (state, app) = backed_up_app(tmp.path(), 500);
    let count = || nudo_core::backup::list(tmp.path()).unwrap().len();
    tokio::spawn(state.clone().run_backups());

    wait_until("the first snapshot", Duration::from_secs(5), || {
        count() == 1
    })
    .await;

    // A burst of changes closer together than the delay: no snapshot until it ends.
    let project_id = project(&app).await;
    for title in ["one", "two", "three"] {
        add(&app, &project_id, title, None).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(count(), 1);

    // Then a single snapshot covers the whole burst.
    wait_until(
        "the snapshot after the burst",
        Duration::from_secs(5),
        || count() == 2,
    )
    .await;
    let latest = &nudo_core::backup::list(tmp.path()).unwrap()[0];
    assert_eq!(nudo_core::backup::verify(&latest.path).unwrap(), 3);
    state.shutdown();
}

#[tokio::test]
async fn backups_do_not_wait_forever_for_quiet_time() {
    let tmp = tempfile::TempDir::new().unwrap();
    // A delay of 200 ms caps the wait at 1.2 s.
    let (state, app) = backed_up_app(tmp.path(), 200);
    let count = || nudo_core::backup::list(tmp.path()).unwrap().len();
    tokio::spawn(state.clone().run_backups());

    wait_until("the first snapshot", Duration::from_secs(5), || {
        count() == 1
    })
    .await;

    // Writes keep arriving closer together than the delay: the cap still forces a snapshot.
    let project_id = project(&app).await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let mut writes = 0;
    while count() < 2 && tokio::time::Instant::now() < deadline {
        add(&app, &project_id, &format!("task {writes}"), None).await;
        writes += 1;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(count(), 2, "no snapshot while the writes went on");
    assert!(writes > 4, "the writes stopped too early: {writes}");
    state.shutdown();
}

#[tokio::test]
async fn backups_follow_writes_without_events() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (state, app) = backed_up_app(tmp.path(), 100);
    let count = || nudo_core::backup::list(tmp.path()).unwrap().len();
    tokio::spawn(state.clone().run_backups());

    wait_until("the first snapshot", Duration::from_secs(5), || {
        count() == 1
    })
    .await;

    // Resolving a new project writes to the store but emits no event.
    project(&app).await;
    wait_until(
        "the snapshot after the write",
        Duration::from_secs(5),
        || count() == 2,
    )
    .await;
    state.shutdown();
}

#[tokio::test]
async fn responses_are_gzipped_on_request_but_not_events() {
    let app = app(None);
    let project_id = project(&app).await;
    for i in 0..20 {
        add(&app, &project_id, &format!("task number {i}"), None).await;
    }
    let encoding = |uri: &'static str| {
        let app = app.clone();
        async move {
            let req = Request::get(uri)
                .header(header::ACCEPT_ENCODING, "gzip")
                .body(Body::empty())
                .unwrap();
            let res = app.oneshot(req).await.unwrap();
            res.headers()
                .get(header::CONTENT_ENCODING)
                .map(|v| v.to_str().unwrap().to_string())
        }
    };
    assert_eq!(encoding("/tasks").await.as_deref(), Some("gzip"));
    assert_eq!(encoding("/events").await, None);
}

#[tokio::test]
async fn completed_tasks_can_be_paged_and_counted() {
    let app = app(None);
    let project_id = project(&app).await;
    for title in ["first", "second", "third"] {
        let task = add(&app, &project_id, title, None).await;
        let id = task["id"].as_str().unwrap();
        call(&app, "POST", &format!("/tasks/{id}/complete"), None).await;
    }
    let (status, page) = call(&app, "GET", "/tasks?status=completed&limit=2", None).await;
    assert_eq!(status, StatusCode::OK);
    let titles: Vec<&str> = page
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["third", "second"]);

    let (status, count) = call(&app, "GET", "/tasks/count?status=completed", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(count["total"], 3);
    assert_eq!(count["by_project"][&project_id], 3);
}

#[tokio::test]
async fn patch_moves_a_task_to_another_project() {
    let app = app(None);
    let from = project(&app).await;
    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let task = add(&app, &from, "move me", None).await;
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());

    let body = json!({ "project_id": inbox["id"] });
    let (status, moved) = call(&app, "PATCH", &uri, Some(body)).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(moved["project_id"], inbox["id"]);
}

/// Adds a subtask of `parent` through the API.
async fn add_subtask(app: &Router, project_id: &str, parent: &Value, title: &str) -> Value {
    let body = json!({ "project_id": project_id, "parent_id": parent["id"], "title": title });
    let (status, task) = call(app, "POST", "/tasks", Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
    task
}

/// Sends `PATCH /tasks/{task}` with this `parent_id`.
async fn patch_parent(app: &Router, task: &Value, parent: Value) -> (StatusCode, Value) {
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());
    call(app, "PATCH", &uri, Some(json!({ "parent_id": parent }))).await
}

#[tokio::test]
async fn patch_changes_a_tasks_parent_and_announces_it() {
    let app = app(None);
    let project_id = project(&app).await;
    let a = add(&app, &project_id, "a", None).await;
    let b = add(&app, &project_id, "b", None).await;
    add_subtask(&app, &project_id, &b, "b1").await;
    let task = add(&app, &project_id, "task", None).await;

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = res.into_body();

    let (status, moved) = patch_parent(&app, &task, a["id"].clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(moved["parent_id"], a["id"]);
    assert_eq!(moved["id"], task["id"]);
    assert_eq!(moved["created_at"], task["created_at"]);
    let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
        .await
        .expect("an event within 2s")
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.starts_with("event: task_updated\n"), "{text}");
    assert!(text.contains(r#""title":"task""#), "{text}");

    // From one parent to another: it goes after the subtasks already there.
    let (status, moved) = patch_parent(&app, &task, b["id"].clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(moved["parent_id"], b["id"]);
    let uri = format!("/tasks?parent_id={}", b["id"].as_str().unwrap());
    let (_, under_b) = call(&app, "GET", &uri, None).await;
    let titles: Vec<&str> = under_b
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["b1", "task"]);

    let (status, top) = patch_parent(&app, &task, Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert!(top["parent_id"].is_null());
    assert_eq!(top["id"], task["id"]);

    // Without `parent_id`, a patch leaves the parent alone.
    let (_, child) = patch_parent(&app, &task, a["id"].clone()).await;
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());
    let (status, renamed) = call(&app, "PATCH", &uri, Some(json!({ "title": "renamed" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renamed["parent_id"], child["parent_id"]);
}

#[tokio::test]
async fn patch_refuses_a_parent_that_breaks_the_subtask_rules() {
    let app = app(None);
    let project_id = project(&app).await;
    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let inbox_id = inbox["id"].as_str().unwrap();
    let task = add(&app, &project_id, "task", None).await;
    let elsewhere = add(&app, inbox_id, "elsewhere", None).await;
    let gone = add(&app, &project_id, "gone", None).await;
    let gone_uri = format!("/tasks/{}", gone["id"].as_str().unwrap());
    call(&app, "DELETE", &gone_uri, None).await;

    let invalid = |(status, err): (StatusCode, Value), what: &str| {
        assert_eq!(status, StatusCode::BAD_REQUEST, "{what}: {err}");
        assert_eq!(err["code"], "invalid", "{what}: {err}");
        let message = err["error"].as_str().unwrap();
        assert!(message.contains(what), "{message}");
    };
    invalid(
        patch_parent(&app, &task, elsewhere["id"].clone()).await,
        "same project",
    );
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());

    let not_found = |(status, err): (StatusCode, Value)| {
        assert_eq!(status, StatusCode::NOT_FOUND, "{err}");
        assert_eq!(err["code"], "not_found", "{err}");
    };
    not_found(patch_parent(&app, &task, gone["id"].clone()).await);
    let unknown = json!("00000000-0000-4000-8000-000000000000");
    not_found(patch_parent(&app, &task, unknown).await);

    // A parent is a full id: a short one is not a task id.
    assert_invalid(
        &app,
        "PATCH",
        &uri,
        Some("application/json"),
        r#"{"parent_id": "abc123"}"#,
    )
    .await;

    let (_, unchanged) = call(&app, "GET", &uri, None).await;
    assert!(unchanged["parent_id"].is_null());
}

#[tokio::test]
async fn reorder_moves_a_task_next_to_a_sibling_and_announces_it() {
    let app = app(None);
    let project_id = project(&app).await;
    let a = add(&app, &project_id, "a", None).await;
    let b = add(&app, &project_id, "b", None).await;
    let c = add(&app, &project_id, "c", None).await;
    let (a, b, c) = (
        a["id"].as_str().unwrap(),
        b["id"].as_str().unwrap(),
        c["id"].as_str().unwrap(),
    );

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = res.into_body();

    let short = c;
    let (status, moved) = call(
        &app,
        "POST",
        &format!("/tasks/{short}/reorder"),
        Some(json!({ "before": a })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(moved["title"], "c");
    let (_, tasks) = call(&app, "GET", "/tasks", None).await;
    let titles: Vec<&str> = tasks
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["c", "a", "b"]);

    let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
        .await
        .expect("an event within 2s")
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.starts_with("event: task_updated\n"), "{text}");
    assert!(text.contains(r#""title":"c""#), "{text}");

    let (status, _) = call(
        &app,
        "POST",
        &format!("/tasks/{a}/reorder"),
        Some(json!({ "after": b })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn reorder_rejects_bad_requests() {
    let app = app(None);
    let project_id = project(&app).await;
    let a = add(&app, &project_id, "a", None).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let b = add(&app, &project_id, "b", None).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let uri = format!("/tasks/{a}/reorder");

    let (status, error) = call(&app, "POST", &uri, Some(json!({ "after": a }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "invalid");
    let missing = "00000000-0000-7000-8000-000000000000";
    let (status, _) = call(&app, "POST", &uri, Some(json!({ "after": missing }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(
        &app,
        "POST",
        &format!("/tasks/{missing}/reorder"),
        Some(json!({ "after": b })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_delay_holds_a_write_on_both_sides_of_the_handler() {
    let delay = Duration::from_secs(1);
    let state = AppState::new(Store::open_in_memory().unwrap(), None);
    let fast = serve(state.clone());
    let slow = serve(state.with_delay(delay));
    let project_id = project(&fast).await;

    let start = Instant::now();
    let write = tokio::spawn(async move { add(&slow, &project_id, "slow", None).await });
    loop {
        let (_, tasks) = call(&fast, "GET", "/tasks", None).await;
        if !tasks.as_array().unwrap().is_empty() {
            break;
        }
        assert!(start.elapsed() < delay, "the write never landed");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(start.elapsed() >= delay / 2);
    assert!(!write.is_finished(), "landed but already answered");

    write.await.unwrap();
    assert!(start.elapsed() >= delay);
}

#[tokio::test]
async fn the_delay_covers_errors_but_not_health() {
    let delay = Duration::from_millis(200);
    let state = AppState::new(Store::open_in_memory().unwrap(), None);
    let app = serve(state.with_delay(delay));
    let start = Instant::now();
    let (status, _) = call(&app, "GET", "/nowhere", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(start.elapsed() >= delay);

    let state = AppState::new(Store::open_in_memory().unwrap(), None);
    let app = serve(state.with_delay(Duration::from_secs(600)));
    let health = call(&app, "GET", "/health", None);
    let (status, _) = tokio::time::timeout(Duration::from_secs(5), health)
        .await
        .expect("/health waited for the delay");
    assert_eq!(status, StatusCode::OK);
}

/// The `/events` stream, read one event at a time. Frames are buffered and split at the
/// blank line that ends each event, so it does not matter how the body cuts them.
struct EventReader {
    body: Body,
    buf: String,
}

impl EventReader {
    async fn open(app: &Router) -> Self {
        let res = app
            .clone()
            .oneshot(Request::get("/events").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        Self {
            body: res.into_body(),
            buf: String::new(),
        }
    }

    /// The next event's name and data. Keep-alive comments are skipped.
    async fn next(&mut self) -> (String, Value) {
        loop {
            while let Some(end) = self.buf.find("\n\n") {
                let block: String = self.buf.drain(..end + 2).collect();
                let field = |prefix| block.lines().find_map(|l| l.strip_prefix(prefix));
                if let (Some(name), Some(data)) = (field("event: "), field("data: ")) {
                    return (name.to_string(), serde_json::from_str(data).unwrap());
                }
            }
            let frame = tokio::time::timeout(Duration::from_secs(2), self.body.frame())
                .await
                .expect("an event within 2s")
                .expect("the stream is still open")
                .unwrap();
            if let Ok(data) = frame.into_data() {
                self.buf.push_str(std::str::from_utf8(&data).unwrap());
            }
        }
    }

    /// Adds a task titled "sentinel" to `inbox` and returns the events that come before its
    /// `task_created`. Events arrive in the order they were sent, so these are all the
    /// events sent since the last call, without waiting for ones that may still come.
    async fn until_sentinel(&mut self, app: &Router, inbox: &str) -> Vec<(String, Value)> {
        add(app, inbox, "sentinel", None).await;
        let mut before = Vec::new();
        loop {
            let (name, data) = self.next().await;
            if name == "task_created" && data["task"]["title"] == "sentinel" {
                return before;
            }
            before.push((name, data));
        }
    }
}

/// The ID of the task or project an event is about.
fn event_subject(data: &Value) -> &Value {
    if data["task"].is_object() {
        &data["task"]["id"]
    } else if data["comment"].is_object() {
        &data["comment"]["id"]
    } else if data["project"].is_object() {
        &data["project"]["id"]
    } else {
        &data["id"]
    }
}

/// What the write routes work on, made before `/events` is opened.
struct WriteSetup {
    inbox: String,
    project: String,
    /// The full ID of a task in `project`; the routes address it by `short`.
    task: String,
    short: String,
    sibling: String,
    deleted: String,
    /// The short ID of a comment on `task`.
    comment: String,
    /// The short ID of a question on `task`, which is then in `needs-input`.
    question: String,
    /// The short ID of a link on `task`.
    link: String,
}

impl WriteSetup {
    async fn new(app: &Router) -> Self {
        let (_, inbox) = call(app, "GET", "/projects/inbox", None).await;
        let project = project(app).await;
        let id = |task: Value| task["id"].as_str().unwrap().to_string();
        let task = add(app, &project, "task", None).await;
        let short = task["short_id"].as_str().unwrap().to_string();
        let sibling = id(add(app, &project, "sibling", None).await);
        let deleted = id(add(app, &project, "deleted", None).await);
        let (status, _) = call(app, "DELETE", &format!("/tasks/{deleted}"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let body = json!({ "body_md": "a comment" });
        let comment_uri = format!("/tasks/{short}/comments");
        let (status, comment) = call(app, "POST", &comment_uri, Some(body)).await;
        assert_eq!(status, StatusCode::CREATED);
        let ask = json!({ "body_md": "which one?", "kind": "question" });
        let (status, question) = call(app, "POST", &comment_uri, Some(ask)).await;
        assert_eq!(status, StatusCode::CREATED);
        let link_uri = format!("/tasks/{short}/links");
        let item = json!({ "url": "https://github.com/acme/app/issues/1" });
        let (status, link) = call(app, "POST", &link_uri, Some(item)).await;
        assert_eq!(status, StatusCode::CREATED);
        Self {
            inbox: inbox["id"].as_str().unwrap().to_string(),
            project,
            task: id(task),
            short,
            sibling,
            deleted,
            comment: comment["short_id"].as_str().unwrap().to_string(),
            question: question["short_id"].as_str().unwrap().to_string(),
            link: link["id"].as_str().unwrap()[26..].to_string(),
        }
    }
}

/// Every route that writes and announces it. A new write route gets a variant here, so that
/// `every_write_route_emits_its_events` covers it.
#[derive(Clone, Copy, Debug)]
enum WriteRoute {
    CreateProject,
    InitProject,
    LinkPath,
    MoveProject,
    RekeyProject,
    RenameProject,
    SetStages,
    DeleteProject,
    AddTask,
    UpdateTask,
    CompleteTask,
    UncompleteTask,
    ReorderTask,
    RestoreTask,
    DeleteTask,
    AddComment,
    EditComment,
    DeleteComment,
    WithdrawComment,
    AddLink,
    DeleteLink,
}

impl WriteRoute {
    const ALL: [Self; 21] = [
        Self::CreateProject,
        Self::InitProject,
        Self::LinkPath,
        Self::MoveProject,
        Self::RekeyProject,
        Self::RenameProject,
        Self::SetStages,
        Self::DeleteProject,
        Self::AddTask,
        Self::UpdateTask,
        Self::CompleteTask,
        Self::UncompleteTask,
        Self::ReorderTask,
        Self::RestoreTask,
        Self::DeleteTask,
        Self::AddComment,
        Self::EditComment,
        Self::DeleteComment,
        Self::WithdrawComment,
        Self::AddLink,
        Self::DeleteLink,
    ];

    /// Sends the write, with `headers` too, and checks that it succeeds. Returns the event
    /// that should announce it and the ID that event should name.
    async fn send(
        self,
        app: &Router,
        setup: &WriteSetup,
        headers: &[(&str, &str)],
    ) -> Vec<(&'static str, Value)> {
        use WriteRoute::*;
        let project = |rest: &str| format!("/projects/{}{rest}", setup.project);
        let task = |rest: &str| format!("/tasks/{}{rest}", setup.short);
        let (method, uri, body) = match self {
            CreateProject => (
                "POST",
                "/projects".into(),
                Some(json!({ "id": uuid::Uuid::now_v7(), "name": "Groceries" })),
            ),
            InitProject => (
                "POST",
                "/projects/init".into(),
                Some(dir_identity("/notes")),
            ),
            LinkPath => (
                "POST",
                project("/paths"),
                Some(json!({ "machine": "laptop", "path": "/moved/foo" })),
            ),
            MoveProject => (
                "POST",
                project("/move"),
                Some(json!({ "machine": "laptop", "from": "/src/foo", "to": "/src/bar" })),
            ),
            RekeyProject => (
                "POST",
                project("/rekey"),
                Some(json!({
                    "key": "github.com/xleon/foo",
                    "name": "foo",
                    "kind": "git",
                    "root": "/src/bar",
                    "machine": "laptop",
                    "from": "/src/foo",
                })),
            ),
            RenameProject => ("PATCH", project(""), Some(json!({ "name": "renamed" }))),
            SetStages => (
                "PUT",
                project("/stages"),
                Some(json!({ "stages": factory() })),
            ),
            DeleteProject => ("DELETE", project(""), None),
            AddTask => (
                "POST",
                "/tasks".into(),
                Some(json!({ "project_id": setup.project, "title": "new" })),
            ),
            UpdateTask => ("PATCH", task(""), Some(json!({ "title": "edited" }))),
            CompleteTask => ("POST", task("/complete"), None),
            UncompleteTask => ("POST", task("/uncomplete"), None),
            ReorderTask => (
                "POST",
                task("/reorder"),
                Some(json!({ "before": setup.sibling })),
            ),
            RestoreTask => ("POST", format!("/tasks/{}/restore", setup.deleted), None),
            DeleteTask => ("DELETE", task(""), None),
            AddComment => (
                "POST",
                task("/comments"),
                Some(json!({ "body_md": "another" })),
            ),
            EditComment => (
                "PATCH",
                format!("/comments/{}", setup.comment),
                Some(json!({ "body_md": "edited" })),
            ),
            DeleteComment => ("DELETE", format!("/comments/{}", setup.comment), None),
            WithdrawComment => (
                "POST",
                format!("/comments/{}/withdraw", setup.question),
                None,
            ),
            AddLink => (
                "POST",
                task("/links"),
                Some(json!({ "url": "https://github.com/acme/app/pull/2" })),
            ),
            DeleteLink => ("DELETE", task(&format!("/links/{}", setup.link)), None),
        };
        let (status, response) = call_with(app, method, &uri, body, headers).await;
        assert!(status.is_success(), "{self:?}: {status} {response}");
        self.events(setup, &response)
    }

    /// The events that should announce the write that answered `response`.
    fn events(self, setup: &WriteSetup, response: &Value) -> Vec<(&'static str, Value)> {
        use WriteRoute::*;
        let one = |name, subject| vec![(name, subject)];
        match self {
            CreateProject => one("project_updated", response["id"].clone()),
            InitProject => one("project_updated", response["project"]["id"].clone()),
            LinkPath | MoveProject | RekeyProject | RenameProject | SetStages => {
                one("project_updated", json!(setup.project))
            }
            DeleteProject => one("project_deleted", json!(setup.project)),
            AddTask => one("task_created", response["id"].clone()),
            RestoreTask => one("task_created", json!(setup.deleted)),
            // Adding a comment announces the task and then the comment (ADR 0100).
            AddComment => vec![
                ("task_updated", json!(setup.task)),
                ("comment_added", response["id"].clone()),
            ],
            UpdateTask | CompleteTask | UncompleteTask | ReorderTask | EditComment
            | DeleteComment | WithdrawComment | AddLink | DeleteLink => {
                one("task_updated", json!(setup.task))
            }
            DeleteTask => one("task_deleted", json!(setup.task)),
        }
    }
}

#[tokio::test]
async fn every_write_route_emits_its_events() {
    for route in WriteRoute::ALL {
        let app = app(None);
        let setup = WriteSetup::new(&app).await;
        let mut events = EventReader::open(&app).await;

        let expected = route.send(&app, &setup, &[]).await;

        let seen = events.until_sentinel(&app, &setup.inbox).await;
        let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
        let want: Vec<&str> = expected.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, want, "{route:?}");
        for ((_, subject), (_, data)) in expected.iter().zip(&seen) {
            assert_eq!(event_subject(data), subject, "{route:?}");
            // Without the header, the event names no session.
            assert_eq!(data.get("session_id"), None, "{route:?}");
        }
    }
}

#[tokio::test]
async fn every_write_echoes_the_session_in_its_event() {
    for route in WriteRoute::ALL {
        let app = app(None);
        let setup = WriteSetup::new(&app).await;
        let mut events = EventReader::open(&app).await;
        let session = uuid::Uuid::now_v7();

        let header = session.to_string();
        let expected = route.send(&app, &setup, &[(SESSION_HEADER, &header)]).await;

        let seen = events.until_sentinel(&app, &setup.inbox).await;
        assert_eq!(seen.len(), expected.len(), "{route:?}: {seen:?}");
        for ((expected, subject), (name, data)) in expected.iter().zip(&seen) {
            assert_eq!(name, expected, "{route:?}");
            assert_eq!(event_subject(data), subject, "{route:?}");
            let envelope: nudod::EventEnvelope = serde_json::from_value(data.clone()).unwrap();
            assert_eq!(envelope.session_id, Some(session), "{route:?}");
            assert_eq!(envelope.event.name(), expected.to_owned(), "{route:?}");
        }
    }
}

#[tokio::test]
async fn a_malformed_session_header_is_ignored() {
    let app = app(None);
    let setup = WriteSetup::new(&app).await;
    let mut events = EventReader::open(&app).await;

    let junk = [
        "junk",
        "",
        "0190a8a0-0000-7000",
        "not-a-uuid-at-all-0000000000000000",
    ];
    for (n, value) in junk.into_iter().enumerate() {
        let body = json!({ "project_id": setup.project, "title": format!("task {n}") });
        let headers = [(SESSION_HEADER, value)];
        let (status, task) = call_with(&app, "POST", "/tasks", Some(body), &headers).await;
        assert_eq!(status, StatusCode::CREATED, "{value:?}: {task}");
    }

    let seen = events.until_sentinel(&app, &setup.inbox).await;
    assert_eq!(seen.len(), junk.len(), "{seen:?}");
    for (name, data) in seen {
        assert_eq!(name, "task_created");
        assert_eq!(data.get("session_id"), None, "{data}");
    }
}

#[tokio::test]
async fn a_failed_write_announces_nothing() {
    let app = app(None);
    let setup = WriteSetup::new(&app).await;
    // UUIDv7 IDs made back to back share their first characters, so this one is ambiguous.
    let prefix = &setup.sibling[..4];
    assert!(setup.task.starts_with(prefix), "{prefix} is not ambiguous");
    let unknown = uuid::Uuid::now_v7();
    let mut events = EventReader::open(&app).await;

    let failures = [
        (
            "PATCH",
            format!("/tasks/{unknown}"),
            Some(json!({ "title": "x" })),
            404,
        ),
        ("POST", format!("/tasks/{prefix}/complete"), None, 409),
        ("DELETE", format!("/tasks/{unknown}"), None, 404),
        ("POST", format!("/tasks/{}/restore", setup.task), None, 400),
        (
            "POST",
            "/tasks".into(),
            Some(json!({ "project_id": setup.project, "title": " " })),
            400,
        ),
        (
            "PATCH",
            format!("/projects/{}", setup.inbox),
            Some(json!({ "name": "x" })),
            400,
        ),
        ("DELETE", format!("/projects/{unknown}"), None, 404),
        (
            "POST",
            format!("/tasks/{}/comments", setup.task),
            Some(json!({ "body_md": " " })),
            400,
        ),
        (
            "PATCH",
            format!("/comments/{}", setup.comment),
            Some(json!({ "body_md": " " })),
            400,
        ),
        ("DELETE", format!("/comments/{unknown}"), None, 404),
    ];
    for (method, uri, body, status) in failures {
        let (got, _) = call(&app, method, &uri, body).await;
        assert_eq!(got.as_u16(), status, "{method} {uri}");
    }

    assert_eq!(events.until_sentinel(&app, &setup.inbox).await, []);
}

#[tokio::test]
async fn resolve_and_inbox_announce_nothing() {
    let app = app(None);
    let mut events = EventReader::open(&app).await;

    // The first request for the inbox creates it. Resolving a new repo creates its project,
    // and resolving it again from another path adds that path as an alias.
    let (status, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    assert_eq!(status, StatusCode::OK);
    let id = project(&app).await;
    let mut elsewhere = json!({
        "key": "forgejo/xleon/foo", "name": "foo", "kind": "git", "root": "/elsewhere/foo",
        "machine": "laptop",
    });
    let (status, aliased) = call(&app, "POST", "/projects/resolve", Some(elsewhere.clone())).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(aliased["id"], id.as_str());
    elsewhere["create"] = json!(false);
    let (status, _) = call(&app, "POST", "/projects/resolve", Some(elsewhere)).await;
    assert_eq!(status, StatusCode::OK);

    let inbox = inbox["id"].as_str().unwrap();
    assert_eq!(events.until_sentinel(&app, inbox).await, []);
}

#[tokio::test]
async fn labels_are_given_by_name_and_listed_per_project() {
    let app = app(None);
    let project_id = project(&app).await;

    let body = json!({ "project_id": project_id, "title": "t", "labels": ["type/bug", "UI"] });
    let (status, task) = call(&app, "POST", "/tasks", Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
    let labels = task["labels"].as_array().unwrap();
    assert_eq!(labels.len(), 2);
    assert_eq!(labels[0]["name"], "type/bug");
    assert_eq!(labels[0]["project_id"], project_id);
    assert_eq!(labels[0]["color"], "b60205");
    assert_eq!(labels[0]["description"], "");
    assert_eq!(labels[1]["name"], "UI");
    assert_eq!(labels[1]["color"], "d93f0b");

    // A task without labels still has the field.
    let plain = add(&app, &project_id, "plain", None).await;
    assert_eq!(plain["labels"], json!([]));

    let uri = format!("/labels?project={project_id}");
    let (status, listed) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    let listed: Vec<(&str, u64)> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["name"].as_str().unwrap(),
                l["open_tasks"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(listed, [("type/bug", 1), ("UI", 1)]);

    let uri = format!("/labels?project={}", uuid::Uuid::now_v7());
    let (status, err) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
    let (status, err) = call(&app, "GET", "/labels", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
}

#[tokio::test]
async fn a_label_change_is_one_write_and_one_event() {
    let app = app(None);
    let project_id = project(&app).await;
    let task = add(&app, &project_id, "t", None).await;
    let uri = format!("/tasks/{}", task["id"].as_str().unwrap());

    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = res.into_body();

    let patch = json!({ "add_labels": ["bug", "ui"], "remove_labels": [] });
    let (status, changed) = call(&app, "PATCH", &uri, Some(patch)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["labels"].as_array().unwrap().len(), 2);

    let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
        .await
        .expect("an event within 2s")
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.starts_with("event: task_updated\n"), "{text}");
    assert_eq!(text.matches("event: ").count(), 1, "{text}");
    assert!(text.contains(r#""name":"bug""#), "{text}");
    let more = tokio::time::timeout(Duration::from_millis(200), body.frame()).await;
    assert!(more.is_err(), "a second event: {more:?}");

    let patch = json!({ "remove_labels": ["typo"] });
    let (status, err) = call(&app, "PATCH", &uri, Some(patch)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
    assert_eq!(err["entity"], "label");
    assert_eq!(err["reference"], "typo");
    let patch = json!({ "add_labels": ["a\u{1b}b"] });
    let (status, err) = call(&app, "PATCH", &uri, Some(patch)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "control_character");
    assert_eq!(
        err["error"],
        "a label name can't contain control characters (found U+001B)"
    );

    let (_, task) = call(&app, "GET", &uri, None).await;
    let names: Vec<&str> = task["labels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["bug", "ui"]);
}

/// Sends `GET uri` with this bearer token.
async fn get_as(app: &Router, uri: &str, token: &str) -> (StatusCode, Value) {
    call_with(
        app,
        "GET",
        uri,
        None,
        &[("authorization", &format!("Bearer {token}"))],
    )
    .await
}

fn file_store(dir: &tempfile::TempDir) -> Store {
    Store::open(dir.path().join("nudo.db")).unwrap()
}

#[tokio::test]
async fn a_revoked_session_gets_session_revoked_and_an_unknown_one_unauthorized() {
    let dir = tempfile::TempDir::new().unwrap();
    let mut store = file_store(&dir);
    let token = nudo_core::store::generate_token();
    let session = store
        .add_session("laptop", &nudo_core::store::hash_token(&token), false)
        .unwrap();
    let app = serve(AppState::new(store, None));

    assert_eq!(get_as(&app, "/projects", &token).await.0, StatusCode::OK);
    let (status, err) = get_as(&app, "/projects", "nudo_unknown").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "unauthorized");

    let mut store = file_store(&dir);
    assert!(store.revoke_session(session.id).unwrap());
    let app = serve(AppState::new(store, None));
    let (status, err) = get_as(&app, "/projects", &token).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "session_revoked");
    let (_, err) = call(&app, "GET", "/projects", None).await;
    assert_eq!(err["code"], "unauthorized", "no bearer at all");
}

#[tokio::test]
async fn rotating_nudo_token_revokes_the_previous_session() {
    let dir = tempfile::TempDir::new().unwrap();
    let old = serve(AppState::new(file_store(&dir), Some("old".into())));
    assert_eq!(get_as(&old, "/projects", "old").await.0, StatusCode::OK);

    let new = serve(AppState::new(file_store(&dir), Some("new".into())));
    assert_eq!(get_as(&new, "/projects", "new").await.0, StatusCode::OK);
    let (status, err) = get_as(&new, "/projects", "old").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "session_revoked");
}

#[tokio::test]
async fn a_revoked_nudo_token_is_not_revived_by_starting_again() {
    let dir = tempfile::TempDir::new().unwrap();
    let mut store = file_store(&dir);
    let session = store.import_env_token("secret").unwrap();
    store.revoke_session(session.id).unwrap();

    let app = serve(AppState::new(file_store(&dir), Some("secret".into())));
    let (status, err) = get_as(&app, "/projects", "secret").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "session_revoked");
    assert_eq!(file_store(&dir).session_count().unwrap(), 1);
}

#[tokio::test]
async fn sessions_in_the_database_require_a_session_without_nudo_token() {
    let dir = tempfile::TempDir::new().unwrap();
    drop(AppState::new(file_store(&dir), Some("secret".into())));

    // The variable is gone, and the session it created still works and is still required.
    let app = serve(AppState::new(file_store(&dir), None));
    let (status, err) = call(&app, "GET", "/projects", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "unauthorized");
    assert_eq!(get_as(&app, "/projects", "secret").await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_request_without_connect_info_is_not_trusted() {
    // The bare router, with no peer at all: not loopback, so `/shutdown` is refused, and an
    // `X-Forwarded-For` is not believed.
    let state = AppState::new(Store::open_in_memory().unwrap(), None);
    let app = router(state.clone());
    let (status, err) = call_with(
        &app,
        "POST",
        "/shutdown",
        None,
        &[("x-forwarded-for", "127.0.0.1")],
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{err}");
    assert_eq!(err["code"], "forbidden");
}

/// A server in open mode whose database already holds a code for `device`, made `age_minutes`
/// ago (in open mode `POST /devices/pairings` is refused, so the code is put in by hand).
fn app_with_code(device: &str, age_minutes: i64, token: Option<&str>) -> (Router, String) {
    let mut store = Store::open_in_memory().unwrap();
    let made = chrono::Utc::now() - chrono::TimeDelta::minutes(age_minutes);
    let code = store.create_pairing(device, made).unwrap().code;
    (serve(AppState::new(store, token.map(String::from))), code)
}

async fn pair(app: &Router, code: &str) -> (StatusCode, Value) {
    call(app, "POST", "/pair", Some(json!({ "code": code }))).await
}

#[tokio::test]
async fn the_answer_with_a_token_is_not_cached() {
    let (app, code) = app_with_code("phone", 0, None);
    let res = app
        .clone()
        .oneshot(
            Request::post("/pair")
                .header(CLIENT_HEADER, "test")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "code": code }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CACHE_CONTROL], "no-store");
}

#[tokio::test]
async fn a_device_pairs_with_a_code_from_another_device() {
    let app = app(Some("secret"));
    let (status, body) = call_with(
        &app,
        "POST",
        "/devices/pairings",
        Some(json!({ "device_name": "phone" })),
        &[("authorization", "Bearer secret")],
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let code = body["code"].as_str().unwrap();
    assert_eq!(code.len(), 9, "{code}");
    assert!(body["expires_at"].is_string());

    // Without a session, as typed by a person.
    let (status, paired) = pair(&app, &code.to_lowercase().replace('-', " ")).await;
    assert_eq!(status, StatusCode::OK, "{paired}");
    assert_eq!(paired["device"], "phone");
    let token = paired["token"].as_str().unwrap();
    assert!(token.starts_with("nudo_"));
    assert_eq!(get_as(&app, "/projects", token).await.0, StatusCode::OK);

    let (status, err) = pair(&app, code).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "a code works once");
    assert_eq!(err["code"], "invalid_code");
}

#[tokio::test]
async fn creating_a_pairing_needs_a_session_and_a_good_name() {
    let app = app(Some("secret"));
    let body = || Some(json!({ "device_name": "phone" }));
    let (status, err) = call(&app, "POST", "/devices/pairings", body()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "unauthorized");

    let (status, err) = call_with(
        &app,
        "POST",
        "/devices/pairings",
        Some(json!({ "device_name": "  " })),
        &[("authorization", "Bearer secret")],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
}

#[tokio::test]
async fn wrong_expired_and_used_codes_get_the_same_invalid_code() {
    let (app, fresh) = app_with_code("phone", 0, None);
    let (old_app, old_code) = app_with_code("old", 11, None);

    let (status, wrong) = pair(&app, "0000-0000").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(wrong["code"], "invalid_code");
    assert_eq!(
        pair(&old_app, &old_code).await,
        (StatusCode::BAD_REQUEST, wrong.clone()),
        "an expired code says no more than a wrong one"
    );
    assert_eq!(pair(&app, &fresh).await.0, StatusCode::OK);
    assert_eq!(
        pair(&app, &fresh).await,
        (StatusCode::BAD_REQUEST, wrong.clone())
    );
    assert_eq!(pair(&app, "").await, (StatusCode::BAD_REQUEST, wrong));
}

#[tokio::test]
async fn pair_refuses_foreign_origins_and_needs_the_client_header() {
    for token in [None, Some("secret")] {
        let (app, code) = app_with_code("phone", 0, token);
        let body = json!({ "code": code });
        let (status, err) = call_with(
            &app,
            "POST",
            "/pair",
            Some(body.clone()),
            &[("origin", "https://evil.example")],
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{token:?}");
        assert_eq!(err["code"], "cross_site");
        let message = err["error"].as_str().unwrap();
        assert!(message.starts_with("pairing "), "{message}");

        let (status, err) = respond(&app, with_body("POST", "/pair", &body)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{token:?}");
        assert_eq!(err["code"], "cross_site");
        let message = err["error"].as_str().unwrap();
        assert!(message.contains(CLIENT_HEADER), "{message}");
        assert!(!message.contains("without a token"), "{message}");

        // Neither refusal spent the code.
        assert_eq!(pair(&app, &code).await.0, StatusCode::OK, "{token:?}");
    }
}

#[tokio::test]
async fn pair_does_not_check_the_host_and_takes_only_post() {
    let (app, code) = app_with_code("phone", 0, None);
    let (status, _) = call_with(
        &app,
        "POST",
        "/pair",
        Some(json!({ "code": code })),
        &[
            ("host", "nudo.example.com"),
            ("origin", "http://localhost:3000"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, err) = call(&app, "GET", "/pair", None).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(err["code"], "method_not_allowed");
    let (status, err) = call(&app, "POST", "/pair", Some(json!({ "nope": 1 }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
}

#[tokio::test]
async fn an_open_server_cannot_create_a_pairing() {
    let app = app(None);
    let (status, err) = call(
        &app,
        "POST",
        "/devices/pairings",
        Some(json!({ "device_name": "phone" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(err["code"], "auth_disabled");
}

#[tokio::test]
async fn the_first_redemption_makes_an_open_server_require_sessions() {
    let (app, code) = app_with_code("phone", 0, None);
    assert_eq!(call(&app, "GET", "/projects", None).await.0, StatusCode::OK);

    let (status, paired) = pair(&app, &code).await;
    assert_eq!(status, StatusCode::OK);
    let (status, err) = call(&app, "GET", "/projects", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "unauthorized");
    let token = paired["token"].as_str().unwrap();
    assert_eq!(get_as(&app, "/projects", token).await.0, StatusCode::OK);

    // Now that sessions are required, a device can ask for the next code.
    let (status, _) = call_with(
        &app,
        "POST",
        "/devices/pairings",
        Some(json!({ "device_name": "tablet" })),
        &[("authorization", &format!("Bearer {token}"))],
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn pairing_announces_nothing_on_the_events_stream() {
    let app = app(Some("secret"));
    let res = app
        .clone()
        .oneshot(
            Request::get("/events")
                .header(header::AUTHORIZATION, "Bearer secret")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let mut body = res.into_body();
    let (_, created) = call_with(
        &app,
        "POST",
        "/devices/pairings",
        Some(json!({ "device_name": "phone" })),
        &[("authorization", "Bearer secret")],
    )
    .await;
    assert_eq!(
        pair(&app, created["code"].as_str().unwrap()).await.0,
        StatusCode::OK
    );
    let frame = tokio::time::timeout(Duration::from_millis(300), body.frame()).await;
    assert!(frame.is_err(), "no event was expected");
}

// Hardening for the internet (ADR 0050).

/// A request that `nudod` received from `peer`, with these headers.
fn from_peer(peer: &str, method: &str, uri: &str, headers: &[(&str, &str)]) -> Request<Body> {
    let mut req = request(method, uri, headers);
    req.extensions_mut()
        .insert(ConnectInfo(peer.parse::<SocketAddr>().unwrap()));
    req
}

/// A failed bearer from `peer` with `forwarded` as `X-Forwarded-For`, if any: the status and
/// the error code.
async fn bad_bearer(app: &Router, peer: &str, forwarded: Option<&str>) -> (StatusCode, String) {
    let mut headers = vec![("authorization", "Bearer nudo_wrong")];
    if let Some(forwarded) = forwarded {
        headers.push(("x-forwarded-for", forwarded));
    }
    let (status, err) = respond(app, from_peer(peer, "GET", "/tasks", &headers)).await;
    (status, err["code"].as_str().unwrap().to_string())
}

/// `POST /pair` with `code` from `peer`.
fn guess(peer: &str, code: &str) -> Request<Body> {
    let mut req = Request::post("/pair")
        .header(CLIENT_HEADER, "test")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "code": code }).to_string()))
        .unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(peer.parse::<SocketAddr>().unwrap()));
    req
}

#[tokio::test]
async fn a_lowercase_bearer_scheme_is_accepted() {
    let app = app(Some("secret"));
    let (status, _) = call_with(
        &app,
        "GET",
        "/tasks",
        None,
        &[("authorization", "bearer secret")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn ten_failed_bearers_block_the_address_but_never_a_valid_one() {
    let app = app(Some("secret"));
    for _ in 0..10 {
        let (status, code) = bad_bearer(&app, "192.0.2.1:4000", None).await;
        assert_eq!(
            (status, code.as_str()),
            (StatusCode::UNAUTHORIZED, "unauthorized")
        );
    }
    let bad = [("authorization", "Bearer nudo_wrong")];
    let res = app
        .clone()
        .oneshot(from_peer("192.0.2.1:4000", "GET", "/tasks", &bad))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    let wait: u64 = res.headers()[header::RETRY_AFTER]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1..=600).contains(&wait), "{wait}");
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let err: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(err["code"], "too_many_attempts");
    // No token at all is a failure too.
    let none = respond(&app, from_peer("192.0.2.1:4000", "GET", "/tasks", &[])).await;
    assert_eq!(none.0, StatusCode::TOO_MANY_REQUESTS);

    // The valid bearer from the same address is never blocked.
    let valid = from_peer(
        "192.0.2.1:4000",
        "GET",
        "/tasks",
        &[("authorization", "Bearer secret")],
    );
    assert_eq!(respond(&app, valid).await.0, StatusCode::OK);
    // Another address is not blocked, and `/pair` has its own bucket.
    let other = bad_bearer(&app, "192.0.2.2:4000", None).await;
    assert_eq!(other.0, StatusCode::UNAUTHORIZED);
    let (status, err) = respond(&app, guess("192.0.2.1:4000", "wrong")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid_code");
}

#[tokio::test]
async fn health_is_never_limited_or_counted() {
    let app = app(Some("secret"));
    for _ in 0..30 {
        let health = from_peer(
            "192.0.2.1:4000",
            "GET",
            "/health",
            &[("authorization", "Bearer nudo_wrong")],
        );
        assert_eq!(respond(&app, health).await.0, StatusCode::OK);
    }
    let first = bad_bearer(&app, "192.0.2.1:4000", None).await;
    assert_eq!(first.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_revoked_session_does_not_count_as_a_failure() {
    let dir = tempfile::TempDir::new().unwrap();
    let mut store = file_store(&dir);
    let token = nudo_core::store::generate_token();
    let session = store
        .add_session("laptop", &nudo_core::store::hash_token(&token), false)
        .unwrap();
    assert!(store.revoke_session(session.id).unwrap());
    let app = serve(AppState::new(store, None));
    let bearer = format!("Bearer {token}");
    for _ in 0..25 {
        let headers = [("authorization", bearer.as_str())];
        let req = from_peer("192.0.2.1:4000", "GET", "/tasks", &headers);
        let (status, err) = respond(&app, req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(err["code"], "session_revoked");
    }
}

#[tokio::test]
async fn forwarded_for_from_an_untrusted_peer_is_ignored() {
    let app = app(Some("secret"));
    // Changing the header does not change who the client is.
    for n in 0..10 {
        let forged = format!("198.51.100.{n}");
        let (status, _) = bad_bearer(&app, "192.0.2.1:4000", Some(&forged)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let (status, code) = bad_bearer(&app, "192.0.2.1:4000", Some("203.0.113.1")).await;
    assert_eq!(
        (status, code.as_str()),
        (StatusCode::TOO_MANY_REQUESTS, "too_many_attempts")
    );
}

#[tokio::test]
async fn a_trusted_proxy_names_the_client_by_its_forwarded_for() {
    let state = AppState::new(Store::open_in_memory().unwrap(), Some("secret".into()))
        .with_trusted_proxies(vec!["10.0.0.0/8".parse().unwrap()]);
    let app = serve(state);
    // A chain of proxies; the client forged the first entry, and the one to its right is
    // what the first proxy saw.
    let chain = "1.1.1.1, 198.51.100.9, 10.0.0.2";
    for _ in 0..10 {
        let (status, _) = bad_bearer(&app, "10.0.0.1:4000", Some(chain)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let (status, _) = bad_bearer(&app, "10.0.0.1:4000", Some(chain)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    // The same client behind another proxy is the same client.
    let (status, _) = bad_bearer(&app, "10.0.0.7:4000", Some("198.51.100.9")).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    // Another client behind the same proxy is not blocked.
    let (status, _) = bad_bearer(&app, "10.0.0.1:4000", Some("198.51.100.10")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn clients_with_a_port_behind_the_same_proxy_do_not_share_a_counter() {
    let state = AppState::new(Store::open_in_memory().unwrap(), Some("secret".into()))
        .with_trusted_proxies(vec!["10.0.0.0/8".parse().unwrap()]);
    let app = serve(state);
    for _ in 0..10 {
        let (status, _) = bad_bearer(&app, "10.0.0.1:4000", Some("198.51.100.9:5678")).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let (status, _) = bad_bearer(&app, "10.0.0.1:4000", Some("198.51.100.9:6000")).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let (status, _) = bad_bearer(&app, "10.0.0.1:4000", Some("[2001:db8::1]:443")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = bad_bearer(&app, "10.0.0.1:4000", Some("198.51.100.10:5678")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn failures_of_an_ipv6_address_count_for_its_64() {
    let app = app(Some("secret"));
    for host in 0..10 {
        let peer = format!("[2001:db8:1:2::{host:x}]:4000");
        let (status, _) = bad_bearer(&app, &peer, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let (status, _) = bad_bearer(&app, "[2001:db8:1:2:ffff::1]:4000", None).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let (status, _) = bad_bearer(&app, "[2001:db8:1:3::1]:4000", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn ten_invalid_codes_block_pairing_before_the_code_is_looked_at() {
    let (app, code) = app_with_code("phone", 0, Some("secret"));
    for _ in 0..10 {
        let (status, err) = respond(&app, guess("192.0.2.1:4000", "wrong")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(err["code"], "invalid_code");
    }
    // Even the right code is refused during the block.
    let res = app
        .clone()
        .oneshot(guess("192.0.2.1:4000", &code))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(res.headers().contains_key(header::RETRY_AFTER));
    // The body is not even read.
    let mut garbled = Request::post("/pair")
        .header(CLIENT_HEADER, "test")
        .body(Body::from("not json"))
        .unwrap();
    garbled
        .extensions_mut()
        .insert(ConnectInfo("192.0.2.1:4000".parse::<SocketAddr>().unwrap()));
    assert_eq!(
        respond(&app, garbled).await.0,
        StatusCode::TOO_MANY_REQUESTS
    );
    // The bearer has its own bucket, and another address can still pair.
    let bearer = bad_bearer(&app, "192.0.2.1:4000", None).await;
    assert_eq!(bearer.0, StatusCode::UNAUTHORIZED);
    let other = respond(&app, guess("192.0.2.2:4000", &code)).await;
    assert_eq!(other.0, StatusCode::OK);
}

#[tokio::test]
async fn cross_site_refusals_of_pair_do_not_count() {
    let (app, code) = app_with_code("phone", 0, Some("secret"));
    for _ in 0..15 {
        let req = from_peer("192.0.2.1:4000", "POST", "/pair", &[]);
        assert_cross_site(respond(&app, req).await, "no client header");
    }
    let (status, _) = pair(&app, &code).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_body_over_one_mebibyte_is_413_payload_too_large() {
    let app = app(Some("secret"));
    let bearer = header::HeaderValue::from_static("Bearer secret");
    let big = json!({ "project_id": "x", "title": "t", "notes": "n".repeat(1 << 20) });
    let (mut parts, body) = with_body("POST", "/tasks", &big).into_parts();
    parts.headers.insert(header::AUTHORIZATION, bearer.clone());
    let (status, err) = respond(&app, Request::from_parts(parts, body)).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(err["code"], "payload_too_large");

    // A bad body that is small is still a plain 400.
    let (mut parts, body) = with_body("POST", "/tasks", &json!({ "title": 3 })).into_parts();
    parts.headers.insert(header::AUTHORIZATION, bearer);
    let (status, err) = respond(&app, Request::from_parts(parts, body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
}

#[tokio::test]
async fn shutdown_is_refused_to_anything_that_went_through_a_proxy() {
    let state = AppState::new(Store::open_in_memory().unwrap(), None);
    let app = serve(state.clone());
    let client = (CLIENT_HEADER, "test");
    // Tailscale Serve or a proxy on this machine: the peer is loopback, but it forwards.
    let req = from_peer(
        "127.0.0.1:4000",
        "POST",
        "/shutdown",
        &[client, ("x-forwarded-for", "198.51.100.9")],
    );
    let (status, err) = respond(&app, req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(err["code"], "forbidden");
    // Even a forwarded loopback address.
    let req = from_peer(
        "127.0.0.1:4000",
        "POST",
        "/shutdown",
        &[client, ("x-forwarded-for", "127.0.0.1")],
    );
    assert_eq!(respond(&app, req).await.0, StatusCode::FORBIDDEN);
    // A trusted proxy beyond loopback, whether or not it forwards.
    let behind = serve(
        AppState::new(Store::open_in_memory().unwrap(), None)
            .with_trusted_proxies(vec!["10.0.0.0/8".parse().unwrap()]),
    );
    let req = from_peer("10.0.0.1:4000", "POST", "/shutdown", &[client]);
    assert_eq!(respond(&behind, req).await.0, StatusCode::FORBIDDEN);
    let requested =
        tokio::time::timeout(Duration::from_millis(100), state.shutdown_requested()).await;
    assert!(requested.is_err(), "shutdown was requested");

    // `nudo stop` on this machine goes straight to the server.
    let req = from_peer("127.0.0.1:4000", "POST", "/shutdown", &[client]);
    assert_eq!(respond(&app, req).await.0, StatusCode::ACCEPTED);
}

/// Pairs a device called `name` on a server whose token is `secret`; returns its token.
async fn paired_device(app: &Router, name: &str) -> String {
    let (status, created) = call_with(
        app,
        "POST",
        "/devices/pairings",
        Some(json!({ "device_name": name })),
        &[("authorization", "Bearer secret")],
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let (status, paired) = pair(app, created["code"].as_str().unwrap()).await;
    assert_eq!(status, StatusCode::OK, "{paired}");
    paired["token"].as_str().unwrap().to_string()
}

async fn delete_as(app: &Router, uri: &str, token: &str) -> (StatusCode, Value) {
    call_with(
        app,
        "DELETE",
        uri,
        None,
        &[("authorization", &format!("Bearer {token}"))],
    )
    .await
}

fn device<'a>(devices: &'a Value, name: &str) -> &'a Value {
    devices
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["device_name"] == name)
        .unwrap_or_else(|| panic!("no device {name} in {devices}"))
}

#[tokio::test]
async fn devices_lists_the_active_ones_and_marks_the_current() {
    let app = app(Some("secret"));
    let phone = paired_device(&app, "phone").await;
    // Used, but not flushed to the database yet: the list still shows it.
    assert_eq!(get_as(&app, "/projects", &phone).await.0, StatusCode::OK);

    let (status, devices) = get_as(&app, "/devices", "secret").await;
    assert_eq!(status, StatusCode::OK, "{devices}");
    assert_eq!(devices.as_array().unwrap().len(), 2, "{devices}");
    let (env, phone_entry) = (device(&devices, "NUDO_TOKEN"), device(&devices, "phone"));
    assert_eq!(env["current"], true);
    assert_eq!(phone_entry["current"], false);
    assert!(phone_entry["id"].is_string());
    assert!(phone_entry["created_at"].is_string());
    assert!(phone_entry["last_used_at"].is_string(), "{phone_entry}");

    let (_, devices) = get_as(&app, "/devices", &phone).await;
    assert_eq!(device(&devices, "NUDO_TOKEN")["current"], false);
    assert_eq!(device(&devices, "phone")["current"], true);
}

#[tokio::test]
async fn devices_is_refused_in_open_mode() {
    let app = app(None);
    let (status, err) = call(&app, "GET", "/devices", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(err["code"], "auth_disabled");
    let (status, err) = call(&app, "DELETE", "/devices/abcd1234", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(err["code"], "auth_disabled");
}

#[tokio::test]
async fn a_revoked_device_is_refused_and_the_others_are_not() {
    let app = app(Some("secret"));
    let phone = paired_device(&app, "phone").await;
    let laptop = paired_device(&app, "laptop").await;
    let (_, devices) = get_as(&app, "/devices", "secret").await;
    let id = device(&devices, "phone")["id"]
        .as_str()
        .unwrap()
        .to_string();

    // By a fragment of its id: the end of a version 7 id is random, its start is a time.
    let (status, body) =
        delete_as(&app, &format!("/devices/{}", &id[id.len() - 8..]), "secret").await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let (status, err) = get_as(&app, "/projects", &phone).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "session_revoked");
    assert_eq!(get_as(&app, "/projects", &laptop).await.0, StatusCode::OK);
    assert_eq!(get_as(&app, "/projects", "secret").await.0, StatusCode::OK);

    let (_, devices) = get_as(&app, "/devices", "secret").await;
    let names: Vec<&str> = devices
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["device_name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["NUDO_TOKEN", "laptop"]);

    // Twice is the same as once, and by the full id too.
    let (status, _) = delete_as(&app, &format!("/devices/{id}"), "secret").await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn a_device_can_revoke_itself() {
    let app = app(Some("secret"));
    let phone = paired_device(&app, "phone").await;
    let (_, devices) = get_as(&app, "/devices", &phone).await;
    let id = device(&devices, "phone")["id"]
        .as_str()
        .unwrap()
        .to_string();
    let (status, _) = delete_as(&app, &format!("/devices/{id}"), &phone).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, err) = get_as(&app, "/devices", &phone).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(err["code"], "session_revoked");
}

#[tokio::test]
async fn revoking_names_a_device_that_exists_and_is_not_ambiguous() {
    let app = app(Some("secret"));
    paired_device(&app, "phone").await;
    paired_device(&app, "laptop").await;

    let (status, err) = delete_as(&app, "/devices/ffffffff-0000", "secret").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{err}");
    assert_eq!(err["code"], "not_found");
    let (status, err) = delete_as(&app, "/devices/xyz", "secret").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");

    // Ids made together start alike: the first characters name all three.
    let (_, devices) = get_as(&app, "/devices", "secret").await;
    let id = devices[0]["id"].as_str().unwrap();
    let (status, err) = delete_as(&app, &format!("/devices/{}", &id[..4]), "secret").await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "ambiguous");
    let (_, devices) = get_as(&app, "/devices", "secret").await;
    assert_eq!(devices.as_array().unwrap().len(), 3, "nothing was revoked");
}

/// The `/events` stream of the session with `token`.
async fn events_as(app: &Router, token: &str) -> Body {
    let res = app
        .clone()
        .oneshot(
            Request::get("/events")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    res.into_body()
}

#[tokio::test]
async fn revoking_a_device_ends_its_event_stream_and_only_that() {
    let app = app(Some("secret"));
    let phone = paired_device(&app, "phone").await;
    let laptop = paired_device(&app, "laptop").await;
    let mut phone_events = events_as(&app, &phone).await;
    let mut laptop_events = events_as(&app, &laptop).await;
    let (_, devices) = get_as(&app, "/devices", "secret").await;
    let id = device(&devices, "phone")["id"]
        .as_str()
        .unwrap()
        .to_string();
    delete_as(&app, &format!("/devices/{id}"), "secret").await;

    let end = tokio::time::timeout(Duration::from_secs(2), phone_events.frame())
        .await
        .expect("the stream ends within 2s");
    assert!(end.is_none(), "{end:?}");
    let open = tokio::time::timeout(Duration::from_millis(300), laptop_events.frame()).await;
    assert!(open.is_err(), "the other stream stays open");
}

#[tokio::test]
async fn two_revocations_in_a_row_end_both_streams() {
    let app = app(Some("secret"));
    let phone = paired_device(&app, "phone").await;
    let laptop = paired_device(&app, "laptop").await;
    let mut phone_events = events_as(&app, &phone).await;
    let mut laptop_events = events_as(&app, &laptop).await;
    let (_, devices) = get_as(&app, "/devices", "secret").await;
    for name in ["phone", "laptop"] {
        let id = device(&devices, name)["id"].as_str().unwrap();
        delete_as(&app, &format!("/devices/{id}"), "secret").await;
    }
    for events in [&mut phone_events, &mut laptop_events] {
        let end = tokio::time::timeout(Duration::from_secs(2), events.frame())
            .await
            .expect("the stream ends within 2s");
        assert!(end.is_none(), "{end:?}");
    }
}

#[tokio::test]
async fn a_due_time_travels_with_the_due_date() {
    let app = app(None);
    let project = project(&app).await;
    // An old client sends no time: the task is all day.
    let task = add(&app, &project, "all day", Some("2026-11-20")).await;
    assert!(task["due_time"].is_null());
    let id = task["id"].as_str().unwrap().to_string();

    // `HH:MM` and `HH:MM:SS` are both read; the time is sent back with seconds.
    for time in ["10:00", "10:00:00"] {
        let (status, task) = call(
            &app,
            "PATCH",
            &format!("/tasks/{id}"),
            Some(json!({ "due_time": time })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{time}");
        assert_eq!(task["due_time"], "10:00:00");
    }
    // A patch without the field keeps it, even one that moves the date.
    let (_, task) = call(
        &app,
        "PATCH",
        &format!("/tasks/{id}"),
        Some(json!({ "due_date": "2026-11-21" })),
    )
    .await;
    assert_eq!(task["due_time"], "10:00:00");
    // `null` clears it.
    let (_, task) = call(
        &app,
        "PATCH",
        &format!("/tasks/{id}"),
        Some(json!({ "due_time": null })),
    )
    .await;
    assert!(task["due_time"].is_null());
    // A time without a day is refused, and so are seconds.
    let (status, err) = call(
        &app,
        "PATCH",
        &format!("/tasks/{id}"),
        Some(json!({ "due_date": null, "due_time": "10:00" })),
    )
    .await;
    assert_eq!(
        (status, &err["code"]),
        (StatusCode::BAD_REQUEST, &json!("invalid"))
    );
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/tasks/{id}"),
        Some(json!({ "due_time": "10:00:30" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // On creation too.
    let (status, task) = call(
        &app,
        "POST",
        "/tasks",
        Some(json!({ "project_id": project, "title": "timed", "due_date": "2026-11-20", "due_time": "18:30" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["due_time"], "18:30:00");
}

// Event streams opened without a session end when the first pairing turns sessions on.

#[tokio::test]
async fn the_first_pairing_ends_the_event_streams_opened_without_a_session() {
    let (app, code) = app_with_code("phone", 0, None);
    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let mut events = res.into_body();

    let (status, _) = pair(&app, &code).await;
    assert_eq!(status, StatusCode::OK);

    let end = tokio::time::timeout(Duration::from_secs(2), events.frame())
        .await
        .expect("the stream ends within 2s");
    assert!(end.is_none(), "{end:?}");
}

#[tokio::test]
async fn a_failed_pairing_leaves_open_streams_alone() {
    let (app, _code) = app_with_code("phone", 0, None);
    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut events = res.into_body();

    let (status, _) = pair(&app, "wrong-code").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let open = tokio::time::timeout(Duration::from_millis(300), events.frame()).await;
    assert!(open.is_err(), "the stream stays open");
}

#[tokio::test]
async fn dependencies_are_added_refused_and_removed() {
    let app = app(None);
    let project_id = project(&app).await;
    let [a, b, c] = ["a", "b", "c"].map(|t| (t, add(&app, &project_id, t, None)));
    let (a, b, c) = (a.1.await, b.1.await, c.1.await);
    let id = |t: &Value| t["id"].as_str().unwrap().to_string();
    let (a_id, b_id, c_id) = (id(&a), id(&b), id(&c));
    let uri = |task: &str| format!("/tasks/{task}/dependencies");

    // A fragment names the dependency too; 201, then 200 for the same one.
    let body = json!({ "depends_on": b["short_id"] });
    let (status, task) = call(&app, "POST", &uri(&a_id), Some(body.clone())).await;
    assert_eq!(status, StatusCode::CREATED, "{task}");
    assert_eq!(task["id"], a["id"]);
    assert_eq!(task["blocked"], true);
    assert_eq!(task["depends_on"][0]["id"], b["id"]);
    let (status, _) = call(&app, "POST", &uri(&a_id), Some(body)).await;
    assert_eq!(status, StatusCode::OK);

    let (_, read) = call(&app, "GET", &format!("/tasks/{b_id}"), None).await;
    assert_eq!(read["blocks"][0]["id"], a["id"]);
    let (_, open) = call(&app, "GET", "/tasks?unblocked=true", None).await;
    let titles: Vec<&Value> = open
        .as_array()
        .unwrap()
        .iter()
        .map(|t| &t["title"])
        .collect();
    assert_eq!(titles, ["b", "c"]);

    // B on C is fine, C on A closes a cycle, and nothing depends on itself.
    let (status, _) = call(
        &app,
        "POST",
        &uri(&b_id),
        Some(json!({ "depends_on": c_id })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, err) = call(
        &app,
        "POST",
        &uri(&c_id),
        Some(json!({ "depends_on": a_id })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "dependency_cycle");
    let (status, err) = call(
        &app,
        "POST",
        &uri(&a_id),
        Some(json!({ "depends_on": a_id })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    assert_eq!(err["code"], "invalid");
    let unknown = uuid::Uuid::now_v7();
    let (status, _) = call(
        &app,
        "POST",
        &uri(&a_id),
        Some(json!({ "depends_on": unknown })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let one = format!("{}/{b_id}", uri(&a_id));
    let (status, _) = call(&app, "DELETE", &one, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, err) = call(&app, "DELETE", &one, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{err}");
    let (_, read) = call(&app, "GET", &format!("/tasks/{a_id}"), None).await;
    assert_eq!(read["depends_on"], json!([]));
    assert_eq!(read["blocked"], false);
}

#[tokio::test]
async fn a_dependency_change_announces_both_tasks_with_the_session() {
    let app = app(None);
    let setup = WriteSetup::new(&app).await;
    let mut events = EventReader::open(&app).await;
    let session = uuid::Uuid::now_v7().to_string();
    let headers = [(SESSION_HEADER, session.as_str())];
    let uri = format!("/tasks/{}/dependencies", setup.short);
    let body = json!({ "depends_on": setup.sibling });

    let (status, _) = call_with(&app, "POST", &uri, Some(body), &headers).await;
    assert_eq!(status, StatusCode::CREATED);
    let one = format!("{uri}/{}", setup.sibling);
    let (status, _) = call_with(&app, "DELETE", &one, None, &headers).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let seen = events.until_sentinel(&app, &setup.inbox).await;
    let subjects: Vec<(&str, &Value)> = seen
        .iter()
        .map(|(name, data)| (name.as_str(), event_subject(data)))
        .collect();
    let (task, sibling) = (json!(setup.task), json!(setup.sibling));
    let expected = [&task, &sibling, &task, &sibling].map(|id| ("task_updated", id));
    assert_eq!(subjects, expected);
    for (_, data) in &seen {
        assert_eq!(data["session_id"], json!(session));
    }
    // The first event already carries the change.
    assert_eq!(seen[0].1["task"]["depends_on"][0]["id"], sibling);
    assert_eq!(seen[1].1["task"]["blocks"][0]["id"], task);
}

#[tokio::test]
async fn a_missing_task_is_reported_with_its_entity_and_reference() {
    let app = app(None);
    let (status, err) = call(&app, "GET", "/tasks/ffffff", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["code"], "not_found");
    assert_eq!(err["entity"], "task");
    assert_eq!(err["reference"], "ffffff");
}

#[tokio::test]
async fn errors_that_are_not_lookups_have_no_entity() {
    let app = app(None);
    let (_, err) = call(&app, "GET", "/nope", None).await;
    assert!(err.get("entity").is_none(), "{err}");
    assert!(err.get("reference").is_none(), "{err}");
}

#[tokio::test]
async fn a_repeated_client_id_answers_200_and_announces_one_task_created() {
    let app = app(None);
    let project_id = project(&app).await;
    let res = app
        .clone()
        .oneshot(Request::get("/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = res.into_body();

    let id = uuid::Uuid::now_v7().to_string();
    let new = json!({ "id": id, "project_id": project_id, "title": "once" });
    let (status, first) = call(&app, "POST", "/tasks", Some(new.clone())).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(first["id"], id);
    let (status, again) = call(&app, "POST", "/tasks", Some(new)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(again["id"], id);

    let not_v7 = json!({
        "id": "6f1c2a3b-4d5e-4f60-8a7b-9c0d1e2f3a4b", "project_id": project_id, "title": "x",
    });
    let (status, err) = call(&app, "POST", "/tasks", Some(not_v7)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "invalid");
    assert_eq!(err["reason"], "invalid_id");

    // A sentinel after the repeat: the `task_created` events before it are the first
    // task's and the sentinel's own.
    add(&app, &project_id, "sentinel", None).await;
    let mut seen = Vec::new();
    while !seen.iter().any(|t: &String| t.contains("sentinel")) {
        let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
            .await
            .expect("an event within 2s")
            .unwrap()
            .unwrap();
        seen.push(String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap());
    }
    let created: Vec<_> = seen
        .iter()
        .filter(|t| t.starts_with("event: task_created"))
        .collect();
    assert_eq!(created.len(), 2, "{seen:?}");
    assert!(created[0].contains(&id));
}

/// A project with a label per name in `names`, each on its own task: the label ids by name,
/// and the tasks' ids by title (the label's name).
async fn labelled_tasks(
    app: &Router,
    project_id: &str,
    names: &[&str],
) -> (Vec<String>, Vec<String>) {
    let mut labels = Vec::new();
    let mut tasks = Vec::new();
    for name in names {
        let body = json!({ "project_id": project_id, "title": name, "labels": [name] });
        let (status, task) = call(app, "POST", "/tasks", Some(body)).await;
        assert_eq!(status, StatusCode::CREATED);
        labels.push(task["labels"][0]["id"].as_str().unwrap().to_string());
        tasks.push(task["id"].as_str().unwrap().to_string());
    }
    (labels, tasks)
}

#[tokio::test]
async fn a_label_is_renamed_and_recoloured_by_id() {
    let app = app(None);
    let project_id = project(&app).await;
    let (labels, tasks) = labelled_tasks(&app, &project_id, &["bug", "ui"]).await;
    let uri = format!("/labels/{}", labels[0]);

    let patch = json!({ "name": "  Defect ", "color": "123abc" });
    let (status, label) = call(&app, "PATCH", &uri, Some(patch)).await;
    assert_eq!(status, StatusCode::OK, "{label}");
    assert_eq!(label["id"], labels[0]);
    assert_eq!(label["name"], "Defect");
    assert_eq!(label["color"], "123abc");
    let (_, task) = call(&app, "GET", &format!("/tasks/{}", tasks[0]), None).await;
    assert_eq!(task["labels"][0]["name"], "Defect");

    // Only the case changes, and only the color: both are fine.
    let (status, label) = call(&app, "PATCH", &uri, Some(json!({ "name": "DEFECT" }))).await;
    assert_eq!((status, &label["name"]), (StatusCode::OK, &json!("DEFECT")));
    let (status, label) = call(&app, "PATCH", &uri, Some(json!({ "color": "000001" }))).await;
    assert_eq!((status, &label["name"]), (StatusCode::OK, &json!("DEFECT")));

    // Another label's name, in any case, is a conflict: nothing is merged.
    let (status, err) = call(&app, "PATCH", &uri, Some(json!({ "name": "UI" }))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "label_exists");
    let (status, _) = call(&app, "PATCH", &uri, Some(json!({ "name": "ui" }))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (_, listed) = call(&app, "GET", &format!("/labels?project={project_id}"), None).await;
    assert_eq!(listed.as_array().unwrap().len(), 2);

    for name in ["", "   ", &"x".repeat(256)] {
        let (status, err) = call(&app, "PATCH", &uri, Some(json!({ "name": name }))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{name:?}");
        assert_eq!(err["code"], "invalid");
    }
    let (status, err) = call(&app, "PATCH", &uri, Some(json!({ "name": "a\u{1b}b" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "control_character");

    let missing = format!("/labels/{}", uuid::Uuid::now_v7());
    let (status, err) = call(&app, "PATCH", &missing, Some(json!({ "name": "x" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        (&err["code"], &err["entity"]),
        (&json!("not_found"), &json!("label"))
    );
    let (status, _) = call(&app, "DELETE", &missing, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn labels_of_other_projects_are_not_touched() {
    let app = app(None);
    let first = project(&app).await;
    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let second = inbox["id"].as_str().unwrap().to_string();
    let (a, _) = labelled_tasks(&app, &first, &["bug"]).await;
    let (b, tasks) = labelled_tasks(&app, &second, &["bug"]).await;

    let patch = json!({ "name": "defect", "color": "010203" });
    let (status, _) = call(&app, "PATCH", &format!("/labels/{}", a[0]), Some(patch)).await;
    assert_eq!(status, StatusCode::OK);
    let (_, listed) = call(&app, "GET", &format!("/labels?project={second}"), None).await;
    assert_eq!(listed[0]["name"], "bug");
    assert_ne!(listed[0]["color"], "010203");

    // The same name is free in the other project, and deleting one leaves the other.
    let patch = json!({ "name": "defect" });
    let (status, _) = call(&app, "PATCH", &format!("/labels/{}", b[0]), Some(patch)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(&app, "DELETE", &format!("/labels/{}", a[0]), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, task) = call(&app, "GET", &format!("/tasks/{}", tasks[0]), None).await;
    assert_eq!(task["labels"][0]["name"], "defect");
}

#[tokio::test]
async fn deleting_a_label_takes_it_off_open_completed_and_trashed_tasks() {
    let app = app(None);
    let project_id = project(&app).await;
    let (labels, _) = labelled_tasks(&app, &project_id, &["gone"]).await;
    let mut tasks = Vec::new();
    for title in ["completed", "trashed"] {
        let body = json!({ "project_id": project_id, "title": title, "labels": ["gone", "kept"] });
        let (_, task) = call(&app, "POST", "/tasks", Some(body)).await;
        tasks.push(task["id"].as_str().unwrap().to_string());
    }
    let (_, open) = call(&app, "GET", &format!("/labels?project={project_id}"), None).await;
    assert_eq!(open.as_array().unwrap().len(), 2);
    let (status, _) = call(&app, "POST", &format!("/tasks/{}/complete", tasks[0]), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(&app, "DELETE", &format!("/tasks/{}", tasks[1]), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let mut events = EventReader::open(&app).await;
    let (status, _) = call(&app, "DELETE", &format!("/labels/{}", labels[0]), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, listed) = call(&app, "GET", &format!("/labels?project={project_id}"), None).await;
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["name"], "kept");
    let filter = format!("/tasks?project={project_id}&include_deleted=true&status=all");
    let (_, all) = call(&app, "GET", &filter, None).await;
    for task in all.as_array().unwrap() {
        let names: Vec<&str> = task["labels"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["name"].as_str().unwrap())
            .collect();
        assert!(!names.contains(&"gone"), "{task}");
    }

    // The two live tasks that had it (open and completed) and then the labels; the trashed
    // one is not announced.
    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let seen = events
        .until_sentinel(&app, inbox["id"].as_str().unwrap())
        .await;
    let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["task_updated", "task_updated", "labels_changed"]);
    let mut ids: Vec<&str> = seen[..2]
        .iter()
        .map(|(_, data)| data["task"]["id"].as_str().unwrap())
        .collect();
    ids.sort_unstable();
    let mut expected = vec![
        seen[0].1["task"]["id"].as_str().unwrap(),
        seen[1].1["task"]["id"].as_str().unwrap(),
    ];
    expected.sort_unstable();
    assert_eq!(ids, expected);
    assert!(!ids.contains(&tasks[1].as_str()));
    assert_eq!(seen[2].1["project_id"], project_id);
}

#[tokio::test]
async fn editing_a_label_announces_its_tasks_and_a_change_of_nothing_announces_nothing() {
    let app = app(None);
    let project_id = project(&app).await;
    let (labels, tasks) = labelled_tasks(&app, &project_id, &["bug"]).await;
    // A label that no task has any more, and a trashed task that has one.
    let (idle, idle_tasks) = labelled_tasks(&app, &project_id, &["idle"]).await;
    let patch = json!({ "remove_labels": ["idle"] });
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/tasks/{}", idle_tasks[0]),
        Some(patch),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (trashed, trashed_tasks) = labelled_tasks(&app, &project_id, &["old"]).await;
    let (status, _) = call(
        &app,
        "DELETE",
        &format!("/tasks/{}", trashed_tasks[0]),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, before) = call(&app, "GET", &format!("/tasks/{}", tasks[0]), None).await;
    let mut events = EventReader::open(&app).await;

    let uri = format!("/labels/{}", labels[0]);
    let (status, _) = call(
        &app,
        "PATCH",
        &uri,
        Some(json!({ "name": "BUG", "color": "000000" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // The same values again, and an empty patch: 200 and no events.
    let (status, _) = call(
        &app,
        "PATCH",
        &uri,
        Some(json!({ "name": "BUG", "color": "000000" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, label) = call(&app, "PATCH", &uri, Some(json!({}))).await;
    assert_eq!((status, &label["name"]), (StatusCode::OK, &json!("BUG")));
    // A label no task has is announced as `labels_changed` alone.
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/labels/{}", idle[0]),
        Some(json!({ "color": "ffffff" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (_, inbox) = call(&app, "GET", "/projects/inbox", None).await;
    let seen = events
        .until_sentinel(&app, inbox["id"].as_str().unwrap())
        .await;
    let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["task_updated", "labels_changed", "labels_changed"]);
    assert_eq!(seen[0].1["task"]["id"], tasks[0]);
    assert_eq!(seen[0].1["task"]["labels"][0]["name"], "BUG");
    // The task itself did not change.
    assert_eq!(seen[0].1["task"]["updated_at"], before["updated_at"]);

    // A label only trashed tasks have announces no task.
    let patch = json!({ "color": "ffffff" });
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/labels/{}", trashed[0]),
        Some(patch),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let seen = events
        .until_sentinel(&app, inbox["id"].as_str().unwrap())
        .await;
    let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["labels_changed"]);
}

#[tokio::test]
async fn the_server_records_the_acting_user_on_what_it_writes() {
    let app = app(None);
    let project = project(&app).await;
    let task = add(&app, &project, "authored", None).await;
    let id = task["id"].as_str().unwrap();
    let creator = task["created_by"]
        .as_str()
        .expect("a created task has a creator");
    assert!(task["completed_by"].is_null());

    let (status, comment) = call(
        &app,
        "POST",
        &format!("/tasks/{id}/comments"),
        Some(json!({ "body_md": "noted", "author": "someone" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(comment["created_by"], creator);
    assert_eq!(comment["author"], "someone");

    let (status, done) = call(&app, "POST", &format!("/tasks/{id}/complete"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&done["created_by"], &done["completed_by"]),
        (&json!(creator), &json!(creator))
    );

    let (_, reopened) = call(&app, "POST", &format!("/tasks/{id}/uncomplete"), None).await;
    assert!(reopened["completed_by"].is_null());
    assert_eq!(reopened["created_by"], creator);
}
