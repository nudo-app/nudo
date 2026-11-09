//! Live updates: a background thread follows the server's `/events` stream and tells
//! the TUI when something changed, reconnecting when the connection drops.

use std::io::{BufRead, BufReader, Read};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use nudo_core::api;
use ureq::Agent;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveEvent {
    Connected,
    Disconnected(Offline),
    /// Something changed on the server; reload. It says nothing about what, which is also
    /// the case for a resync and for the reload after reconnecting.
    Changed,
    /// A task was created, updated or deleted; reload, unless the reload on its way
    /// already shows this session's own write of it.
    Task(TaskChange),
}

/// What happened to one task, as the server announced it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskChange {
    pub id: Uuid,
    pub project_id: Uuid,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Created,
    Updated,
    Deleted,
}

/// Turns an event of the stream into what the TUI cares about. Anything that is not a task
/// event, or does not parse (a newer server's, for one), is just a [`LiveEvent::Changed`].
fn parse_event(name: &str, data: &str) -> LiveEvent {
    let Ok(event) = serde_json::from_str::<api::Event>(data) else {
        return LiveEvent::Changed;
    };
    if event.name() != name {
        return LiveEvent::Changed;
    }
    let (id, project_id, kind) = match event {
        api::Event::TaskCreated { task } => (task.id, task.project_id, ChangeKind::Created),
        api::Event::TaskUpdated { task } => (task.id, task.project_id, ChangeKind::Updated),
        api::Event::TaskDeleted { id, project_id } => (id, project_id, ChangeKind::Deleted),
        _ => return LiveEvent::Changed,
    };
    LiveEvent::Task(TaskChange {
        id,
        project_id,
        kind,
    })
}

/// Why the live connection is down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offline {
    /// The server rejected the token (401).
    Unauthorized,
    /// The server refused access (403).
    Forbidden,
    /// No response at all: connection refused, DNS failure or timeout.
    Unreachable,
    /// Any other non-success status.
    Status(u16),
    /// The stream was open and then closed or went silent.
    Dropped,
}

impl Offline {
    pub fn label(self) -> String {
        match self {
            Offline::Unauthorized => fl!("tui-live-unauthorized"),
            Offline::Forbidden => fl!("tui-live-forbidden"),
            Offline::Unreachable => fl!("tui-live-unreachable"),
            Offline::Status(code) => fl!("tui-live-offline-http", code = code),
            Offline::Dropped => fl!("tui-live-offline"),
        }
    }

    /// Whether retrying soon is pointless: the token only changes with the config.
    fn is_auth(self) -> bool {
        matches!(self, Offline::Unauthorized | Offline::Forbidden)
    }
}

fn reason_for(status: u16) -> Offline {
    match status {
        401 => Offline::Unauthorized,
        403 => Offline::Forbidden,
        code => Offline::Status(code),
    }
}

const RETRY: Duration = Duration::from_secs(3);
/// Rejected requests are retried slowly: they keep failing until the token is fixed.
const AUTH_RETRY: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The server sends a keep-alive every 15 s. A network that vanishes (VPN off, laptop
/// asleep) closes nothing, so a blocked read would wait forever: after this long without
/// a single line the connection is taken as dead.
const SILENCE_LIMIT: Duration = Duration::from_secs(40);

/// The body of an open `/events` stream.
type Stream = Box<dyn Read + Send>;

pub fn spawn(server: String, token: Option<String>) -> Receiver<LiveEvent> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        follow(
            connector(server, token),
            SILENCE_LIMIT,
            std::thread::sleep,
            &tx,
        );
    });
    rx
}

