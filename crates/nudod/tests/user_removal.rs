//! Removing a user: only the admin does, the user's sessions and streams end, a shared
//! project passes to its oldest other member (whose stream and the other members' resync),
//! and the private ones are nobody's. Requests go straight to the router, no sockets
//! involved.

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use nudo_core::Store;
use nudo_core::api::CLIENT_HEADER;
use nudo_core::model::ProjectKind;
use nudo_core::project::ProjectIdentity;
use nudo_core::store::hash_token;
use nudod::{AppState, router};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const TOKEN_A: &str = "token-of-the-admin-0123456789abcdef";
const TOKEN_B: &str = "token-of-the-second-user-0123456789";
const TOKEN_C: &str = "token-of-the-third-user-0123456789a";

/// The admin (A), who owns a project, and two more users (B and C), who have nothing.
struct World {
    app: Router,
    admin: Uuid,
    second: Uuid,
    third: Uuid,
    project: String,
    private: String,
    _dir: tempfile::TempDir,
}

fn identity(key: &str) -> ProjectIdentity {
    ProjectIdentity {
        aliases: Vec::new(),
        key: key.into(),
        name: key.rsplit('/').next().unwrap().into(),
        kind: ProjectKind::Git,
        root: format!("/src/{key}").into(),
    }
}

fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nudo.db");
    let mut store = Store::open(&path).unwrap();
    let admin = store.ensure_admin().unwrap();
    let (second, third) = (Uuid::now_v7(), Uuid::now_v7());
    let db = rusqlite::Connection::open(&path).unwrap();
    for (user, name) in [(second, "second"), (third, "third")] {
        db.execute(
            "INSERT INTO users (id, name, is_admin, created_at)
             VALUES (?1, ?2, 0, '2026-12-20T00:00:00Z')",
            [user.to_string(), name.to_string()],
        )
        .unwrap();
    }
    for (user, device, token) in [
        (admin, "a", TOKEN_A),
        (second, "b", TOKEN_B),
        (third, "c", TOKEN_C),
    ] {
        store
            .add_session_for(user, device, &hash_token(token), false)
            .unwrap();
    }
    let project = store
        .resolve_project_for(second, &identity("forgejo/xleon/foo"), "laptop")
        .unwrap()
        .id;
    store
        .add_member(second, project, third, nudo_core::model::Role::Editor)
        .unwrap();
    let keys = store.invitations_of(third).unwrap()[0].keys.clone();
    store.accept_invitation(third, project, &keys).unwrap();
    let private = store
        .resolve_project_for(second, &identity("forgejo/xleon/private"), "laptop")
        .unwrap()
        .id
        .to_string();
    let project = project.to_string();
    let state = AppState::new(store, None);
    World {
        app: router(state).layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0)))),
        admin,
        second,
        third,
        project,
        private,
        _dir: dir,
    }
}

