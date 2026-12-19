//! `/events` resumed from `Last-Event-ID`: the replay of what a client missed, summarised and
//! in pages, and the catching up of a subscriber that falls behind. Requests go straight to the
//! router, no sockets involved.

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use nudo_core::Store;
use nudo_core::api::{CLIENT_HEADER, CURSOR_HEADER, RESUMABLE_HEADER};
use nudod::{AppState, router};
use serde_json::{Value, json};
use tower::ServiceExt;

fn app() -> Router {
    router(AppState::new(Store::open_in_memory().unwrap(), None))
        .layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 0))))
}

async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(CLIENT_HEADER, "test");
    let body = match body {
        Some(json) => {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, value)
}

async fn inbox(app: &Router) -> String {
    let (_, inbox) = call(app, "GET", "/projects/inbox", None).await;
    inbox["id"].as_str().unwrap().to_string()
}

async fn add(app: &Router, project: &str, title: &str) -> Value {
    let body = json!({ "project_id": project, "title": title });
    let (status, task) = call(app, "POST", "/tasks", Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
    task
}

/// One message of the stream.
#[derive(Debug, Clone)]
struct Message {
    name: String,
    id: Option<String>,
    data: Value,
}

impl Message {
    fn seq(&self) -> u64 {
        self.id
            .as_ref()
            .unwrap()
            .split('.')
            .next()
            .unwrap()
            .parse()
            .unwrap()
    }

    fn title(&self) -> &str {
        self.data["task"]["title"].as_str().unwrap_or_default()
    }
}

struct Stream {
    body: Body,
    buf: String,
    headers: header::HeaderMap,
}

impl Stream {
    async fn open(app: &Router, last_event_id: Option<&str>) -> Self {
        let mut req = Request::get("/events");
        if let Some(id) = last_event_id {
            req = req.header("last-event-id", id);
        }
        let res = app
            .clone()
            .oneshot(req.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        Self {
            headers: res.headers().clone(),
            body: res.into_body(),
            buf: String::new(),
        }
    }

    async fn next(&mut self) -> Message {
        loop {
            while let Some(end) = self.buf.find("\n\n") {
                let block: String = self.buf.drain(..end + 2).collect();
                let field = |prefix| block.lines().find_map(|l| l.strip_prefix(prefix));
                if let (Some(name), Some(data)) = (field("event: "), field("data: ")) {
                    return Message {
                        name: name.to_string(),
                        id: field("id: ").map(String::from),
                        data: serde_json::from_str(data).unwrap(),
                    };
                }
            }
            let frame = tokio::time::timeout(Duration::from_secs(5), self.body.frame())
                .await
                .expect("an event within 5s")
                .expect("the stream is still open")
                .unwrap();
            if let Ok(data) = frame.into_data() {
                self.buf.push_str(std::str::from_utf8(&data).unwrap());
            }
        }
    }

    /// The next `count` messages.
    async fn take(&mut self, count: usize) -> Vec<Message> {
        let mut got = Vec::with_capacity(count);
        for _ in 0..count {
            got.push(self.next().await);
        }
        got
    }
}

/// The cursor of the newest event, read from a live stream while a task is added.
async fn cursor_now(app: &Router, project: &str) -> String {
    let mut live = Stream::open(app, None).await;
    add(app, project, "marker").await;
    live.next().await.id.unwrap()
}

#[tokio::test]
async fn the_stream_says_it_resumes() {
    let app = app();
    let stream = Stream::open(&app, None).await;
    assert_eq!(stream.headers[RESUMABLE_HEADER], "1");
    let stream = Stream::open(&app, Some("nonsense")).await;
    assert_eq!(stream.headers[RESUMABLE_HEADER], "1");
}

#[tokio::test]
async fn the_stream_says_where_the_log_is_when_it_opens() {
    let app = app();
    // Nothing is logged yet.
    let stream = Stream::open(&app, None).await;
    assert!(!stream.headers.contains_key(CURSOR_HEADER));
    let project = inbox(&app).await;
    let first = cursor_now(&app, &project).await;
    for last_event_id in [None, Some(first.as_str()), Some("nonsense")] {
        let stream = Stream::open(&app, last_event_id).await;
        assert_eq!(stream.headers[CURSOR_HEADER], first.as_str());
    }
    add(&app, &project, "newer").await;
    let mut live = Stream::open(&app, Some(&first)).await;
    let newer = live.next().await.id.unwrap();
    assert_ne!(newer, first);
    let stream = Stream::open(&app, None).await;
    assert_eq!(stream.headers[CURSOR_HEADER], newer.as_str());
}

#[tokio::test]
async fn a_gap_of_250_events_arrives_in_pages_and_then_the_stream_goes_on_live() {
    let app = app();
    let project = inbox(&app).await;
    let cursor = cursor_now(&app, &project).await;
    let mut ids = Vec::new();
    for n in 0..250 {
        ids.push(add(&app, &project, &format!("task {n}")).await["id"].clone());
    }
    // Updating a task does not make a second event of it: the replay is compacted.
    for id in ids.iter().take(30) {
        let uri = format!("/tasks/{}", id.as_str().unwrap());
        let (status, _) = call(&app, "PATCH", &uri, Some(json!({ "title": "renamed" }))).await;
        assert_eq!(status, StatusCode::OK);
    }

    let mut stream = Stream::open(&app, Some(&cursor)).await;
    let replayed = stream.take(250).await;
    let mut seen: Vec<&Value> = replayed.iter().map(|m| &m.data["task"]["id"]).collect();
    seen.sort_by_key(|id| id.as_str().unwrap().to_string());
    let mut expected: Vec<&Value> = ids.iter().collect();
    expected.sort_by_key(|id| id.as_str().unwrap().to_string());
    assert_eq!(seen, expected, "one event per task");
    assert!(replayed.iter().all(|m| m.name == "task_created"));
    assert!(replayed.windows(2).all(|w| w[0].seq() < w[1].seq()));
    assert!(replayed.iter().all(|m| m.data.get("session_id").is_none()));

    add(&app, &project, "live").await;
    let live = stream.next().await;
    assert_eq!((live.name.as_str(), live.title()), ("task_created", "live"));
    assert!(live.seq() > replayed.last().unwrap().seq());
}

#[tokio::test]
async fn a_cursor_the_log_does_not_have_gets_resync_and_then_the_stream_goes_on() {
    let app = app();
    let project = inbox(&app).await;
    let cursor = cursor_now(&app, &project).await;
    let (seq, tag) = cursor.split_once('.').unwrap();
    let other_tag = (tag.parse::<u64>().unwrap() + 1) % 4_294_967_296;
    let ahead = (seq.parse::<u64>().unwrap() + 1000).to_string();
    for bad in [
        format!("{seq}.{other_tag}"),
        format!("{ahead}.{tag}"),
        "1.1".to_string(),
        "garbage".to_string(),
        String::new(),
    ] {
        let mut stream = Stream::open(&app, Some(&bad)).await;
        let first = stream.next().await;
        assert_eq!(first.name, "resync", "{bad:?}");
        assert!(first.id.is_none());
        add(&app, &project, "after").await;
        let next = stream.next().await;
        assert_eq!(
            (next.name.as_str(), next.title()),
            ("task_created", "after")
        );
    }
}

#[tokio::test]
async fn writes_during_the_subscription_are_neither_lost_nor_repeated() {
    let app = app();
    let project = inbox(&app).await;
    let cursor = cursor_now(&app, &project).await;
    for n in 0..20 {
        add(&app, &project, &format!("before {n}")).await;
    }
    let writers: Vec<_> = (0..8)
        .map(|w| {
            let (app, project) = (app.clone(), project.clone());
            tokio::spawn(async move {
                for n in 0..25 {
                    add(&app, &project, &format!("w{w} {n}")).await;
                }
            })
        })
        .collect();
    // Opened while the writers run, so the replay and the live part meet in the middle.
    let mut stream = Stream::open(&app, Some(&cursor)).await;
    for writer in writers {
        writer.await.unwrap();
    }
    let mut titles = std::collections::HashSet::new();
    let mut last = 0;
    while titles.len() < 220 {
        let message = stream.next().await;
        assert_eq!(message.name, "task_created");
        assert!(message.seq() > last, "{} after {last}", message.seq());
        last = message.seq();
        assert!(
            titles.insert(message.title().to_string()),
            "{message:?} came twice"
        );
    }
}

#[tokio::test]
async fn a_subscriber_that_falls_behind_catches_up_without_resync() {
    let app = app();
    let project = inbox(&app).await;
    let mut stream = Stream::open(&app, None).await;
    add(&app, &project, "first").await;
    assert_eq!(stream.next().await.title(), "first");
    // More than the 256 events the channel keeps, while the stream is not read.
    for n in 0..300 {
        add(&app, &project, &format!("task {n}")).await;
    }
    let caught_up = stream.take(300).await;
    assert!(caught_up.iter().all(|m| m.name == "task_created"));
    let titles: Vec<&str> = caught_up.iter().map(Message::title).collect();
    let expected: Vec<String> = (0..300).map(|n| format!("task {n}")).collect();
    assert_eq!(titles, expected);
    add(&app, &project, "live").await;
    assert_eq!(stream.next().await.title(), "live");
}

#[tokio::test]
async fn the_replay_says_what_is_now_true_of_what_changed() {
    let app = app();
    let project = inbox(&app).await;
    let cursor = cursor_now(&app, &project).await;

    // Created and deleted within the gap: only the deletion is told.
    let gone = add(&app, &project, "gone").await;
    let gone_id = gone["id"].as_str().unwrap();
    let (status, _) = call(&app, "DELETE", &format!("/tasks/{gone_id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // A comment added and then deleted is not told; one that stays is.
    let task = add(&app, &project, "commented").await;
    let task_id = task["id"].as_str().unwrap();
    let uri = format!("/tasks/{task_id}/comments");
    let (_, removed) = call(&app, "POST", &uri, Some(json!({ "body_md": "removed" }))).await;
    let (status, _) = call(
        &app,
        "DELETE",
        &format!("/comments/{}", removed["id"].as_str().unwrap()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, kept) = call(&app, "POST", &uri, Some(json!({ "body_md": "kept" }))).await;

    let mut stream = Stream::open(&app, Some(&cursor)).await;
    add(&app, &project, "sentinel").await;
    let mut messages = Vec::new();
    loop {
        let message = stream.next().await;
        if message.title() == "sentinel" {
            break;
        }
        messages.push(message);
    }
    let names: Vec<(&str, String)> = messages
        .iter()
        .map(|m| (m.name.as_str(), m.data.to_string()))
        .collect();
    let deleted: Vec<_> = messages
        .iter()
        .filter(|m| m.name == "task_deleted")
        .collect();
    assert_eq!(deleted.len(), 1, "{names:?}");
    assert_eq!(deleted[0].data["id"], gone["id"]);
    assert!(messages.iter().all(|m| m.data["task"]["id"] != gone["id"]));
    let comments: Vec<_> = messages
        .iter()
        .filter(|m| m.name == "comment_added")
        .collect();
    assert_eq!(comments.len(), 1, "{names:?}");
    assert_eq!(comments[0].data["comment"]["id"], kept["id"]);
}

#[tokio::test]
async fn a_stream_without_a_cursor_that_lags_before_its_first_event_catches_up() {
    let app = app();
    let project = inbox(&app).await;
    add(&app, &project, "earlier").await;
    let mut stream = Stream::open(&app, None).await;
    for n in 0..300 {
        add(&app, &project, &format!("task {n}")).await;
    }
    let caught_up = stream.take(300).await;
    let titles: Vec<&str> = caught_up.iter().map(Message::title).collect();
    let expected: Vec<String> = (0..300).map(|n| format!("task {n}")).collect();
    assert_eq!(
        titles, expected,
        "no resync, and nothing from before it opened"
    );
}