/// Opens the `/events` stream of `server`, each time it is called.
fn connector(server: String, token: Option<String>) -> impl FnMut() -> Result<Stream, Offline> {
    // No timeout on the body: the stream stays open; silence is watched by `read_stream`.
    let agent: Agent = Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_recv_response(Some(CONNECT_TIMEOUT))
        .build()
        .into();
    move || {
        let mut request = agent
            .get(format!("{server}/events"))
            .header("Accept", "text/event-stream");
        if let Some(token) = &token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        match request.call() {
            Err(_) => Err(Offline::Unreachable),
            Ok(response) if !response.status().is_success() => {
                Err(reason_for(response.status().as_u16()))
            }
            Ok(response) => Ok(Box::new(response.into_body().into_reader())),
        }
    }
}

/// Follows the stream that `connect` opens, and opens it again whenever it fails or ends,
/// after `pause`-ing for the [`backoff`] of the reason. A stream with no line for `silence`
/// is taken as dead. Returns once nobody listens to `tx`.
fn follow(
    mut connect: impl FnMut() -> Result<Stream, Offline>,
    silence: Duration,
    mut pause: impl FnMut(Duration),
    tx: &Sender<LiveEvent>,
) {
    loop {
        let reason = match connect() {
            Err(reason) => reason,
            Ok(stream) => {
                if tx.send(LiveEvent::Connected).is_err() {
                    return;
                }
                // Changes made while we were offline are picked up by this reload.
                let _ = tx.send(LiveEvent::Changed);
                if !read_stream(stream, silence, tx) {
                    return;
                }
                Offline::Dropped
            }
        };
        if tx.send(LiveEvent::Disconnected(reason)).is_err() {
            return;
        }
        pause(backoff(reason));
    }
}

/// How long to wait before connecting again.
fn backoff(reason: Offline) -> Duration {
    if reason.is_auth() { AUTH_RETRY } else { RETRY }
}