impl World {
    async fn send(
        &self,
        method: &str,
        uri: &str,
        token: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut req = Request::builder()
            .method(method)
            .uri(uri)
            .header(CLIENT_HEADER, "test")
            .header(header::AUTHORIZATION, format!("Bearer {token}"));
        let body = match body {
            Some(body) => {
                req = req.header(header::CONTENT_TYPE, "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        let res = self
            .app
            .clone()
            .oneshot(req.body(body).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, json)
    }

    async fn remove(&self, token: &str, user: impl std::fmt::Display) -> (StatusCode, Value) {
        self.send("DELETE", &format!("/users/{user}"), token, None)
            .await
    }

    async fn add_task(&self, token: &str, title: &str) -> StatusCode {
        let body = json!({ "project_id": self.project, "title": title });
        self.send("POST", "/tasks", token, Some(body)).await.0
    }

    /// The titles of the open tasks of the shared project that `token` gets, or the status
    /// that refused it.
    async fn titles(&self, token: &str) -> Result<Vec<String>, StatusCode> {
        let uri = format!("/tasks?project_id={}", self.project);
        let (status, tasks) = self.send("GET", &uri, token, None).await;
        if status != StatusCode::OK {
            return Err(status);
        }
        Ok(tasks
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["title"].as_str().unwrap().to_string())
            .collect())
    }

    async fn project_ids(&self, token: &str) -> Vec<String> {
        let (_, projects) = self.send("GET", "/projects", token, None).await;
        projects
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["id"].as_str().unwrap().to_string())
            .collect()
    }

    async fn open(&self, token: &str) -> Stream {
        self.open_from(token, None).await
    }

    async fn open_from(&self, token: &str, last_event_id: Option<&str>) -> Stream {
        let mut req = Request::get("/events")
            .header(CLIENT_HEADER, "test")
            .header(header::AUTHORIZATION, format!("Bearer {token}"));
        if let Some(id) = last_event_id {
            req = req.header("last-event-id", id);
        }
        let req = req.body(Body::empty()).unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        Stream {
            body: res.into_body(),
            buf: String::new(),
        }
    }
}

struct Stream {
    body: Body,
    buf: String,
}

#[derive(Debug, Clone, PartialEq)]
struct Message {
    name: String,
    id: Option<String>,
    data: Value,
}

impl Stream {
    async fn next_within(&mut self, wait: Duration) -> Option<Message> {
        loop {
            while let Some(end) = self.buf.find("\n\n") {
                let block: String = self.buf.drain(..end + 2).collect();
                let field = |prefix| block.lines().find_map(|l| l.strip_prefix(prefix));
                if let (Some(name), Some(data)) = (field("event: "), field("data: ")) {
                    return Some(Message {
                        name: name.to_string(),
                        id: field("id: ").map(String::from),
                        data: serde_json::from_str(data).unwrap(),
                    });
                }
            }
            let frame = tokio::time::timeout(wait, self.body.frame())
                .await
                .ok()?
                .expect("the stream is still open")
                .unwrap();
            if let Ok(data) = frame.into_data() {
                self.buf.push_str(std::str::from_utf8(&data).unwrap());
            }
        }
    }

    async fn next(&mut self) -> Message {
        self.next_within(Duration::from_secs(5))
            .await
            .expect("a message within 5s")
    }

    /// Reads until the stream ends, which it must within five seconds, and gives what came
    /// before the end.
    async fn until_closed(&mut self) -> Vec<Message> {
        let mut seen = Vec::new();
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            while let Some(end) = self.buf.find("\n\n") {
                let block: String = self.buf.drain(..end + 2).collect();
                let field = |prefix| block.lines().find_map(|l| l.strip_prefix(prefix));
                if let (Some(name), Some(data)) = (field("event: "), field("data: ")) {
                    seen.push(Message {
                        name: name.to_string(),
                        id: field("id: ").map(String::from),
                        data: serde_json::from_str(data).unwrap(),
                    });
                }
            }
            let frame = tokio::time::timeout_at(deadline, self.body.frame())
                .await
                .expect("the stream ends within 5s");
            match frame {
                None => return seen,
                Some(frame) => {
                    if let Ok(data) = frame.unwrap().into_data() {
                        self.buf.push_str(std::str::from_utf8(&data).unwrap());
                    }
                }
            }
        }
    }

    async fn silent(&mut self) {
        assert_eq!(self.next_within(Duration::from_millis(300)).await, None);
    }
}

