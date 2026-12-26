//! Access tests: a user reaches only the projects they are a member of, and what is not
//! theirs is not found, on every route. Requests go straight to the router.

use std::net::SocketAddr;
use std::path::Path;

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
use uuid::Uuid;

const TOKEN_A: &str = "token-of-the-admin-0123456789abcdef";
const TOKEN_B: &str = "token-of-the-second-user-0123456789";

/// The admin and a second user, each with a device, and a server over their database.
struct World {
    app: Router,
    _dir: tempfile::TempDir,
}

/// What the admin made, by the names the routes use for it.
struct Ids {
    project: String,
    task: String,
    task2: String,
    deleted: String,
    comment: String,
    label: String,
    link: String,
    device: String,
}

/// A server with two users. With `share`, the second one is an editor of the admin's
/// project, which the first request creates under the key `forgejo/xleon/foo`.
fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nudo.db");
    let mut store = Store::open(&path).unwrap();
    let admin = store.ensure_admin().unwrap();
    let second = Uuid::now_v7();
    insert_user(&path, second);
    store
        .add_session_for(admin, "admin laptop", &hash_token(TOKEN_A), false)
        .unwrap();
    store
        .add_session_for(second, "second laptop", &hash_token(TOKEN_B), false)
        .unwrap();
    World {
        app: router(AppState::new(store, None))
            .layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0)))),
        _dir: dir,
    }
}

/// Adds a second user straight to the database, with an id the test knows.
fn insert_user(path: &Path, id: Uuid) {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.execute(
        "INSERT INTO users (id, name, is_admin, created_at) VALUES (?1, 'second', 0, '2026-12-20T00:00:00Z')",
        [id.to_string()],
    )
    .unwrap();
}

