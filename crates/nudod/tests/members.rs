//! Project members: the owner shares a project and removes a member, a member leaves, and
//! what each of them reaches follows at once, on the routes and on an open `/events` stream.
//! Requests go straight to the router, no sockets involved.

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use nudo_core::Store;
use nudo_core::api::{CLIENT_HEADER, CURSOR_HEADER};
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
    dir: tempfile::TempDir,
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
        .resolve_project(&identity("forgejo/xleon/foo"), "laptop")
        .unwrap()
        .id
        .to_string();
    let state = AppState::new(store, None);
    World {
        app: router(state).layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0)))),
        admin,
        second,
        third,
        project,
        dir,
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

    /// Invites `user`, who accepts if they were not a member yet. Answers what the owner got.
    async fn share(&self, token: &str, user: Uuid) -> (StatusCode, Value) {
        let answer = self.invite(token, user).await;
        if answer.0 == StatusCode::CREATED {
            let token = if user == self.second {
                TOKEN_B
            } else {
                TOKEN_C
            };
            assert_eq!(self.accept(token).await.0, StatusCode::OK);
        }
        answer
    }

    /// Accepts the only invitation of `token`, with the keys it shows.
    async fn accept(&self, token: &str) -> (StatusCode, Value) {
        let (_, shown) = self.send("GET", "/invitations", token, None).await;
        let uri = format!("/invitations/{}/accept", self.project);
        let keys = shown[0]["keys"].as_array().cloned().unwrap_or_default();
        let body = json!({ "keys": keys });
        self.send("POST", &uri, token, Some(body)).await
    }

    async fn invite(&self, token: &str, user: Uuid) -> (StatusCode, Value) {
        let uri = format!("/projects/{}/members", self.project);
        self.send(
            "POST",
            &uri,
            token,
            Some(json!({ "user_id": user, "role": "editor" })),
        )
        .await
    }

    async fn unshare(&self, token: &str, user: Uuid) -> (StatusCode, Value) {
        let uri = format!("/projects/{}/members/{user}", self.project);
        self.send("DELETE", &uri, token, None).await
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
        let head = res
            .headers()
            .get(CURSOR_HEADER)
            .map(|value| value.to_str().unwrap().to_string())
            .unwrap_or_default();
        Stream {
            body: res.into_body(),
            buf: String::new(),
            head,
        }
    }
}

struct Stream {
    body: Body,
    buf: String,
    /// The newest event of the log when it opened, empty if there was none.
    head: String,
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

    async fn silent(&mut self) {
        assert_eq!(self.next_within(Duration::from_millis(300)).await, None);
    }
}

#[tokio::test]
async fn a_member_sees_the_project_and_its_tasks() {
    let w = world();
    assert_eq!(w.add_task(TOKEN_A, "before").await, StatusCode::CREATED);
    assert_eq!(w.titles(TOKEN_B).await, Err(StatusCode::NOT_FOUND));
    assert!(!w.project_ids(TOKEN_B).await.contains(&w.project));

    let (status, member) = w.share(TOKEN_A, w.second).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        (member["name"].as_str(), member["role"].as_str()),
        (Some("second"), Some("editor"))
    );

    assert_eq!(w.titles(TOKEN_B).await, Ok(vec!["before".to_string()]));
    assert!(w.project_ids(TOKEN_B).await.contains(&w.project));
    // They write too, and the owner sees it.
    assert_eq!(w.add_task(TOKEN_B, "from b").await, StatusCode::CREATED);
    let mut titles = w.titles(TOKEN_A).await.unwrap();
    titles.sort();
    assert_eq!(titles, ["before", "from b"]);
}

#[tokio::test]
async fn each_user_sees_their_role_and_that_the_project_is_shared() {
    let w = world();
    let role_of = |projects: &Value, project: &str| {
        let found = projects
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == project)
            .cloned();
        found.map(|p| {
            (
                p["role"].as_str().unwrap().to_string(),
                p["shared"].as_bool().unwrap(),
            )
        })
    };
    let (_, before) = w.send("GET", "/projects", TOKEN_A, None).await;
    assert_eq!(role_of(&before, &w.project), Some(("owner".into(), false)));
    w.share(TOKEN_A, w.second).await;
    let (_, a) = w.send("GET", "/projects", TOKEN_A, None).await;
    let (_, b) = w.send("GET", "/projects", TOKEN_B, None).await;
    assert_eq!(role_of(&a, &w.project), Some(("owner".into(), true)));
    assert_eq!(role_of(&b, &w.project), Some(("editor".into(), true)));
}