#[tokio::test]
async fn the_admin_removes_a_user_who_loses_everything_at_once() {
    let w = world();
    let mut b = w.open(TOKEN_B).await;
    assert_eq!(w.add_task(TOKEN_B, "mine").await, StatusCode::CREATED);
    assert_eq!(b.next().await.name, "task_created");

    let (status, _) = w.remove(TOKEN_A, w.second).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // The stream of the removed user ends, with nothing but a resync before it.
    let seen = b.until_closed().await;
    assert!(
        seen.iter().all(|m| m.name == "resync"),
        "only a resync may come before the end: {seen:?}"
    );
    // Their token is refused from now on, on every route.
    let (status, error) = w.send("GET", "/me", TOKEN_B, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(error["code"], "session_revoked");
    assert_eq!(w.add_task(TOKEN_B, "again").await, StatusCode::UNAUTHORIZED);
    // They are not listed and their name is free for a new invitation.
    let (_, users) = w.send("GET", "/users", TOKEN_A, None).await;
    let names: Vec<_> = users
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(names, ["admin", "third"]);
    let (status, _) = w
        .send(
            "POST",
            "/users/invitations",
            TOKEN_A,
            Some(json!({ "name": "second" })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn the_stream_of_the_new_owner_resyncs_and_goes_on_with_the_new_set() {
    let w = world();
    let mut a = w.open(TOKEN_A).await;
    let mut c = w.open(TOKEN_C).await;
    w.add_task(TOKEN_C, "from c").await;
    assert_eq!(c.next().await.name, "task_created");

    assert_eq!(w.remove(TOKEN_A, w.second).await.0, StatusCode::NO_CONTENT);

    // The new owner resyncs, which covers the project with the role they have now.
    assert_eq!(c.next().await.name, "resync");
    c.silent().await;
    // The admin shares nothing with them: nothing reaches their stream.
    a.silent().await;

    // The stream goes on with the new set, and the project and its tasks are theirs.
    assert_eq!(w.add_task(TOKEN_C, "after").await, StatusCode::CREATED);
    assert_eq!(c.next().await.name, "task_created");
    let (_, projects) = w.send("GET", "/projects", TOKEN_C, None).await;
    let shared = projects
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == w.project)
        .unwrap();
    assert_eq!(shared["role"], "owner");
    assert_eq!(shared["shared"], false);
    let titles = w.titles(TOKEN_C).await.unwrap();
    assert_eq!(titles.len(), 2, "{titles:?}");
}

#[tokio::test]
async fn private_projects_are_nobodys_and_the_shared_one_keeps_what_the_user_wrote() {
    let w = world();
    assert_eq!(
        w.add_task(TOKEN_B, "written by b").await,
        StatusCode::CREATED
    );
    let (_, inbox) = w.send("GET", "/projects/inbox", TOKEN_B, None).await;
    let inbox = inbox["id"].as_str().unwrap().to_string();
    for project in [&w.private, &inbox] {
        let body = json!({ "project_id": project, "title": "private" });
        assert_eq!(
            w.send("POST", "/tasks", TOKEN_B, Some(body)).await.0,
            StatusCode::CREATED
        );
    }

    assert_eq!(w.remove(TOKEN_A, w.second).await.0, StatusCode::NO_CONTENT);

    for token in [TOKEN_A, TOKEN_C] {
        let ids = w.project_ids(token).await;
        for project in [&w.private, &inbox] {
            assert!(!ids.contains(project));
            let uri = format!("/tasks?project_id={project}");
            assert_eq!(
                w.send("GET", &uri, token, None).await.0,
                StatusCode::NOT_FOUND
            );
        }
    }
    // What they wrote in the shared project stays.
    assert_eq!(
        w.titles(TOKEN_C).await,
        Ok(vec!["written by b".to_string()])
    );
}

#[tokio::test]
async fn only_the_admin_removes_and_never_themself_nor_twice() {
    let w = world();
    // A user who is not the admin is refused, whoever they aim at.
    for target in [w.second, w.admin] {
        let (status, error) = w.remove(TOKEN_C, target).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(error["code"], "forbidden");
    }
    let (status, _) = w.send("GET", "/me", TOKEN_B, None).await;
    assert_eq!(status, StatusCode::OK, "nothing was removed");
    assert_eq!(w.titles(TOKEN_B).await, Ok(Vec::new()));

    let (status, error) = w.remove(TOKEN_A, w.admin).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(error["code"], "invalid");
    assert_eq!(
        w.remove(TOKEN_A, Uuid::now_v7()).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(w.remove(TOKEN_A, w.second).await.0, StatusCode::NO_CONTENT);
    assert_eq!(w.remove(TOKEN_A, w.second).await.0, StatusCode::NOT_FOUND);
    let (status, _) = w.send("DELETE", "/users/not-an-id", TOKEN_A, None).await;
    assert!(status.is_client_error());
    // The admin is still the admin.
    assert_eq!(w.send("GET", "/me", TOKEN_A, None).await.0, StatusCode::OK);
}

#[tokio::test]
async fn an_owner_hears_that_the_project_is_not_shared_once_an_editor_is_removed() {
    let w = world();
    let mut b = w.open(TOKEN_B).await;
    assert_eq!(w.remove(TOKEN_A, w.third).await.0, StatusCode::NO_CONTENT);
    let updated = b.next().await;
    assert_eq!(updated.name, "project_updated");
    assert_eq!(updated.data["project"]["shared"], false);
    assert_eq!(updated.data["project"]["role"], "owner");
    b.silent().await;
    assert_eq!(w.titles(TOKEN_C).await, Err(StatusCode::UNAUTHORIZED));
}