/// Sends the events of an open stream until it closes or goes silent for `silence`.
/// Returns false once nobody listens to `tx`.
fn read_stream(stream: Stream, silence: Duration, tx: &Sender<LiveEvent>) -> bool {
    // Lines are read on their own thread so a read that never returns can be abandoned;
    // that thread ends once its read fails or it has nowhere to send.
    let (lines_tx, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stream).lines() {
            let Ok(line) = line else { break };
            if lines_tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut parser = Parser::default();
    while let Ok(line) = lines.recv_timeout(silence) {
        if let Some(event) = parser.line(&line)
            && tx.send(event).is_err()
        {
            return false;
        }
    }
    true
}

/// Turns the lines of the stream into events. The `event:` line comes first and its
/// `data:` line follows.
#[derive(Debug, Default)]
struct Parser {
    /// The name of the event whose data has not come yet.
    name: Option<String>,
}

impl Parser {
    fn line(&mut self, line: &str) -> Option<LiveEvent> {
        if let Some(next) = line.strip_prefix("event:") {
            // A name whose data never came still means something changed.
            self.name
                .replace(next.trim().to_string())
                .map(|_| LiveEvent::Changed)
        } else if let Some(data) = line.strip_prefix("data:") {
            self.name.take().map(|name| parse_event(&name, data.trim()))
        } else if line.is_empty() {
            self.name.take().map(|_| LiveEvent::Changed)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_statuses_name_their_reason() {
        assert_eq!(reason_for(401), Offline::Unauthorized);
        assert_eq!(reason_for(403), Offline::Forbidden);
        assert_eq!(reason_for(502), Offline::Status(502));
    }

    fn task() -> nudo_core::model::Task {
        let now = chrono::Utc::now();
        nudo_core::model::Task {
            id: Uuid::now_v7(),
            project_id: Uuid::now_v7(),
            parent_id: None,
            title: "a task".into(),
            notes_md: String::new(),
            due_date: None,
            completed_at: None,
            position: 1.0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        }
    }

    fn parsed(event: &api::Event) -> LiveEvent {
        parse_event(event.name(), &serde_json::to_string(event).unwrap())
    }

    #[test]
    fn task_events_say_which_task_and_what_happened() {
        let task = task();
        for (event, kind) in [
            (
                api::Event::TaskCreated { task: task.clone() },
                ChangeKind::Created,
            ),
            (
                api::Event::TaskUpdated { task: task.clone() },
                ChangeKind::Updated,
            ),
            (
                api::Event::TaskDeleted {
                    id: task.id,
                    project_id: task.project_id,
                },
                ChangeKind::Deleted,
            ),
        ] {
            assert_eq!(
                parsed(&event),
                LiveEvent::Task(TaskChange {
                    id: task.id,
                    project_id: task.project_id,
                    kind,
                })
            );
        }
    }

    #[test]
    fn other_events_just_say_something_changed() {
        assert_eq!(parsed(&api::Event::Resync), LiveEvent::Changed);
        let id = Uuid::now_v7();
        assert_eq!(
            parsed(&api::Event::ProjectDeleted { id }),
            LiveEvent::Changed
        );
        let data = serde_json::to_string(&api::Event::TaskDeleted { id, project_id: id }).unwrap();
        assert_eq!(parse_event("something_new", &data), LiveEvent::Changed);
        assert_eq!(parse_event("task_created", "{not json"), LiveEvent::Changed);
        assert_eq!(
            parse_event("task_created", r#"{"type":"from_the_future"}"#),
            LiveEvent::Changed
        );
    }

    #[test]
    fn a_name_and_its_data_make_one_event() {
        let task = task();
        let deleted = api::Event::TaskDeleted {
            id: task.id,
            project_id: task.project_id,
        };
        let mut parser = Parser::default();
        assert_eq!(parser.line("event: task_deleted"), None);
        let data = format!("data: {}", serde_json::to_string(&deleted).unwrap());
        assert_eq!(
            parser.line(&data),
            Some(LiveEvent::Task(TaskChange {
                id: task.id,
                project_id: task.project_id,
                kind: ChangeKind::Deleted,
            }))
        );
        assert_eq!(parser.line(""), None, "the event is over");
    }

    #[test]
    fn a_name_whose_data_never_came_still_says_something_changed() {
        let mut parser = Parser::default();
        assert_eq!(parser.line("event: resync"), None);
        assert_eq!(parser.line("event: task_created"), Some(LiveEvent::Changed));
        assert_eq!(parser.line(""), Some(LiveEvent::Changed));
        assert_eq!(parser.line(""), None);
    }

    #[test]
    fn comments_and_other_fields_say_nothing_and_keep_the_name() {
        let mut parser = Parser::default();
        for line in [": keep-alive", "id: 7", "retry: 1000", "data: {}"] {
            assert_eq!(parser.line(line), None, "{line}");
        }
        assert_eq!(parser.line("event: resync"), None);
        assert_eq!(parser.line(": keep-alive"), None);
        assert_eq!(parser.line("data: {}"), Some(LiveEvent::Changed));
    }

    #[test]
    fn every_reason_to_be_offline_has_its_own_label() {
        let labels: std::collections::HashSet<String> = [
            Offline::Unauthorized,
            Offline::Forbidden,
            Offline::Unreachable,
            Offline::Status(502),
            Offline::Dropped,
        ]
        .into_iter()
        .map(Offline::label)
        .collect();
        assert_eq!(labels.len(), 5, "{labels:?}");
        assert!(
            labels.iter().any(|label| label.contains("502")),
            "{labels:?}"
        );
    }

    #[test]
    fn rejected_tokens_are_retried_slowly() {
        assert_eq!(backoff(Offline::Unauthorized), AUTH_RETRY);
        assert_eq!(backoff(Offline::Forbidden), AUTH_RETRY);
        for reason in [Offline::Unreachable, Offline::Status(502), Offline::Dropped] {
            assert_eq!(backoff(reason), RETRY, "{reason:?}");
        }
    }

    /// Longest wait for anything in these tests.
    const WAIT: Duration = Duration::from_secs(5);

    fn text(lines: &str) -> Stream {
        Box::new(std::io::Cursor::new(lines.as_bytes().to_vec()))
    }

    /// A stream of the lines sent down the channel, which ends when that is dropped.
    struct Piped {
        lines: Receiver<String>,
        left: std::io::Cursor<Vec<u8>>,
    }

    impl Read for Piped {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            loop {
                let read = self.left.read(buf)?;
                if read > 0 {
                    return Ok(read);
                }
                match self.lines.recv() {
                    Ok(line) => self.left = std::io::Cursor::new(format!("{line}\n").into()),
                    Err(_) => return Ok(0),
                }
            }
        }
    }

    fn piped() -> (Sender<String>, Stream) {
        let (lines_tx, lines) = mpsc::channel();
        let left = std::io::Cursor::default();
        (lines_tx, Box::new(Piped { lines, left }))
    }

    /// [`follow`] on a thread of its own, over a connector that opens the streams of a
    /// script in turn, and then waits for `gate` to close to find the server unreachable.
    struct Following {
        events: Receiver<LiveEvent>,
        pauses: Receiver<Duration>,
        gate: Sender<()>,
        thread: std::thread::JoinHandle<()>,
    }

    fn following(script: Vec<Result<Stream, Offline>>, silence: Duration) -> Following {
        let (tx, events) = mpsc::channel();
        let (paused, pauses) = mpsc::channel();
        let (gate, closed) = mpsc::channel::<()>();
        let mut script = script.into_iter();
        let connect = move || {
            script.next().unwrap_or_else(|| {
                let _ = closed.recv();
                Err(Offline::Unreachable)
            })
        };
        let pause = move |time| paused.send(time).unwrap();
        let thread = std::thread::spawn(move || follow(connect, silence, pause, &tx));
        Following {
            events,
            pauses,
            gate,
            thread,
        }
    }

    impl Following {
        fn next(&self, count: usize) -> Vec<LiveEvent> {
            let next = |_| self.events.recv_timeout(WAIT).expect("an event");
            (0..count).map(next).collect()
        }

        fn pause(&self) -> Duration {
            self.pauses.recv_timeout(WAIT).expect("a pause")
        }

        /// Stops listening, which ends `follow` once the script is over.
        fn stop(self) {
            drop(self.events);
            drop(self.gate);
            self.thread.join().unwrap();
        }
    }

    use LiveEvent::{Changed, Connected, Disconnected};

    #[test]
    fn a_stream_brings_its_events_and_is_opened_again_once_it_ends() {
        let task = task();
        let created = serde_json::to_string(&api::Event::TaskCreated { task: task.clone() });
        let body = format!("event: task_created\ndata: {}\n\n", created.unwrap());
        let f = following(vec![Ok(text(&body)), Ok(text(""))], WAIT);
        let change = LiveEvent::Task(TaskChange {
            id: task.id,
            project_id: task.project_id,
            kind: ChangeKind::Created,
        });
        let dropped = Disconnected(Offline::Dropped);
        assert_eq!(f.next(4), [Connected, Changed, change, dropped]);
        assert_eq!(f.pause(), RETRY);
        // With a reload for what changed while it was closed.
        assert_eq!(f.next(3), [Connected, Changed, dropped]);
        assert_eq!(f.pause(), RETRY);
        f.stop();
    }

    #[test]
    fn refusals_are_retried_after_the_pause_of_their_reason() {
        let reasons = [
            Offline::Unauthorized,
            Offline::Forbidden,
            Offline::Unreachable,
            Offline::Status(502),
        ];
        let f = following(reasons.iter().map(|&reason| Err(reason)).collect(), WAIT);
        for (reason, pause) in reasons
            .into_iter()
            .zip([AUTH_RETRY, AUTH_RETRY, RETRY, RETRY])
        {
            assert_eq!(f.next(1), [Disconnected(reason)]);
            assert_eq!(f.pause(), pause, "{reason:?}");
        }
        f.stop();
    }

    #[test]
    fn a_silent_stream_is_dropped_and_opened_again() {
        let (_line, silent) = piped();
        let f = following(vec![Ok(silent), Ok(text(""))], Duration::from_millis(20));
        assert_eq!(
            f.next(3),
            [Connected, Changed, Disconnected(Offline::Dropped)]
        );
        assert_eq!(f.pause(), RETRY);
        assert_eq!(f.next(2), [Connected, Changed]);
        f.stop();
    }

    #[test]
    fn following_ends_when_nobody_listens_any_more() {
        // Mid-stream.
        let (line, stream) = piped();
        let Following {
            events,
            thread,
            gate,
            ..
        } = following(vec![Ok(stream)], WAIT);
        let first: Vec<_> = (0..2).map(|_| events.recv_timeout(WAIT).unwrap()).collect();
        assert_eq!(first, [Connected, Changed]);
        drop(events);
        line.send("event: resync".into()).unwrap();
        line.send(String::new()).unwrap();
        thread.join().unwrap();
        drop(gate);

        // As it connects, or after a refusal.
        let (tx, events) = mpsc::channel();
        drop(events);
        let no_pause = |_| panic!("nobody listens");
        let mut opened = 0;
        let connect = || {
            opened += 1;
            Ok(text(""))
        };
        follow(connect, WAIT, no_pause, &tx);
        assert_eq!(opened, 1);
        follow(|| Err(Offline::Unreachable), WAIT, no_pause, &tx);
    }

    /// Answers one request with `reply`, and sends the head of the request, lowercased,
    /// down the channel.
    fn one_reply(reply: String) -> (String, Receiver<String>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let (heads, received) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
                head.push_str(&line.to_ascii_lowercase());
            }
            std::io::Write::write_all(&mut stream, reply.as_bytes()).unwrap();
            let _ = heads.send(head);
        });
        (server, received)
    }

    fn status(line: &str) -> String {
        format!("HTTP/1.1 {line}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
    }

    fn stream_of(body: &str) -> String {
        let length = body.len();
        format!(
            "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncontent-length: {length}\r\n\r\n{body}"
        )
    }

    #[test]
    fn the_connector_says_why_the_server_refused() {
        for (line, reason) in [
            ("401 Unauthorized", Offline::Unauthorized),
            ("403 Forbidden", Offline::Forbidden),
            ("502 Bad Gateway", Offline::Status(502)),
        ] {
            let (server, heads) = one_reply(status(line));
            assert_eq!(connector(server, None)().err(), Some(reason), "{line}");
            let head = heads.recv_timeout(WAIT).unwrap();
            assert!(!head.contains("authorization:"), "no token: {head}");
        }
    }

    #[test]
    fn the_connector_finds_nobody_on_a_closed_port() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        assert_eq!(connector(server, None)().err(), Some(Offline::Unreachable));
    }

    #[test]
    fn the_connector_opens_the_stream_with_the_token() {
        let body = "event: resync\ndata: {}\n\n";
        let (server, heads) = one_reply(stream_of(body));
        let mut stream = connector(server, Some("secret".into()))().unwrap();
        let mut read = String::new();
        stream.read_to_string(&mut read).unwrap();
        assert_eq!(read, body);
        let head = heads.recv_timeout(WAIT).unwrap();
        assert!(head.starts_with("get /events http/1.1\r\n"), "{head}");
        assert!(head.contains("accept: text/event-stream\r\n"), "{head}");
        assert!(head.contains("authorization: bearer secret\r\n"), "{head}");
    }

    #[test]
    fn spawn_follows_the_stream_of_the_server() {
        let (server, _heads) = one_reply(stream_of("event: resync\ndata: {}\n\n"));
        let events = spawn(server, None);
        let got: Vec<_> = (0..4).map(|_| events.recv_timeout(WAIT).unwrap()).collect();
        let dropped = Disconnected(Offline::Dropped);
        assert_eq!(got, [Connected, Changed, Changed, dropped]);
    }
}