#[tokio::test]
async fn members_are_listed_for_any_member_and_nobody_else() {
    let w = world();
    let uri = format!("/projects/{}/members", w.project);
    w.share(TOKEN_A, w.second).await;
    for token in [TOKEN_A, TOKEN_B] {
        let (status, members) = w.send("GET", &uri, token, None).await;
        assert_eq!(status, StatusCode::OK);
        let listed: Vec<_> = members
            .as_array()
            .unwrap()
            .iter()
            .map(|m| (m["user_id"].as_str().unwrap(), m["role"].as_str().unwrap()))
            .collect();
        assert_eq!(
            listed,
            [
                (w.admin.to_string().as_str(), "owner"),
                (w.second.to_string().as_str(), "editor")
            ]
        );
    }
    assert_eq!(
        w.send("GET", &uri, TOKEN_C, None).await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn sharing_is_for_the_owner_only() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    // An editor can't share, and says so; someone who can't reach it is told it isn't there.
    let (status, body) = w.share(TOKEN_B, w.third).await;
    assert_eq!(
        (status, body["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("forbidden"))
    );
    assert_eq!(w.share(TOKEN_C, w.third).await.0, StatusCode::NOT_FOUND);
    // Nor can an editor remove another member or the owner.
    w.share(TOKEN_A, w.third).await;
    assert_eq!(w.unshare(TOKEN_B, w.third).await.0, StatusCode::FORBIDDEN);
    assert_eq!(w.unshare(TOKEN_B, w.admin).await.0, StatusCode::FORBIDDEN);
    assert_eq!(w.titles(TOKEN_C).await, Ok(vec![]));
}

#[tokio::test]
async fn sharing_again_changes_nothing_and_the_inbox_and_owners_are_refused() {
    let w = world();
    assert_eq!(w.share(TOKEN_A, w.second).await.0, StatusCode::CREATED);
    assert_eq!(w.share(TOKEN_A, w.second).await.0, StatusCode::OK);
    let uri = format!("/projects/{}/members", w.project);
    let owner = json!({ "user_id": w.third, "role": "owner" });
    assert_eq!(
        w.send("POST", &uri, TOKEN_A, Some(owner)).await.0,
        StatusCode::BAD_REQUEST
    );
    let unknown = json!({ "user_id": Uuid::now_v7(), "role": "editor" });
    assert_eq!(
        w.send("POST", &uri, TOKEN_A, Some(unknown)).await.0,
        StatusCode::NOT_FOUND
    );
    let (_, inbox) = w.send("GET", "/projects/inbox", TOKEN_A, None).await;
    let uri = format!("/projects/{}/members", inbox["id"].as_str().unwrap());
    let body = json!({ "user_id": w.second, "role": "editor" });
    assert_eq!(
        w.send("POST", &uri, TOKEN_A, Some(body)).await.0,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn a_key_clash_is_told_to_the_invited_user_and_not_to_the_owner() {
    let w = world();
    // B has a project of their own with the same key.
    let body = json!({
        "key": "forgejo/xleon/foo", "name": "foo", "kind": "git",
        "root": "/src/other-foo", "machine": "laptop",
    });
    assert_eq!(
        w.send("POST", "/projects/resolve", TOKEN_B, Some(body))
            .await
            .0,
        StatusCode::OK
    );
    // The owner gets the answer they get for anyone; only B learns of the clash.
    let (status, member) = w.invite(TOKEN_A, w.second).await;
    assert_eq!(
        (status, member["pending"].as_bool()),
        (StatusCode::CREATED, Some(true))
    );
    let (status, body) = w.accept(TOKEN_B).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"].as_str(), Some("key_taken"));
    assert_eq!(w.titles(TOKEN_B).await, Err(StatusCode::NOT_FOUND));
}

#[tokio::test]
async fn a_member_can_leave_but_the_owner_cannot() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    assert_eq!(w.unshare(TOKEN_A, w.admin).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(w.unshare(TOKEN_B, w.second).await.0, StatusCode::NO_CONTENT);
    assert_eq!(w.titles(TOKEN_B).await, Err(StatusCode::NOT_FOUND));
    assert_eq!(w.titles(TOKEN_A).await, Ok(vec![]));
    // Leaving again: they no longer reach it.
    assert_eq!(w.unshare(TOKEN_B, w.second).await.0, StatusCode::NOT_FOUND);
    // The owner removing someone who is not a member.
    assert_eq!(w.unshare(TOKEN_A, w.third).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_member_gets_the_project_live_on_events() {
    let w = world();
    let mut a = w.open(TOKEN_A).await;
    let mut b = w.open(TOKEN_B).await;
    w.add_task(TOKEN_A, "hidden").await;
    assert_eq!(a.next().await.name, "task_created");
    b.silent().await;

    w.invite(TOKEN_A, w.second).await;
    // The owner's list of members changed; B's client reads its invitations again.
    let updated = a.next().await;
    assert_eq!(updated.data["project"]["shared"], false);
    assert_eq!(b.next().await.name, "resync");
    w.add_task(TOKEN_A, "still hidden").await;
    assert_eq!(a.next().await.name, "task_created");
    b.silent().await;

    w.accept(TOKEN_B).await;
    // The owner hears that the project is shared now; the new member, to resync.
    let updated = a.next().await;
    assert_eq!(updated.name, "project_updated");
    assert_eq!(updated.data["project"]["shared"], true);
    assert_eq!(updated.data["project"]["role"], "owner");
    assert_eq!(b.next().await.name, "resync");

    w.add_task(TOKEN_A, "visible").await;
    let seen = b.next().await;
    assert_eq!(
        (seen.name.as_str(), seen.data["task"]["title"].as_str()),
        ("task_created", Some("visible"))
    );
    w.add_task(TOKEN_B, "from b").await;
    assert_eq!(a.next().await.name, "task_created");
    assert_eq!(a.next().await.data["task"]["title"], "from b");
}

#[tokio::test]
async fn an_unshared_member_loses_access_at_once_including_on_an_open_stream() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let mut a = w.open(TOKEN_A).await;
    let mut b = w.open(TOKEN_B).await;
    w.add_task(TOKEN_A, "shared").await;
    assert_eq!(a.next().await.name, "task_created");
    assert_eq!(b.next().await.name, "task_created");

    assert_eq!(w.unshare(TOKEN_A, w.second).await.0, StatusCode::NO_CONTENT);
    assert_eq!(w.titles(TOKEN_B).await, Err(StatusCode::NOT_FOUND));
    assert!(!w.project_ids(TOKEN_B).await.contains(&w.project));
    assert_eq!(w.add_task(TOKEN_B, "no").await, StatusCode::NOT_FOUND);

    // The owner is told that the project is not shared any more.
    let updated = a.next().await;
    assert_eq!(updated.name, "project_updated");
    assert_eq!(updated.data["project"]["shared"], false);
    // The removed member's stream resyncs and then hears nothing of the project.
    assert_eq!(b.next().await.name, "resync");
    w.add_task(TOKEN_A, "after").await;
    assert_eq!(a.next().await.data["task"]["title"], "after");
    b.silent().await;
}

#[tokio::test]
async fn a_member_who_leaves_stops_hearing_of_the_project() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let mut b = w.open(TOKEN_B).await;
    assert_eq!(w.unshare(TOKEN_B, w.second).await.0, StatusCode::NO_CONTENT);
    assert_eq!(b.next().await.name, "resync");
    w.add_task(TOKEN_A, "after").await;
    b.silent().await;
}

/// The owner renames the project.
async fn rename(w: &World, name: &str) {
    let uri = format!("/projects/{}", w.project);
    let (status, _) = w
        .send("PATCH", &uri, TOKEN_A, Some(json!({ "name": name })))
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn an_editor_hears_of_the_project_with_their_own_role_live_and_replayed() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let mut a = w.open(TOKEN_A).await;
    let mut b = w.open(TOKEN_B).await;
    w.add_task(TOKEN_A, "marker").await;
    let cursor = a.next().await.id.unwrap();
    assert_eq!(b.next().await.name, "task_created");
    rename(&w, "renamed").await;
    let live = b.next().await;
    assert_eq!(live.name, "project_updated");
    assert_eq!(live.data["project"]["role"], "editor");
    assert_eq!(a.next().await.data["project"]["role"], "owner");

    // Resuming from the marker replays the rename, and says editor as well.
    let mut again = w.open_from(TOKEN_B, Some(&cursor)).await;
    let replayed = again.next().await;
    assert_eq!(replayed.name, "project_updated");
    assert_eq!(replayed.data["project"]["role"], "editor");
}

#[tokio::test]
async fn an_editor_gets_their_role_from_the_routes_that_answer_with_a_project() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let body = json!({
        "key": "forgejo/xleon/foo", "name": "foo", "kind": "git",
        "root": "/src/forgejo/xleon/foo", "machine": "laptop",
    });
    let (status, project) = w
        .send("POST", "/projects/resolve", TOKEN_B, Some(body))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(project["id"], w.project.as_str());
    assert_eq!(project["role"], "editor");
    assert_eq!(project["shared"], true);
}

#[tokio::test]
async fn an_invitation_is_only_for_the_invited_user_who_can_decline_it() {
    let w = world();
    w.invite(TOKEN_A, w.second).await;
    let uri = format!("/invitations/{}", w.project);
    for token in [TOKEN_A, TOKEN_C] {
        let (_, none) = w.send("GET", "/invitations", token, None).await;
        assert_eq!(none, json!([]));
        assert_eq!(
            w.send("DELETE", &uri, token, None).await.0,
            StatusCode::NOT_FOUND
        );
    }
    let (_, shown) = w.send("GET", "/invitations", TOKEN_B, None).await;
    assert_eq!(shown[0]["invited_by"], "admin");
    assert_eq!(w.titles(TOKEN_B).await, Err(StatusCode::NOT_FOUND));
    assert_eq!(
        w.send("DELETE", &uri, TOKEN_B, None).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(w.accept(TOKEN_B).await.0, StatusCode::NOT_FOUND);
    assert_eq!(w.titles(TOKEN_B).await, Err(StatusCode::NOT_FOUND));
}

#[tokio::test]
async fn deleting_a_project_tells_whoever_was_invited_to_it() {
    let w = world();
    w.invite(TOKEN_A, w.second).await;
    let mut b = w.open(TOKEN_B).await;
    let uri = format!("/projects/{}", w.project);
    let (status, _) = w.send("DELETE", &uri, TOKEN_A, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(b.next().await.name, "resync");
    let (_, none) = w.send("GET", "/invitations", TOKEN_B, None).await;
    assert_eq!(none, json!([]));
}

impl World {
    /// Adds a task as the admin, and answers its id.
    async fn task_in(&self, project: &str, title: &str) -> String {
        let body = json!({ "project_id": project, "title": title });
        let (status, task) = self.send("POST", "/tasks", TOKEN_A, Some(body)).await;
        assert_eq!(status, StatusCode::CREATED);
        task["id"].as_str().unwrap().to_string()
    }

    /// A project of the admin that nobody else reaches.
    async fn private_project(&self) -> String {
        let body = json!({
            "key": "forgejo/xleon/private", "name": "private", "kind": "git",
            "root": "/src/private", "machine": "laptop",
        });
        let (_, project) = self
            .send("POST", "/projects/resolve", TOKEN_A, Some(body))
            .await;
        project["id"].as_str().unwrap().to_string()
    }

    async fn patch(&self, task: &str, body: Value) {
        let uri = format!("/tasks/{task}");
        let (status, _) = self.send("PATCH", &uri, TOKEN_A, Some(body)).await;
        assert_eq!(status, StatusCode::OK);
    }
}

#[tokio::test]
async fn a_dependency_on_a_project_the_user_does_not_reach_is_hidden_from_them() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let private = w.private_project().await;
    let hidden = w.task_in(&private, "secret plan").await;
    let seen = w.task_in(&w.project, "visible").await;
    let mut b = w.open(TOKEN_B).await;
    let uri = format!("/tasks/{seen}/dependencies");
    let body = json!({ "depends_on": hidden });
    let (status, mine) = w.send("POST", &uri, TOKEN_A, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(mine["depends_on"][0]["title"], "secret plan");
    assert_eq!(mine["blocked"], true);

    let live = b.next().await;
    assert_eq!(live.data["task"]["depends_on"], json!([]));

    let one = format!("/tasks/{seen}");
    let lists = [
        "/tasks".to_string(),
        "/tasks?unblocked=true".to_string(),
        "/search?q=visible".to_string(),
        format!("/search?q={}", &seen[seen.len() - 6..]),
    ];
    let mut answers = Vec::new();
    for uri in &lists {
        let (status, tasks) = w.send("GET", uri, TOKEN_B, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        let tasks = tasks.as_array().unwrap().clone();
        assert_eq!(tasks.len(), 1, "{uri}");
        answers.extend(tasks);
    }
    answers.push(w.send("GET", &one, TOKEN_B, None).await.1);
    for (method, uri, body) in [
        (
            "PATCH",
            one.clone(),
            Some(json!({ "title": "visible too" })),
        ),
        ("POST", format!("{one}/complete"), None),
        ("POST", format!("{one}/uncomplete"), None),
    ] {
        let (status, task) = w.send(method, &uri, TOKEN_B, body).await;
        assert_eq!(status, StatusCode::OK, "{method} {uri}");
        answers.push(task);
    }
    for answer in answers {
        assert!(!answer.to_string().contains("secret plan"), "{answer}");
        assert!(!answer.to_string().contains(&hidden), "{answer}");
    }
    // Whoever reaches both still sees it, and that it blocks.
    let (_, mine) = w.send("GET", &one, TOKEN_A, None).await;
    assert_eq!(mine["blocked"], true);
    let (_, free) = w.send("GET", "/tasks?unblocked=true", TOKEN_A, None).await;
    let ids: Vec<_> = free.as_array().unwrap().iter().map(|t| &t["id"]).collect();
    assert_eq!(ids, [hidden.as_str()]);
}

#[tokio::test]
async fn a_task_that_leaves_for_a_private_project_is_deleted_for_the_other_members() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let private = w.private_project().await;
    let mut a = w.open(TOKEN_A).await;
    let mut b = w.open(TOKEN_B).await;
    let task = w.task_in(&w.project, "moves").await;
    let cursor = b.next().await.id.unwrap();
    assert_eq!(a.next().await.name, "task_created");
    let comment = json!({ "body_md": "a comment", "author": "a" });
    let uri = format!("/tasks/{task}/comments");
    w.send("POST", &uri, TOKEN_A, Some(comment)).await;
    for stream in [&mut a, &mut b] {
        assert_eq!(stream.next().await.name, "task_updated");
        assert_eq!(stream.next().await.name, "comment_added");
    }

    w.patch(&task, json!({ "project_id": private })).await;
    w.patch(&task, json!({ "title": "secret now" })).await;

    // Live: gone for B, and only a change for A, who reaches both projects.
    let gone = b.next().await;
    assert_eq!(gone.name, "task_deleted");
    assert_eq!(gone.data["id"], task.as_str());
    assert_eq!(gone.data["project_id"], w.project.as_str());
    b.silent().await;
    assert_eq!(a.next().await.data["task"]["project_id"], private.as_str());
    assert_eq!(a.next().await.data["task"]["title"], "secret now");

    // Replayed from before the move: the same, without the comment.
    let mut again = w.open_from(TOKEN_B, Some(&cursor)).await;
    let gone = again.next().await;
    assert_eq!(gone.name, "task_deleted");
    assert_eq!(gone.data["project_id"], w.project.as_str());
    again.silent().await;
    let mut again = w.open_from(TOKEN_A, Some(&cursor)).await;
    let mut names = [again.next().await.name, again.next().await.name];
    names.sort();
    assert_eq!(names, ["comment_added", "task_updated"]);
    again.silent().await;
}

#[tokio::test]
async fn a_subtask_that_left_with_its_parent_is_not_replayed_with_what_it_says_now() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let private = w.private_project().await;
    let mut b = w.open(TOKEN_B).await;
    let parent = w.task_in(&w.project, "parent").await;
    let cursor = b.next().await.id.unwrap();
    let body = json!({ "project_id": w.project, "title": "child", "parent_id": parent });
    w.send("POST", "/tasks", TOKEN_A, Some(body)).await;
    w.patch(&parent, json!({ "project_id": private })).await;

    // The child has no event of its own for the move, only the one of its creation.
    let mut again = w.open_from(TOKEN_B, Some(&cursor)).await;
    for _ in 0..2 {
        assert_eq!(again.next().await.name, "task_deleted");
    }
    again.silent().await;
}

#[tokio::test]
async fn a_member_removed_during_a_replay_gets_nothing_more_of_it() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let mut b = w.open(TOKEN_B).await;
    w.add_task(TOKEN_A, "marker").await;
    let cursor = b.next().await.id.unwrap();
    for n in 0..3 {
        w.add_task(TOKEN_A, &format!("task {n}")).await;
    }
    let mut again = w.open_from(TOKEN_B, Some(&cursor)).await;
    // The first one is read, so the rest of its page is queued.
    assert_eq!(again.next().await.name, "task_created");
    w.unshare(TOKEN_A, w.second).await;
    assert_eq!(again.next().await.name, "resync");
    again.silent().await;
}

#[tokio::test]
async fn the_past_notes_of_a_task_stay_with_whoever_reached_them() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let private = w.private_project().await;
    let task = w.task_in(&private, "a task").await;
    w.patch(&task, json!({ "notes_md": "a secret" })).await;
    w.patch(&task, json!({ "notes_md": "clean" })).await;
    w.patch(&task, json!({ "project_id": w.project })).await;
    w.patch(&task, json!({ "notes_md": "shared" })).await;

    let uri = format!("/tasks/{task}/notes/history");
    let history = async |token| {
        let (status, versions) = w.send("GET", &uri, token, None).await;
        assert_eq!(status, StatusCode::OK);
        let versions = versions.as_array().unwrap().clone();
        let notes: Vec<_> = versions.iter().map(|v| v["notes_md"].clone()).collect();
        notes
    };
    assert_eq!(history(TOKEN_A).await, ["clean", "a secret"]);
    assert_eq!(history(TOKEN_B).await, ["clean"]);
    let uri = format!("/projects/{private}");
    let (status, _) = w.send("DELETE", &uri, TOKEN_A, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(history(TOKEN_A).await, ["clean", "a secret"]);
    assert_eq!(history(TOKEN_B).await, ["clean"]);
}

#[tokio::test]
async fn a_comment_is_edited_by_its_author_and_deleted_by_them_or_the_owner() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let task = w.task_in(&w.project, "a task").await;
    let comment = async |token| {
        // Signed alike: the account decides, not the name.
        let body = json!({ "body_md": "mine", "author": "sam" });
        let uri = format!("/tasks/{task}/comments");
        let (status, comment) = w.send("POST", &uri, token, Some(body)).await;
        assert_eq!(status, StatusCode::CREATED, "{comment}");
        format!("/comments/{}", comment["id"].as_str().unwrap())
    };
    let (of_owner, of_editor) = (comment(TOKEN_A).await, comment(TOKEN_B).await);
    let edit = json!({ "body_md": "changed" });
    for (uri, token, expected) in [
        (&of_owner, TOKEN_A, StatusCode::OK),
        (&of_editor, TOKEN_B, StatusCode::OK),
        (&of_owner, TOKEN_B, StatusCode::FORBIDDEN),
        (&of_editor, TOKEN_A, StatusCode::FORBIDDEN),
    ] {
        let (status, body) = w.send("PATCH", uri, token, Some(edit.clone())).await;
        assert_eq!(status, expected, "{body}");
    }
    let (status, body) = w.send("DELETE", &of_owner, TOKEN_B, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "forbidden");
    let (status, _) = w.send("DELETE", &of_editor, TOKEN_A, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let private = w.private_project().await;
    let hidden = w.task_in(&private, "hidden").await;
    let uri = format!("/tasks/{hidden}/comments");
    let body = json!({ "body_md": "x", "author": "sam" });
    let (_, hidden) = w.send("POST", &uri, TOKEN_A, Some(body)).await;
    let uri = format!("/comments/{}", hidden["id"].as_str().unwrap());
    let (status, _) = w.send("PATCH", &uri, TOKEN_B, Some(edit)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_editor_moves_only_their_own_path_and_only_the_owner_moves_the_key() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let uri = |route: &str| format!("/projects/{}/{route}", w.project);
    let key = "forgejo/xleon/foo";
    let root = format!("/src/{key}");
    let link = json!({ "machine": "desk", "path": "/b/foo" });
    let (status, _) = w.send("POST", &uri("paths"), TOKEN_B, Some(link)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let travel = |machine: &str, from: &str, to: &str| {
        Some(json!({ "machine": machine, "from": from, "to": to }))
    };

    // The owner's path is not the editor's to move, and whoever is not a member finds nothing.
    let onto = travel("laptop", &root, "/elsewhere");
    for token in [TOKEN_B, TOKEN_C] {
        let (status, err) = w.send("POST", &uri("move"), token, onto.clone()).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{err}");
        assert_eq!(err["code"], "not_found");
    }

    let body = travel("desk", "/b/foo", "/b/moved");
    let (status, moved) = w.send("POST", &uri("move"), TOKEN_B, body).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(moved["key"], key);
    let paths = async |token: &str, machine: &str| {
        let uri = format!("/projects/paths?machine={machine}");
        w.send("GET", &uri, token, None).await.1
    };
    let at = |path: &str| json!([{ "project_id": w.project, "path": path }]);
    assert_eq!(paths(TOKEN_B, "desk").await, at("/b/moved"));
    assert_eq!(paths(TOKEN_A, "laptop").await, at(&root));
    assert_eq!(paths(TOKEN_A, "desk").await, json!([]));
}

/// A cursor of `token` from before what the test does next: the event of a task it adds.
async fn cursor_of(w: &World, token: &str) -> String {
    let mut live = w.open(token).await;
    assert_eq!(w.add_task(TOKEN_A, "marker").await, StatusCode::CREATED);
    live.next().await.id.unwrap()
}

/// Resuming from `cursor`, `token` is told to reload and nothing else, and resuming again
/// from where the log then was, nothing at all.
async fn resyncs_once(w: &World, token: &str, cursor: &str) {
    let mut resumed = w.open_from(token, Some(cursor)).await;
    assert_eq!(resumed.next().await.name, "resync");
    resumed.silent().await;
    let head = resumed.head.clone();
    w.open_from(token, Some(&head)).await.silent().await;
}

/// The names of what `token` gets when resuming from `cursor`.
async fn replayed(w: &World, token: &str, cursor: &str) -> Vec<String> {
    let mut resumed = w.open_from(token, Some(cursor)).await;
    let mut names = Vec::new();
    while let Some(message) = resumed.next_within(Duration::from_millis(300)).await {
        names.push(message.name);
    }
    names
}

#[tokio::test]
async fn a_user_removed_while_away_is_told_to_reload_and_nobody_else_is() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    w.share(TOKEN_A, w.third).await;
    let cursor = cursor_of(&w, TOKEN_B).await;
    w.unshare(TOKEN_A, w.second).await;
    resyncs_once(&w, TOKEN_B, &cursor).await;
    assert_eq!(replayed(&w, TOKEN_A, &cursor).await, ["project_updated"]);
    assert_eq!(replayed(&w, TOKEN_C, &cursor).await, ["project_updated"]);
}

#[tokio::test]
async fn a_user_who_left_from_another_device_is_told_to_reload() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let cursor = cursor_of(&w, TOKEN_B).await;
    w.unshare(TOKEN_B, w.second).await;
    resyncs_once(&w, TOKEN_B, &cursor).await;
    assert_eq!(replayed(&w, TOKEN_C, &cursor).await, Vec::<String>::new());
}

#[tokio::test]
async fn an_invitation_made_and_declined_while_away_is_told_to_reload() {
    let w = world();
    let cursor = cursor_of(&w, TOKEN_A).await;
    w.invite(TOKEN_A, w.second).await;
    resyncs_once(&w, TOKEN_B, &cursor).await;
    let cursor = cursor_of(&w, TOKEN_A).await;
    let uri = format!("/invitations/{}", w.project);
    let (status, _) = w.send("DELETE", &uri, TOKEN_B, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    resyncs_once(&w, TOKEN_B, &cursor).await;
}

#[tokio::test]
async fn a_project_deleted_while_away_is_told_to_reload_to_all_who_had_it() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let cursor = cursor_of(&w, TOKEN_B).await;
    let uri = format!("/projects/{}", w.project);
    let (status, _) = w.send("DELETE", &uri, TOKEN_A, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    resyncs_once(&w, TOKEN_A, &cursor).await;
    resyncs_once(&w, TOKEN_B, &cursor).await;
    assert_eq!(replayed(&w, TOKEN_C, &cursor).await, Vec::<String>::new());
}

#[tokio::test]
async fn a_project_deleted_while_a_stream_lags_is_told_to_reload() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let mut a = w.open(TOKEN_A).await;
    let mut b = w.open(TOKEN_B).await;
    // With the deletion, more than the 256 events the channel keeps, while nothing is read.
    for n in 0..300 {
        w.add_task(TOKEN_A, &format!("task {n}")).await;
    }
    let uri = format!("/projects/{}", w.project);
    let (status, _) = w.send("DELETE", &uri, TOKEN_A, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    for stream in [&mut a, &mut b] {
        assert_eq!(stream.next().await.name, "resync");
        stream.silent().await;
    }
}

/// Asks for a project with `id` and answers the status.
async fn recreate(w: &World, token: &str, id: &str) -> StatusCode {
    let body = json!({ "id": id, "name": "again" });
    w.send("POST", "/projects", token, Some(body)).await.0
}

async fn delete(w: &World, id: &str) {
    let uri = format!("/projects/{id}");
    let (status, _) = w.send("DELETE", &uri, TOKEN_A, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn a_former_member_hears_nothing_under_the_id_of_a_deleted_project() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let mut b = w.open(TOKEN_B).await;
    delete(&w, &w.project).await;
    assert_eq!(b.next().await.name, "project_deleted");

    assert_eq!(
        recreate(&w, TOKEN_A, &w.project).await,
        StatusCode::NOT_FOUND
    );
    b.silent().await;
}

#[tokio::test]
async fn a_stream_forgets_a_deleted_project_whatever_is_left_in_the_log() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let mut b = w.open(TOKEN_B).await;
    delete(&w, &w.project).await;
    assert_eq!(b.next().await.name, "project_deleted");

    // As after the log is pruned: the server no longer knows the id was used.
    let db = rusqlite::Connection::open(w.dir.path().join("nudo.db")).unwrap();
    db.execute("DELETE FROM events", []).unwrap();
    assert_eq!(recreate(&w, TOKEN_A, &w.project).await, StatusCode::CREATED);
    w.add_task(TOKEN_A, "secret").await;
    b.silent().await;
}

#[tokio::test]
async fn what_is_queued_of_a_deleted_project_is_not_given_to_who_asks_for_its_id() {
    let w = world();
    let mut b = w.open(TOKEN_B).await;
    w.add_task(TOKEN_A, "secret").await;
    delete(&w, &w.project).await;

    assert_eq!(
        recreate(&w, TOKEN_B, &w.project).await,
        StatusCode::NOT_FOUND
    );
    b.silent().await;
}

#[tokio::test]
async fn the_past_notes_of_a_deleted_project_stay_with_its_owner() {
    let w = world();
    w.share(TOKEN_A, w.second).await;
    let private = w.private_project().await;
    let task = w.task_in(&private, "a task").await;
    w.patch(&task, json!({ "notes_md": "a secret" })).await;
    w.patch(&task, json!({ "notes_md": "clean" })).await;
    w.patch(&task, json!({ "project_id": w.project })).await;
    delete(&w, &private).await;

    assert_eq!(recreate(&w, TOKEN_B, &private).await, StatusCode::NOT_FOUND);
    let uri = format!("/tasks/{task}/notes/history");
    let (_, theirs) = w.send("GET", &uri, TOKEN_B, None).await;
    assert!(!theirs.to_string().contains("a secret"), "{theirs}");
    let (_, owners) = w.send("GET", &uri, TOKEN_A, None).await;
    assert!(owners.to_string().contains("a secret"), "{owners}");
}

#[tokio::test]
async fn a_stream_not_read_for_longer_than_the_log_is_kept_is_told_to_reload() {
    let w = world();
    let mut b = w.open(TOKEN_B).await;
    w.add_task(TOKEN_A, "secret").await;
    delete(&w, &w.project).await;

    // Eight days pass with the stream not read, and fewer writes than its channel holds,
    // enough to prune the log.
    let db = rusqlite::Connection::open(w.dir.path().join("nudo.db")).unwrap();
    db.execute("UPDATE events SET at = at - 8 * 24 * 3600 * 1000", [])
        .unwrap();
    let other = w.private_project().await;
    for n in 0..100 {
        w.task_in(&other, &format!("task {n}")).await;
    }
    assert_eq!(recreate(&w, TOKEN_B, &w.project).await, StatusCode::CREATED);

    assert_eq!(b.next().await.name, "resync");
    b.silent().await;
}

#[tokio::test]
async fn a_stream_hears_a_project_made_after_it_opened_without_a_reload() {
    let w = world();
    let mut b = w.open(TOKEN_B).await;
    let id = Uuid::now_v7().to_string();
    assert_eq!(recreate(&w, TOKEN_B, &id).await, StatusCode::CREATED);
    let task = json!({ "project_id": id, "title": "milk" });
    w.send("POST", "/tasks", TOKEN_B, Some(task)).await;

    assert_eq!(b.next().await.name, "project_updated");
    assert_eq!(b.next().await.name, "task_created");
    b.silent().await;
}

// A list is a `dir` project without paths, made with `POST /projects`.
#[tokio::test]
async fn a_list_is_shared_renamed_given_stages_and_deleted_like_any_project() {
    let mut world = world();
    let body = json!({ "id": Uuid::now_v7(), "name": "Groceries" });
    let (status, list) = world.send("POST", "/projects", TOKEN_A, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{list}");
    world.project = list["id"].as_str().unwrap().into();
    let uri = format!("/projects/{}", world.project);

    let (status, _) = world.share(TOKEN_A, world.second).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(world.add_task(TOKEN_B, "milk").await, StatusCode::CREATED);

    let body = json!({ "name": "Food" });
    let (status, renamed) = world.send("PATCH", &uri, TOKEN_A, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{renamed}");
    assert_eq!(renamed["name"], "Food");

    let stages: Vec<Value> = ["open", "needs-input", "buy"]
        .iter()
        .map(|id| json!({ "id": id, "color": "5fafff", "tone": "blue", "blink": false }))
        .collect();
    let body = json!({ "stages": stages });
    let (status, set) = world
        .send("PUT", &format!("{uri}/stages"), TOKEN_A, Some(body))
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");

    let (_, seen) = world.send("GET", "/projects", TOKEN_B, None).await;
    let mine = seen
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == world.project.as_str())
        .unwrap();
    assert_eq!(mine["name"], "Food");
    assert_eq!(mine["shared"], true);
    assert_eq!(mine["open_tasks"], 1);
    assert_eq!(mine["stages"].as_array().unwrap().len(), 3);

    assert!(world.unshare(TOKEN_B, world.second).await.0.is_success());
    let (status, body) = world.send("DELETE", &uri, TOKEN_A, None).await;
    assert!(status.is_success(), "{body}");
    let (_, left) = world.send("GET", "/projects", TOKEN_A, None).await;
    assert!(
        left.as_array()
            .unwrap()
            .iter()
            .all(|p| p["id"] != world.project.as_str())
    );
}