async fn call(
    world: &World,
    token: &str,
    method: &str,
    uri: &str,
    body: Option<&Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(CLIENT_HEADER, "test")
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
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

fn repo(key: &str) -> Value {
    json!({
        "key": key,
        "name": "foo",
        "kind": "git",
        "root": format!("/src/{key}"),
        "machine": "laptop",
    })
}

/// What the admin does to have something of every kind to protect.
async fn admin_makes_things(world: &World) -> Ids {
    let a = |method: &'static str, uri: String, body: Value| async move {
        let (status, value) = call(world, TOKEN_A, method, &uri, Some(&body)).await;
        assert!(status.is_success(), "{method} {uri}: {status} {value}");
        value
    };
    let project = a(
        "POST",
        "/projects/resolve".into(),
        repo("forgejo/xleon/foo"),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let new_task =
        |title: &str| json!({ "project_id": project, "title": title, "labels": ["bug"] });
    let task = a("POST", "/tasks".into(), new_task("one")).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let task2 = a("POST", "/tasks".into(), new_task("two")).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let deleted = a("POST", "/tasks".into(), new_task("gone")).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let (status, _) = call(world, TOKEN_A, "DELETE", &format!("/tasks/{deleted}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let comment = a(
        "POST",
        format!("/tasks/{task}/comments"),
        json!({ "body_md": "a comment" }),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let link = a(
        "POST",
        format!("/tasks/{task}/links"),
        json!({ "url": "https://github.com/owner/repo/issues/1" }),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_string();
    a(
        "POST",
        format!("/tasks/{task}/dependencies"),
        json!({ "depends_on": task2 }),
    )
    .await;
    let (_, labels) = call(
        world,
        TOKEN_A,
        "GET",
        &format!("/labels?project={project}"),
        None,
    )
    .await;
    let label = labels[0]["id"].as_str().unwrap().to_string();
    let (_, devices) = call(world, TOKEN_A, "GET", "/devices", None).await;
    let device = devices[0]["id"].as_str().unwrap().to_string();
    Ids {
        project,
        task,
        task2,
        deleted,
        comment,
        label,
        link,
        device,
    }
}

/// Every route with a placeholder in its path, with a request for it. The admin's things are
/// put in the placeholders.
struct Row {
    method: &'static str,
    path: &'static str,
    /// The placeholders of `path` and what they stand for.
    fill: fn(&Ids) -> Vec<(&'static str, String)>,
    body: fn(&Ids) -> Option<Value>,
}

fn none(_: &Ids) -> Option<Value> {
    None
}

fn id_is_project(ids: &Ids) -> Vec<(&'static str, String)> {
    vec![("{id}", ids.project.clone())]
}

fn task(ids: &Ids) -> Vec<(&'static str, String)> {
    vec![("{task}", ids.task.clone())]
}

fn comment(ids: &Ids) -> Vec<(&'static str, String)> {
    vec![("{comment}", ids.comment.clone())]
}

/// The routes of the members of a project.
fn member_rows() -> Vec<Row> {
    let row = |method, path, fill, body| Row {
        method,
        path,
        fill,
        body,
    };
    vec![
        row("GET", "/projects/{id}/members", id_is_project, none),
        row("POST", "/projects/{id}/members", id_is_project, |_| {
            Some(json!({ "user_id": Uuid::now_v7(), "role": "editor" }))
        }),
        // An invitation is only reached by the user it is for, whoever owns the project.
        row(
            "POST",
            "/invitations/{project}/accept",
            |ids| vec![("{project}", ids.project.clone())],
            |_| Some(json!({ "keys": [] })),
        ),
        row(
            "DELETE",
            "/invitations/{project}",
            |ids| vec![("{project}", ids.project.clone())],
            none,
        ),
        row(
            "DELETE",
            "/projects/{id}/members/{user}",
            |ids| {
                vec![
                    ("{id}", ids.project.clone()),
                    ("{user}", Uuid::now_v7().to_string()),
                ]
            },
            none,
        ),
    ]
}

fn rows() -> Vec<Row> {
    let row = |method, path, fill, body| Row {
        method,
        path,
        fill,
        body,
    };
    vec![
        row("PATCH", "/projects/{id}", id_is_project, |_| {
            Some(json!({ "name": "mine now" }))
        }),
        row("DELETE", "/projects/{id}", id_is_project, none),
        row("POST", "/projects/{id}/paths", id_is_project, |_| {
            Some(json!({ "machine": "laptop", "path": "/elsewhere" }))
        }),
        row("POST", "/projects/{id}/move", id_is_project, |_| {
            Some(json!({ "machine": "laptop", "from": "/a", "to": "/b" }))
        }),
        row("POST", "/projects/{id}/rekey", id_is_project, |_| {
            let mut identity = repo("forgejo/xleon/new");
            identity["from"] = json!("/a");
            Some(identity)
        }),
        row("PUT", "/projects/{id}/stages", id_is_project, |_| {
            Some(json!({ "stages": [] }))
        }),
        row("GET", "/projects/{id}/completions", id_is_project, none),
        row("GET", "/tasks/{task}", task, none),
        row("PATCH", "/tasks/{task}", task, |_| {
            Some(json!({ "title": "taken" }))
        }),
        row("DELETE", "/tasks/{task}", task, none),
        row("GET", "/tasks/{task}/notes/history", task, none),
        row("POST", "/tasks/{task}/complete", task, none),
        row("POST", "/tasks/{task}/uncomplete", task, none),
        row("POST", "/tasks/{task}/reorder", task, |ids| {
            Some(json!({ "after": ids.task2 }))
        }),
        row(
            "POST",
            "/tasks/{task}/restore",
            |ids| vec![("{task}", ids.deleted.clone())],
            none,
        ),
        row("POST", "/tasks/{task}/comments", task, |_| {
            Some(json!({ "body_md": "mine" }))
        }),
        row("POST", "/tasks/{task}/links", task, |_| {
            Some(json!({ "url": "https://github.com/owner/repo/issues/2" }))
        }),
        row(
            "DELETE",
            "/tasks/{task}/links/{link}",
            |ids| vec![("{task}", ids.task.clone()), ("{link}", ids.link.clone())],
            none,
        ),
        row("POST", "/tasks/{task}/dependencies", task, |ids| {
            Some(json!({ "depends_on": ids.task2 }))
        }),
        row(
            "DELETE",
            "/tasks/{task}/dependencies/{depends_on}",
            |ids| {
                vec![
                    ("{task}", ids.task.clone()),
                    ("{depends_on}", ids.task2.clone()),
                ]
            },
            none,
        ),
        row("GET", "/comments/{comment}", comment, none),
        row("PATCH", "/comments/{comment}", comment, |_| {
            Some(json!({ "body_md": "rewritten" }))
        }),
        row("DELETE", "/comments/{comment}", comment, none),
        row("POST", "/comments/{comment}/withdraw", comment, none),
        row(
            "PATCH",
            "/labels/{id}",
            |ids| vec![("{id}", ids.label.clone())],
            |_| Some(json!({ "name": "renamed" })),
        ),
        row(
            "DELETE",
            "/labels/{id}",
            |ids| vec![("{id}", ids.label.clone())],
            none,
        ),
        row(
            "DELETE",
            "/devices/{id}",
            |ids| vec![("{id}", ids.device.clone())],
            none,
        ),
    ]
    .into_iter()
    .chain(member_rows())
    .collect()
}

/// The paths with a placeholder that `router` declares, read from its source.
fn declared_paths() -> Vec<String> {
    let source = include_str!("../src/lib.rs");
    let mut paths = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find(".route(") {
        rest = &rest[at + ".route(".len()..];
        let Some(open) = rest.find('"') else { break };
        let after = &rest[open + 1..];
        let Some(close) = after.find('"') else { break };
        let path = &after[..close];
        // A user is not one of the things a user owns: removing one is for the admin and
        // refuses anyone else with 403, which `user_removal.rs` checks.
        if path.contains('{') && path != "/users/{id}" && !paths.iter().any(|p| p == path) {
            paths.push(path.to_string());
        }
        rest = &after[close..];
    }
    paths
}

fn fill_path(row: &Row, ids: &Ids) -> String {
    let mut path = row.path.to_string();
    for (placeholder, value) in (row.fill)(ids) {
        path = path.replace(placeholder, &value);
    }
    path
}

#[test]
fn every_route_with_an_id_is_in_the_table() {
    let covered: Vec<&str> = rows().iter().map(|r| r.path).collect();
    let declared = declared_paths();
    assert!(
        declared.len() >= 15,
        "the routes were not found: {declared:?}"
    );
    for path in &declared {
        // `/devices/pairings` has no placeholder; `/pair` and the like are not data.
        assert!(
            covered.contains(&path.as_str()),
            "{path} is a route with an id that no row of this table asks for as someone else: \
             add it, so that it checks access"
        );
    }
    for path in covered {
        assert!(
            declared.iter().any(|d| d == path),
            "{path} is in the table but is not a route"
        );
    }
}

#[tokio::test]
async fn another_users_things_are_not_found_on_any_route() {
    let world = world();
    let ids = admin_makes_things(&world).await;
    for row in rows() {
        let uri = fill_path(&row, &ids);
        let body = (row.body)(&ids);
        let (status, answer) = call(&world, TOKEN_B, row.method, &uri, body.as_ref()).await;
        assert_eq!(
            (status, answer["code"].as_str()),
            (StatusCode::NOT_FOUND, Some("not_found")),
            "{} {uri}: {answer}",
            row.method
        );
        // Not the answer of a path that does not exist: that one names no thing.
        assert!(
            answer["entity"].is_string(),
            "{} {uri} found no route: {answer}",
            row.method
        );
    }
    // Nothing changed.
    let (status, task) = call(
        &world,
        TOKEN_A,
        "GET",
        &format!("/tasks/{}", ids.task),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(task["title"], "one");
}

#[tokio::test]
async fn the_lists_of_another_user_are_empty_or_not_found() {
    let world = world();
    let ids = admin_makes_things(&world).await;
    let own = |uri: String| {
        let world = &world;
        async move { call(world, TOKEN_B, "GET", &uri, None).await }
    };
    for uri in [
        "/projects".to_string(),
        "/tasks".to_string(),
        "/tasks?status=all".to_string(),
        "/search?q=one".to_string(),
        "/links/tasks?url=https://github.com/owner/repo/issues/1".to_string(),
        "/projects/paths?machine=laptop".to_string(),
    ] {
        let (status, answer) = own(uri.clone()).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert_eq!(answer, json!([]), "{uri}");
    }
    let (_, count) = own("/tasks/count".into()).await;
    assert_eq!(count["total"], 0);
    let (_, completions) = own("/completions".into()).await;
    assert_eq!(completions["slots"], json!([]));
    for uri in [
        format!("/tasks?project_id={}", ids.project),
        format!("/tasks/count?project_id={}", ids.project),
        format!("/search?q=one&project_id={}", ids.project),
        format!("/labels?project={}", ids.project),
        "/links?url=https://github.com/owner/repo/issues/1".to_string(),
    ] {
        let (status, answer) = own(uri.clone()).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {answer}");
    }
    // The admin still sees what they made.
    let (_, projects) = call(&world, TOKEN_A, "GET", "/projects", None).await;
    assert_eq!(projects.as_array().unwrap().len(), 1);
    let (_, tasks) = call(&world, TOKEN_A, "GET", "/tasks", None).await;
    assert_eq!(tasks.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn new_tasks_need_a_project_the_user_reaches() {
    let world = world();
    let ids = admin_makes_things(&world).await;
    let (status, _) = call(
        &world,
        TOKEN_B,
        "POST",
        "/tasks",
        Some(&json!({ "project_id": ids.project, "title": "intruder" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // A task id that someone else holds is not given back to a client that picks it.
    let (status, _) = call(
        &world,
        TOKEN_B,
        "POST",
        "/tasks",
        Some(&json!({ "id": ids.task, "project_id": ids.project, "title": "again" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Moving a task of one's own to the project of someone else is the same.
    let (_, inbox) = call(&world, TOKEN_B, "GET", "/projects/inbox", None).await;
    let mine = inbox["id"].as_str().unwrap();
    let (status, own) = call(
        &world,
        TOKEN_B,
        "POST",
        "/tasks",
        Some(&json!({ "project_id": mine, "title": "mine" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = call(
        &world,
        TOKEN_B,
        "PATCH",
        &format!("/tasks/{}", own["id"].as_str().unwrap()),
        Some(&json!({ "project_id": ids.project })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_project_id_of_someone_else_is_not_found() {
    let world = world();
    let ids = admin_makes_things(&world).await;
    let body = json!({ "id": ids.project, "name": "mine now" });
    let (status, answer) = call(&world, TOKEN_B, "POST", "/projects", Some(&body)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["entity"], "project");
}

#[tokio::test]
async fn every_user_has_an_inbox_and_resolves_their_own_projects() {
    let world = world();
    let ids = admin_makes_things(&world).await;
    let (_, admin_inbox) = call(&world, TOKEN_A, "GET", "/projects/inbox", None).await;
    let (_, second_inbox) = call(&world, TOKEN_B, "GET", "/projects/inbox", None).await;
    assert_ne!(admin_inbox["id"], second_inbox["id"]);
    // The same repository, resolved by the second user, is a project of their own.
    let (status, theirs) = call(
        &world,
        TOKEN_B,
        "POST",
        "/projects/resolve",
        Some(&repo("forgejo/xleon/foo")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(theirs["id"], json!(ids.project));
    let (_, paths) = call(
        &world,
        TOKEN_B,
        "GET",
        "/projects/paths?machine=laptop",
        None,
    )
    .await;
    assert_eq!(paths.as_array().unwrap().len(), 1);
    assert_eq!(paths[0]["project_id"], theirs["id"]);
    let (_, paths) = call(
        &world,
        TOKEN_A,
        "GET",
        "/projects/paths?machine=laptop",
        None,
    )
    .await;
    assert_eq!(paths[0]["project_id"], json!(ids.project));
}

#[tokio::test]
async fn devices_and_pairings_belong_to_their_user() {
    let world = world();
    let ids = admin_makes_things(&world).await;
    let (_, devices) = call(&world, TOKEN_B, "GET", "/devices", None).await;
    assert_eq!(devices.as_array().unwrap().len(), 1);
    assert_eq!(devices[0]["device_name"], "second laptop");
    assert_ne!(devices[0]["id"], json!(ids.device));
    // A device that the second user pairs is theirs.
    let (status, pairing) = call(
        &world,
        TOKEN_B,
        "POST",
        "/devices/pairings",
        Some(&json!({ "device_name": "second phone" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, paired) = call(
        &world,
        "",
        "POST",
        "/pair",
        Some(&json!({ "code": pairing["code"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{paired}");
    let (_, devices) = call(&world, TOKEN_B, "GET", "/devices", None).await;
    assert_eq!(devices.as_array().unwrap().len(), 2);
    let (_, devices) = call(&world, TOKEN_A, "GET", "/devices", None).await;
    assert_eq!(devices.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn only_the_admin_stops_the_server_and_takes_backups() {
    let world = world();
    for (method, uri) in [
        ("POST", "/shutdown"),
        ("GET", "/backup"),
        ("POST", "/backup"),
    ] {
        let (status, answer) = call(&world, TOKEN_B, method, uri, None).await;
        assert_eq!(
            (status, answer["code"].as_str()),
            (StatusCode::FORBIDDEN, Some("forbidden")),
            "{method} {uri}"
        );
    }
    let (status, _) = call(&world, TOKEN_A, "GET", "/backup", None).await;
    assert_ne!(status, StatusCode::FORBIDDEN);
}

/// A server where the second user is an editor of the admin's project.
async fn shared_world() -> (World, Ids) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nudo.db");
    let mut store = Store::open(&path).unwrap();
    let admin = store.ensure_admin().unwrap();
    let second = Uuid::now_v7();
    insert_user(&path, second);
    store
        .add_session_for(admin, "admin laptop", &hash_token(TOKEN_A), false)
        .unwrap();
    store
        .add_session_for(second, "second laptop", &hash_token(TOKEN_B), false)
        .unwrap();
    let project = store
        .resolve_project(
            &nudo_core::project::ProjectIdentity {
                aliases: Vec::new(),
                key: "forgejo/xleon/foo".into(),
                name: "foo".into(),
                kind: nudo_core::model::ProjectKind::Git,
                root: "/src/foo".into(),
            },
            "laptop",
        )
        .unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute(
            "INSERT INTO project_members (project_id, user_id, role, added_at)
             VALUES (?1, ?2, 'editor', '2026-12-20T00:00:00Z')",
            [project.id.to_string(), second.to_string()],
        )
        .unwrap();
    let world = World {
        app: router(AppState::new(store, None))
            .layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0)))),
        _dir: dir,
    };
    let ids = admin_makes_things_in(&world, &project.id.to_string()).await;
    (world, ids)
}

/// Like [`admin_makes_things`], in a project that exists already.
async fn admin_makes_things_in(world: &World, project: &str) -> Ids {
    let (_, tasks) = call(world, TOKEN_A, "GET", "/tasks", None).await;
    assert_eq!(tasks, json!([]));
    let mut ids = admin_makes_things(world).await;
    assert_eq!(ids.project, project);
    ids.device = String::new();
    ids
}

#[tokio::test]
async fn an_editor_works_in_the_project_but_does_not_manage_it() {
    let (world, ids) = shared_world().await;
    let b = |method: &'static str, uri: String, body: Option<Value>| {
        let world = &world;
        async move { call(world, TOKEN_B, method, &uri, body.as_ref()).await }
    };
    let (_, projects) = b("GET", "/projects".into(), None).await;
    assert_eq!(projects.as_array().unwrap().len(), 1);
    let (_, tasks) = b("GET", "/tasks".into(), None).await;
    assert_eq!(tasks.as_array().unwrap().len(), 2);
    let (status, _) = b(
        "PATCH",
        format!("/tasks/{}", ids.task),
        Some(json!({ "title": "edited" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = b(
        "POST",
        format!("/tasks/{}/comments", ids.task),
        Some(json!({ "body_md": "from the editor" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = b(
        "PATCH",
        format!("/labels/{}", ids.label),
        Some(json!({ "name": "renamed" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // What only the owner does.
    for (method, uri, body) in [
        (
            "PATCH",
            format!("/projects/{}", ids.project),
            Some(json!({ "name": "mine" })),
        ),
        ("DELETE", format!("/projects/{}", ids.project), None),
        (
            "PUT",
            format!("/projects/{}/stages", ids.project),
            Some(json!({ "stages": [] })),
        ),
        (
            "POST",
            format!("/projects/{}/rekey", ids.project),
            Some({
                let mut identity = repo("forgejo/xleon/new");
                identity["from"] = json!("/src/foo");
                identity
            }),
        ),
    ] {
        let (status, answer) = b(method, uri.clone(), body).await;
        assert_eq!(
            (status, answer["code"].as_str()),
            (StatusCode::FORBIDDEN, Some("forbidden")),
            "{method} {uri}"
        );
    }
    // The editor has paths of their own, which the owner does not see.
    let (status, _) = b(
        "POST",
        format!("/projects/{}/paths", ids.project),
        Some(json!({ "machine": "desktop", "path": "/home/second/foo" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, paths) = b("GET", "/projects/paths?machine=desktop".into(), None).await;
    assert_eq!(paths.as_array().unwrap().len(), 1);
    let (_, paths) = call(
        &world,
        TOKEN_A,
        "GET",
        "/projects/paths?machine=desktop",
        None,
    )
    .await;
    assert_eq!(paths, json!([]));
    // The owner sees the editor's work.
    let (_, task) = call(
        &world,
        TOKEN_A,
        "GET",
        &format!("/tasks/{}", ids.task),
        None,
    )
    .await;
    assert_eq!(task["title"], "edited");
}
