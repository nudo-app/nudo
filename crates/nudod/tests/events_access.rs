//! `/events` shows a user only what happens in the projects they reach, live and when
//! resuming from `Last-Event-ID`, and tells them to resync when those projects change.
//! Requests go straight to the router, no sockets involved.

use std::net::SocketAddr;
use std::path::Path;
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

/// The admin (A), who has a project, and a second user (B), who has nothing yet.
struct World {
    app: Router,
    state: AppState,
    path: std::path::PathBuf,
    second: Uuid,
    project: String,
    _dir: tempfile::TempDir,
}

fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nudo.db");
    let mut store = Store::open(&path).unwrap();
    let admin = store.ensure_admin().unwrap();
    let second = Uuid::now_v7();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute(
            "INSERT INTO users (id, name, is_admin, created_at) VALUES (?1, 'second', 0, '2026-12-20T00:00:00Z')",
            [second.to_string()],
        )
        .unwrap();
    for (user, device, token) in [(admin, "a", TOKEN_A), (second, "b", TOKEN_B)] {
        store
            .add_session_for(user, device, &hash_token(token), false)
            .unwrap();
    }
    let project = store
        .resolve_project(
            &ProjectIdentity {
                aliases: Vec::new(),
                key: "forgejo/xleon/foo".into(),
                name: "foo".into(),
                kind: ProjectKind::Git,
                root: "/src/foo".into(),
            },
            "laptop",
        )
        .unwrap()
        .id
        .to_string();
    let state = AppState::new(store, None);
    World {
        app: router(state.clone()).layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0)))),
        state,
        path,
        second,
        project,
        _dir: dir,
    }
}

impl World {
    /// The admin adds a task to their project.
    async fn add(&self, title: &str) {
        let body = json!({ "project_id": self.project, "title": title });
        let req = Request::post("/tasks")
            .header(CLIENT_HEADER, "test")
            .header(header::AUTHORIZATION, format!("Bearer {TOKEN_A}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
    }

    /// Makes B an editor of the admin's project, and tells the streams.
    fn share(&self) {
        add_member(&self.path, &self.project, self.second);
        self.state.membership_changed(self.second);
    }

    async fn open(&self, token: &str, last_event_id: Option<&str>) -> Stream {
        let mut req = Request::get("/events")
            .header(CLIENT_HEADER, "test")
            .header(header::AUTHORIZATION, format!("Bearer {token}"));
        if let Some(id) = last_event_id {
            req = req.header("last-event-id", id);
        }
        let res = self
            .app
            .clone()
            .oneshot(req.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        Stream {
            body: res.into_body(),
            buf: String::new(),
        }
    }
}

fn add_member(path: &Path, project: &str, user: Uuid) {
    rusqlite::Connection::open(path)
        .unwrap()
        .execute(
            "INSERT INTO project_members (project_id, user_id, role, added_at)
             VALUES (?1, ?2, 'editor', '2026-12-20T00:00:00Z')",
            [project, &user.to_string()],
        )
        .unwrap();
}

struct Stream {
    body: Body,
    buf: String,
}

/// One message of the stream: its name, its `id:` and the title of its task, if it has one.
#[derive(Debug, Clone, PartialEq)]
struct Message {
    name: String,
    id: Option<String>,
    title: String,
}

impl Stream {
    /// The next message, or `None` if there is none within `wait`.
    async fn next_within(&mut self, wait: Duration) -> Option<Message> {
        loop {
            while let Some(end) = self.buf.find("\n\n") {
                let block: String = self.buf.drain(..end + 2).collect();
                let field = |prefix| block.lines().find_map(|l| l.strip_prefix(prefix));
                if let (Some(name), Some(data)) = (field("event: "), field("data: ")) {
                    let data: Value = serde_json::from_str(data).unwrap();
                    return Some(Message {
                        name: name.to_string(),
                        id: field("id: ").map(String::from),
                        title: data["task"]["title"]
                            .as_str()
                            .unwrap_or_default()
                            .to_string(),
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

    /// Asserts that nothing arrives for a while.
    async fn silent(&mut self) {
        let got = self.next_within(Duration::from_millis(300)).await;
        assert_eq!(got, None);
    }
}

#[tokio::test]
async fn a_user_gets_no_live_events_of_a_project_they_do_not_reach() {
    let world = world();
    let mut a = world.open(TOKEN_A, None).await;
    let mut b = world.open(TOKEN_B, None).await;
    world.add("secret").await;
    let seen = a.next().await;
    assert_eq!(
        (seen.name.as_str(), seen.title.as_str()),
        ("task_created", "secret")
    );
    b.silent().await;
}

#[tokio::test]
async fn a_user_resuming_gets_nothing_of_a_project_they_do_not_reach() {
    let world = world();
    let mut a = world.open(TOKEN_A, None).await;
    world.add("marker").await;
    let cursor = a.next().await.id.unwrap();
    world.add("secret one").await;
    world.add("secret two").await;
    // A resumes and gets what it missed; B, from the same cursor, gets none of it.
    let mut a_again = world.open(TOKEN_A, Some(&cursor)).await;
    let missed: Vec<_> = vec![a_again.next().await.title, a_again.next().await.title];
    assert_eq!(missed, ["secret one", "secret two"]);
    let mut b = world.open(TOKEN_B, Some(&cursor)).await;
    b.silent().await;
    // And it is still silent for what comes live.
    world.add("secret three").await;
    b.silent().await;
}

#[tokio::test]
async fn after_sharing_the_user_gets_resync_and_then_the_events() {
    let world = world();
    let mut b = world.open(TOKEN_B, None).await;
    world.add("before").await;
    b.silent().await;
    world.share();
    assert_eq!(b.next().await.name, "resync");
    world.add("after").await;
    let seen = b.next().await;
    assert_eq!(
        (seen.name.as_str(), seen.title.as_str()),
        ("task_created", "after")
    );
}

#[tokio::test]
async fn the_membership_of_another_user_does_not_resync_this_one() {
    let world = world();
    let mut a = world.open(TOKEN_A, None).await;
    world.share();
    a.silent().await;
    world.add("still live").await;
    assert_eq!(a.next().await.title, "still live");
}

#[tokio::test]
async fn a_user_resuming_after_sharing_gets_what_they_missed_in_the_project() {
    let world = world();
    let mut a = world.open(TOKEN_A, None).await;
    world.add("marker").await;
    let cursor = a.next().await.id.unwrap();
    world.add("missed").await;
    add_member(&world.path, &world.project, world.second);
    let mut b = world.open(TOKEN_B, Some(&cursor)).await;
    assert_eq!(b.next().await.title, "missed");
}

#[tokio::test]
async fn a_project_made_while_the_stream_is_open_is_seen_by_its_owner_and_nobody_else() {
    let world = world();
    let mut a = world.open(TOKEN_A, None).await;
    let mut b = world.open(TOKEN_B, None).await;
    let body = json!({
        "key": "forgejo/xleon/new", "name": "new", "kind": "git",
        "root": "/src/new", "machine": "laptop",
    });
    let req = Request::post("/projects/resolve")
        .header(CLIENT_HEADER, "test")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN_B}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = world.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let project = serde_json::from_slice::<Value>(&bytes).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let req = Request::post("/tasks")
        .header(CLIENT_HEADER, "test")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN_B}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "project_id": project, "title": "mine" }).to_string(),
        ))
        .unwrap();
    let res = world.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    assert_eq!(b.next().await.title, "mine");
    a.silent().await;
}
