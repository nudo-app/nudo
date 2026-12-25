//! Users join an instance by invitation: the admin creates a code, redeeming it creates the
//! user and their first session, and what the admin has stays out of the new user's reach.
//! Requests go straight to the router.

use std::net::SocketAddr;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use nudo_core::Store;
use nudo_core::api::CLIENT_HEADER;
use nudo_core::store::hash_token;
use nudod::{AppState, router};
use serde_json::{Value, json};
use tower::ServiceExt;

const ADMIN: &str = "token-of-the-admin-0123456789abcdef";

struct World {
    app: Router,
    _dir: tempfile::TempDir,
}

/// A server whose only user is the admin, with one device, so sessions are required.
fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("nudo.db")).unwrap();
    store
        .add_session("admin laptop", &hash_token(ADMIN), false)
        .unwrap();
    World {
        app: router(AppState::new(store, None))
            .layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0)))),
        _dir: dir,
    }
}

/// A server with no session at all: open mode.
fn open_world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().join("nudo.db")).unwrap();
    World {
        app: router(AppState::new(store, None))
            .layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0)))),
        _dir: dir,
    }
}

async fn call(
    world: &World,
    token: Option<&str>,
    method: &str,
    uri: &str,
    body: Option<&Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(CLIENT_HEADER, "test");
    if let Some(token) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let body = match body {
        Some(json) => {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    let res = world
        .app
        .clone()
        .oneshot(req.body(body).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, value)
}

/// The admin invites `name`, and the code is redeemed: the token of the new user.
async fn join(world: &World, name: &str) -> String {
    let (status, invitation) = call(
        world,
        Some(ADMIN),
        "POST",
        "/users/invitations",
        Some(&json!({ "name": name })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{invitation}");
    let (status, paired) = call(
        world,
        None,
        "POST",
        "/pair",
        Some(&json!({ "code": invitation["code"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{paired}");
    paired["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn me_and_users_tell_who_is_on_the_server() {
    let world = world();
    let (status, me) = call(&world, Some(ADMIN), "GET", "/me", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["name"], "admin");
    assert_eq!(me["is_admin"], true);

    let ana = join(&world, "ana").await;
    let (_, me) = call(&world, Some(&ana), "GET", "/me", None).await;
    assert_eq!(
        (me["name"].as_str(), me["is_admin"].as_bool()),
        (Some("ana"), Some(false))
    );
    // Everyone sees the names of the instance, the admin first.
    for token in [ADMIN, &ana] {
        let (status, users) = call(&world, Some(token), "GET", "/users", None).await;
        assert_eq!(status, StatusCode::OK);
        let names: Vec<_> = users
            .as_array()
            .unwrap()
            .iter()
            .map(|u| u["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["admin", "ana"]);
    }
}

#[tokio::test]
async fn redeeming_an_invitation_makes_a_user_with_their_own_session_and_an_empty_inbox() {
    let world = world();
    let (_, invitation) = call(
        &world,
        Some(ADMIN),
        "POST",
        "/users/invitations",
        Some(&json!({ "name": "ana" })),
    )
    .await;
    let code = invitation["code"].clone();
    // Nobody exists until the code is redeemed.
    let (_, users) = call(&world, Some(ADMIN), "GET", "/users", None).await;
    assert_eq!(users.as_array().unwrap().len(), 1);

    let (status, paired) = call(
        &world,
        None,
        "POST",
        "/pair",
        Some(&json!({ "code": code, "device_name": "Ana's phone" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{paired}");
    assert_eq!(paired["device"], "Ana's phone");
    let ana = paired["token"].as_str().unwrap();

    let (_, devices) = call(&world, Some(ana), "GET", "/devices", None).await;
    assert_eq!(devices.as_array().unwrap().len(), 1);
    assert_eq!(devices[0]["device_name"], "Ana's phone");
    let (status, inbox) = call(&world, Some(ana), "GET", "/projects/inbox", None).await;
    assert_eq!(status, StatusCode::OK);
    let (_, tasks) = call(&world, Some(ana), "GET", "/tasks", None).await;
    assert!(tasks.as_array().unwrap().is_empty(), "{tasks} in {inbox}");

    // The code works once.
    let (status, body) = call(
        &world,
        None,
        "POST",
        "/pair",
        Some(&json!({ "code": code })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["code"], "invalid_code");
}

#[tokio::test]
async fn the_first_device_of_an_invited_user_is_called_as_they_are_by_default() {
    let world = world();
    let ana = join(&world, "  ana  ").await;
    let (_, devices) = call(&world, Some(&ana), "GET", "/devices", None).await;
    assert_eq!(devices[0]["device_name"], "ana");
}

#[tokio::test]
async fn a_second_user_sees_none_of_the_first_users_data() {
    let world = world();
    let repo = json!({
        "key": "forgejo/xleon/foo", "name": "foo", "kind": "git",
        "root": "/src/foo", "machine": "laptop",
    });
    let (status, project) = call(
        &world,
        Some(ADMIN),
        "POST",
        "/projects/resolve",
        Some(&repo),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{project}");
    let project_id = project["id"].as_str().unwrap().to_string();
    let (status, task) = call(
        &world,
        Some(ADMIN),
        "POST",
        "/tasks",
        Some(&json!({ "title": "secret", "project_id": project_id })),
    )
    .await;
    assert!(status.is_success(), "{task}");
    let task_id = task["task"]["id"]
        .as_str()
        .or_else(|| task["id"].as_str())
        .unwrap()
        .to_string();

    let ana = join(&world, "ana").await;
    let (_, projects) = call(&world, Some(&ana), "GET", "/projects", None).await;
    assert!(
        projects
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["id"] != json!(project_id)),
        "{projects}"
    );
    let (_, tasks) = call(&world, Some(&ana), "GET", "/tasks", None).await;
    assert!(tasks.as_array().unwrap().is_empty(), "{tasks}");
    let (_, found) = call(&world, Some(&ana), "GET", "/search?q=secret", None).await;
    assert!(found.as_array().unwrap().is_empty(), "{found}");
    for uri in [
        format!("/tasks/{task_id}"),
        format!("/projects/{project_id}/completions"),
    ] {
        let (status, _) = call(&world, Some(&ana), "GET", &uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
    }
    // The same repository is, for them, a project of their own.
    let (_, theirs) = call(&world, Some(&ana), "POST", "/projects/resolve", Some(&repo)).await;
    assert_ne!(theirs["id"], json!(project_id));
    // And the admin's things are as they were.
    let (_, tasks) = call(&world, Some(ADMIN), "GET", "/tasks", None).await;
    assert_eq!(tasks.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn only_the_admin_invites_and_a_user_cannot_stop_or_back_up_the_server() {
    let world = world();
    let ana = join(&world, "ana").await;
    let (status, body) = call(
        &world,
        Some(&ana),
        "POST",
        "/users/invitations",
        Some(&json!({ "name": "bob" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["code"], "forbidden");
    for (method, uri) in [
        ("POST", "/shutdown"),
        ("GET", "/backup"),
        ("POST", "/backup"),
    ] {
        let (status, _) = call(&world, Some(&ana), method, uri, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}");
    }
}

#[tokio::test]
async fn a_name_that_is_taken_is_refused_whatever_its_case_and_a_new_invitation_replaces_the_old() {
    let world = world();
    let invite = |name: &'static str| {
        let world = &world;
        async move {
            call(
                world,
                Some(ADMIN),
                "POST",
                "/users/invitations",
                Some(&json!({ "name": name })),
            )
            .await
        }
    };
    let (status, body) = invite("Admin").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "name_taken");
    let (status, body) = invite("   ").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

    let (_, first) = invite("ana").await;
    let (_, second) = invite("ANA").await;
    let pair = |code: Value| {
        let world = &world;
        async move { call(world, None, "POST", "/pair", Some(&json!({ "code": code }))).await }
    };
    let (status, _) = pair(first["code"].clone()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "the replaced code is dead");
    let (status, _) = pair(second["code"].clone()).await;
    assert_eq!(status, StatusCode::OK);
    // Now the name is taken for good.
    let (status, body) = invite("ana").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
}

#[tokio::test]
async fn an_open_server_refuses_invitations() {
    let world = open_world();
    let (status, body) = call(
        &world,
        None,
        "POST",
        "/users/invitations",
        Some(&json!({ "name": "ana" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["code"], "auth_disabled");
    // `/me` is still the admin.
    let (status, me) = call(&world, None, "GET", "/me", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["is_admin"], true);
}

#[tokio::test]
async fn revoking_a_device_voids_the_codes_it_asked_for_and_no_others() {
    let world = world();
    let code = async |token: &str, uri: &str, body: Value| {
        let (status, made) = call(&world, Some(token), "POST", uri, Some(&body)).await;
        assert_eq!(status, StatusCode::CREATED, "{made}");
        made["code"].clone()
    };
    let redeem = async |code: &Value| {
        let body = json!({ "code": code });
        call(&world, None, "POST", "/pair", Some(&body)).await
    };
    let phone = code(
        ADMIN,
        "/devices/pairings",
        json!({ "device_name": "phone" }),
    )
    .await;
    let phone = redeem(&phone).await.1["token"]
        .as_str()
        .unwrap()
        .to_string();

    let device = code(&phone, "/devices/pairings", json!({ "device_name": "x" })).await;
    let user = code(&phone, "/users/invitations", json!({ "name": "eve" })).await;
    let other = code(ADMIN, "/users/invitations", json!({ "name": "ana" })).await;
    let (_, devices) = call(&world, Some(ADMIN), "GET", "/devices", None).await;
    let devices = devices.as_array().unwrap();
    let lost = devices
        .iter()
        .find(|d| d["device_name"] == "phone")
        .unwrap();
    let uri = format!("/devices/{}", lost["id"].as_str().unwrap());
    let (status, _) = call(&world, Some(ADMIN), "DELETE", &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    for voided in [&device, &user] {
        let (status, body) = redeem(voided).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["code"], "invalid_code");
    }
    assert_eq!(redeem(&other).await.0, StatusCode::OK);
}
