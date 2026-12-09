//! Live updates: a background thread follows the server's `/events` stream and tells
//! the TUI when something changed, through its one background channel, reconnecting with
//! a growing pause when the connection drops and renewing the stream every
//! [`STREAM_MAX_AGE`].
//!
//! Every event is a notice that the data is stale; the TUI reloads (ADR 0026). The events
//! of this session's own writes are dropped here: the reload after the write shows them
//! already.

use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Read};
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

use nudo_core::api;
use ureq::Agent;
use uuid::Uuid;

use crate::tui::shared::live::{ChangeKind, Offline, TaskChange};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveEvent {
    Connected,
    Disconnected(Offline),
    /// Something changed on the server; reload. It says nothing about what, which is also
    /// the case for a resync and for the reload after reconnecting.
    Changed,
    /// Another session created, updated or deleted a task; reload. Which task and how is
    /// only for the highlight and the footer.
    Task(TaskChange),
}

/// Turns an event of the stream into what the TUI cares about, or into nothing if this
/// session (`own`) caused it. An event without a session is someone else's: a write from
/// a client that sends none, or any event of a server too old to echo it. Anything that is
/// not a task event, or does not parse (a newer server's, for one), is just a
/// [`LiveEvent::Changed`].
fn parse_event(name: &str, data: &str, own: Uuid) -> Option<LiveEvent> {
    let Ok(envelope) = serde_json::from_str::<api::EventEnvelope>(data) else {
        return Some(LiveEvent::Changed);
    };
    if envelope.session_id == Some(own) {
        return None;
    }
    let event = envelope.event;
    if event.name() != name {
        return Some(LiveEvent::Changed);
    }
    let (id, project_id, kind) = match event {
        api::Event::TaskCreated { task } => (task.id, task.project_id, ChangeKind::Created),
        api::Event::TaskUpdated { task } => (task.id, task.project_id, ChangeKind::Updated),
        api::Event::TaskDeleted { id, project_id } => (id, project_id, ChangeKind::Deleted),
        // The `task_updated` of the same write already told the TUI to reload (ADR 0100).
        api::Event::CommentAdded { .. } => return None,
        _ => return Some(LiveEvent::Changed),
    };
    Some(LiveEvent::Task(TaskChange {
        id,
        project_id,
        kind,
    }))
}

fn reason_for(status: u16) -> Offline {
    match status {
        401 => Offline::Unauthorized,
        403 => Offline::Forbidden,
        429 => Offline::Blocked,
        code => Offline::Status(code),
    }
}

/// Whether the body of a 401 is nudod's `session_revoked`. Any other body, or none, is a
/// plain refusal: a proxy may answer 401 too.
fn says_revoked(response: ureq::http::Response<ureq::Body>) -> bool {
    let mut body = response.into_body();
    let Ok(text) = body.with_config().limit(4096).read_to_string() else {
        return false;
    };
    serde_json::from_str::<api::ErrorBody>(&text).is_ok_and(|e| e.code == "session_revoked")
}

const RETRY: Duration = Duration::from_secs(3);
/// The longest pause between two attempts to connect, however many failed in a row.
const MAX_RETRY: Duration = Duration::from_secs(60);
/// Rejected requests are retried slowly: they keep failing until the token is fixed.
const AUTH_RETRY: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The server sends a keep-alive every 15 s. A network that vanishes (VPN off, laptop
/// asleep) closes nothing, so a blocked read would wait forever: after this long without
/// a single line the connection is taken as dead.
const SILENCE_LIMIT: Duration = Duration::from_secs(40);
/// How long a stream lives before it is closed and opened again. The thread that reads a
/// dead stream is abandoned once it goes silent, and it stays blocked in its read; ureq
/// has no idle timeout, only a budget for the whole body, so this is what ends it, with
/// its socket.
const STREAM_MAX_AGE: Duration = Duration::from_secs(600);

/// What bounds a stream: how long it may be silent and how long it may live.
#[derive(Debug, Clone, Copy)]
struct Limits {
    silence: Duration,
    max_age: Duration,
}

/// The body of an open `/events` stream.
type Stream = Box<dyn Read + Send>;

/// Follows the stream of `server` on a thread of its own, which sends its events through
/// `tx` until nobody listens. `own` is this process's session id, whose events are dropped.
pub fn spawn<T: From<LiveEvent> + Send + 'static>(
    server: String,
    token: Option<String>,
    own: Uuid,
    tx: Sender<T>,
) {
    std::thread::spawn(move || {
        let limits = Limits {
            silence: SILENCE_LIMIT,
            max_age: STREAM_MAX_AGE,
        };
        // Clients that lost the network together would otherwise all come back together.
        let pause = |time| {
            let random = std::hash::RandomState::new().build_hasher().finish();
            std::thread::sleep(jittered(time, random));
        };
        follow(
            connector(server, token, limits.max_age),
            own,
            limits,
            pause,
            &tx,
        );
    });
}

/// `pause` plus or minus up to a fifth of it, as `random` says.
fn jittered(pause: Duration, random: u64) -> Duration {
    // The top 32 bits make an `f64` in [0, 1).
    let top = u32::try_from(random >> 32).unwrap_or(u32::MAX);
    let unit = f64::from(top) / 4_294_967_296.0;
    pause.mul_f64(0.8 + 0.4 * unit)
}

/// Opens the `/events` stream of `server`, each time it is called. The stream is cut
/// `max_age` after the call.
fn connector(
    server: String,
    token: Option<String>,
    max_age: Duration,
) -> impl FnMut() -> Result<Stream, Offline> {
    // The body has no idle timeout (ureq has none): `read_stream` watches the silence, and
    // `max_age` is what ends a read that stays blocked after it gave up.
    let agent: Agent = Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_recv_response(Some(CONNECT_TIMEOUT))
        .timeout_recv_body(Some(max_age))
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
                let status = response.status().as_u16();
                if status == 401 && says_revoked(response) {
                    Err(Offline::Revoked)
                } else {
                    Err(reason_for(status))
                }
            }
            Ok(response) => Ok(Box::new(response.into_body().into_reader())),
        }
    }
}

/// How long to wait before connecting again: [`RETRY`], doubled for each failure in a row
/// up to [`MAX_RETRY`], or [`AUTH_RETRY`] when the token is refused.
#[derive(Debug, Default)]
struct Backoff {
    failures: u32,
}

impl Backoff {
    fn next(&mut self, reason: Offline) -> Duration {
        if reason.is_auth() {
            return AUTH_RETRY;
        }
        let pause = RETRY
            .saturating_mul(2u32.saturating_pow(self.failures))
            .min(MAX_RETRY);
        self.failures = self.failures.saturating_add(1);
        pause
    }

    fn reset(&mut self) {
        self.failures = 0;
    }
}

/// Follows the stream that `connect` opens, and opens it again whenever it fails or ends,
/// after `pause`-ing for the [`Backoff`] of the reason. A stream that reaches
/// `limits.max_age` is opened again at once, as if nothing had happened, but for a
/// reload. The events of session `own` are dropped. A stream with no line for
/// `limits.silence` is taken as dead. Returns once nobody listens to `tx`, or the server
/// says the session is revoked: that does not pass.
fn follow<T: From<LiveEvent>>(
    mut connect: impl FnMut() -> Result<Stream, Offline>,
    own: Uuid,
    limits: Limits,
    mut pause: impl FnMut(Duration),
    tx: &Sender<T>,
) {
    let mut backoff = Backoff::default();
    // Whether the TUI still thinks it is connected: the last stream was only renewed.
    let mut renewing = false;
    loop {
        let opened = Instant::now();
        let reason = match connect() {
            Err(reason) => {
                renewing = false;
                reason
            }
            Ok(stream) => {
                if !renewing && tx.send(LiveEvent::Connected.into()).is_err() {
                    return;
                }
                renewing = false;
                // Changes made while we were offline, or in the gap of a renewal, are
                // picked up by this reload.
                let _ = tx.send(LiveEvent::Changed.into());
                let (end, brought_lines) = read_stream(stream, own, (limits, opened), tx);
                if brought_lines {
                    backoff.reset();
                }
                match end {
                    StreamEnd::Gone => return,
                    StreamEnd::Aged => {
                        renewing = true;
                        continue;
                    }
                    StreamEnd::Silent | StreamEnd::Closed => Offline::Dropped,
                }
            }
        };
        if tx.send(LiveEvent::Disconnected(reason).into()).is_err() || reason.is_final() {
            return;
        }
        pause(backoff.next(reason));
    }
}

/// How a stream ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StreamEnd {
    /// Nobody listens to the channel any more.
    Gone,
    /// No line for the silence limit.
    Silent,
    /// The server, or the network, closed it.
    Closed,
    /// It had lived as long as it may: not a failure.
    Aged,
}

/// Sends the events of an open stream, but those of session `own`, until it closes or
/// goes silent. `life` is the limits and when the stream was opened. Says how it ended
/// and whether it brought at least one line.
fn read_stream<T: From<LiveEvent>>(
    stream: Stream,
    own: Uuid,
    life: (Limits, Instant),
    tx: &Sender<T>,
) -> (StreamEnd, bool) {
    let (limits, opened) = life;
    // Lines are read on their own thread so a read that never returns can be abandoned;
    // that thread ends once its read fails or it has nowhere to send.
    let (lines_tx, lines) = mpsc::channel();
    std::thread::spawn(move || read_lines(stream, MAX_LINE, &lines_tx));
    let mut parser = Parser::new(own);
    let mut brought_lines = false;
    let end = loop {
        match lines.recv_timeout(limits.silence) {
            Ok(line) => {
                brought_lines = true;
                if let Some(event) = parser.line(&line)
                    && tx.send(event.into()).is_err()
                {
                    break StreamEnd::Gone;
                }
            }
            Err(_) if opened.elapsed() >= limits.max_age => break StreamEnd::Aged,
            Err(mpsc::RecvTimeoutError::Timeout) => break StreamEnd::Silent,
            Err(mpsc::RecvTimeoutError::Disconnected) => break StreamEnd::Closed,
        }
    };
    (end, brought_lines)
}

/// Longest line of the stream that is kept: 4 times the largest body the server takes, with
/// room for the escaping of JSON. A longer one is dropped, so that a peer that never sends a
/// newline cannot make a line grow without limit.
const MAX_LINE: usize = 4 << 20;

/// Sends the lines of `stream`, without their end, until it fails, ends or has nowhere to
/// send. A line of more than `max` bytes is dropped: the parser reads the empty line that
/// ends its event as a change.
fn read_lines(stream: Stream, max: usize, tx: &Sender<String>) {
    let mut reader = BufReader::new(stream);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let Ok(read) = reader
            .by_ref()
            .take(max as u64 + 1)
            .read_until(b'\n', &mut buf)
        else {
            return;
        };
        if read == 0 {
            return;
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
            if buf.last() == Some(&b'\r') {
                buf.pop();
            }
        } else if buf.len() > max {
            if reader.skip_until(b'\n').is_err() {
                return;
            }
            continue;
        } else {
            // The end of the stream, in the middle of a line.
        }
        let Ok(line) = String::from_utf8(std::mem::take(&mut buf)) else {
            return;
        };
        if tx.send(line).is_err() {
            return;
        }
    }
}

/// Turns the lines of the stream into events. The `event:` line comes first and its
/// `data:` line follows.
#[derive(Debug)]
struct Parser {
    /// This session, whose events are dropped.
    own: Uuid,
    /// The name of the event whose data has not come yet.
    name: Option<String>,
}

impl Parser {
    fn new(own: Uuid) -> Self {
        Self { own, name: None }
    }

    fn line(&mut self, line: &str) -> Option<LiveEvent> {
        if let Some(next) = line.strip_prefix("event:") {
            // A name whose data never came still means something changed.
            self.name
                .replace(next.trim().to_string())
                .map(|_| LiveEvent::Changed)
        } else if let Some(data) = line.strip_prefix("data:") {
            let name = self.name.take()?;
            parse_event(&name, data.trim(), self.own)
        } else if line.is_empty() {
            self.name.take().map(|_| LiveEvent::Changed)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, TryRecvError};

    use nudo_core::model::{ProjectId, TaskId};

    use super::*;

    #[test]
    fn rejected_statuses_name_their_reason() {
        assert_eq!(reason_for(401), Offline::Unauthorized);
        assert_eq!(reason_for(403), Offline::Forbidden);
        assert_eq!(reason_for(429), Offline::Blocked);
        assert_eq!(reason_for(502), Offline::Status(502));
    }

    fn task() -> nudo_core::model::Task {
        let now = chrono::Utc::now();
        nudo_core::model::Task {
            stage: None,
            completed_from: None,
            id: TaskId::now_v7(),
            project_id: ProjectId::now_v7(),
            parent_id: None,
            title: "a task".into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    /// The session of the TUI in these tests.
    fn own() -> Uuid {
        static OWN: std::sync::LazyLock<Uuid> = std::sync::LazyLock::new(Uuid::now_v7);
        *OWN
    }

    /// What the TUI makes of `event`, sent by session `by`.
    fn parsed_from(event: &api::Event, by: Option<Uuid>) -> Option<LiveEvent> {
        let envelope = api::EventEnvelope {
            event: event.clone(),
            session_id: by,
        };
        parse_event(
            event.name(),
            &serde_json::to_string(&envelope).unwrap(),
            own(),
        )
    }

    /// What the TUI makes of `event`, sent by another session.
    fn parsed(event: &api::Event) -> LiveEvent {
        parsed_from(event, Some(Uuid::now_v7())).expect("another session's event")
    }

    fn every_event(task: &nudo_core::model::Task) -> Vec<api::Event> {
        let project = nudo_core::model::Project {
            id: task.project_id,
            key: "/tmp/p".into(),
            name: "p".into(),
            kind: nudo_core::model::ProjectKind::Dir,
            created_at: task.created_at,
            updated_at: task.updated_at,
            archived_at: None,
        };
        vec![
            api::Event::TaskCreated { task: task.clone() },
            api::Event::TaskUpdated { task: task.clone() },
            api::Event::TaskDeleted {
                id: task.id,
                project_id: task.project_id,
            },
            api::Event::ProjectUpdated { project },
            api::Event::ProjectDeleted {
                id: task.project_id,
            },
        ]
    }

    #[test]
    fn the_events_of_this_session_say_nothing() {
        for event in every_event(&task()) {
            assert_eq!(parsed_from(&event, Some(own())), None, "{event:?}");
        }
    }

    #[test]
    fn an_event_without_a_session_is_someone_elses() {
        let task = task();
        for event in every_event(&task) {
            let old_server = serde_json::to_string(&event).unwrap();
            let from_old = parse_event(event.name(), &old_server, own());
            assert_eq!(from_old, Some(parsed(&event)), "{event:?}");
            assert_eq!(parsed_from(&event, None), Some(parsed(&event)), "{event:?}");
        }
        let updated = api::Event::TaskUpdated { task: task.clone() };
        assert!(matches!(
            parsed_from(&updated, None),
            Some(LiveEvent::Task(_))
        ));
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
    fn a_comment_added_says_nothing_for_the_task_updated_before_it_did() {
        let task = task();
        let comment = nudo_core::model::Comment {
            id: nudo_core::model::CommentId::now_v7(),
            task_id: task.id,
            body_md: "hello".into(),
            author: "someone".into(),
            created_at: task.created_at,
        };
        let event = api::Event::CommentAdded {
            comment,
            project_id: task.project_id,
            parent_id: None,
        };
        assert_eq!(parsed_from(&event, Some(Uuid::now_v7())), None);
        assert_eq!(parsed_from(&event, None), None);
        assert_eq!(parsed_from(&event, Some(own())), None);
    }

    #[test]
    fn other_events_just_say_something_changed() {
        assert_eq!(parsed(&api::Event::Resync), LiveEvent::Changed);
        let (id, project_id) = (TaskId::now_v7(), ProjectId::now_v7());
        assert_eq!(
            parsed(&api::Event::ProjectDeleted { id: project_id }),
            LiveEvent::Changed
        );
        let data = serde_json::to_string(&api::Event::TaskDeleted { id, project_id }).unwrap();
        let changed = Some(LiveEvent::Changed);
        assert_eq!(parse_event("something_new", &data, own()), changed);
        assert_eq!(parse_event("task_created", "{not json", own()), changed);
        let future = r#"{"type":"from_the_future"}"#;
        assert_eq!(parse_event("task_created", future, own()), changed);
    }

    #[test]
    fn a_name_and_its_data_make_one_event() {
        let task = task();
        let deleted = api::Event::TaskDeleted {
            id: task.id,
            project_id: task.project_id,
        };
        let mut parser = Parser::new(own());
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
    fn an_own_event_is_over_once_its_data_comes() {
        let own_event = api::EventEnvelope {
            event: api::Event::Resync,
            session_id: Some(own()),
        };
        let mut parser = Parser::new(own());
        assert_eq!(parser.line("event: resync"), None);
        let data = format!("data: {}", serde_json::to_string(&own_event).unwrap());
        assert_eq!(parser.line(&data), None);
        assert_eq!(parser.line(""), None, "the event is over");
    }

    #[test]
    fn a_name_whose_data_never_came_still_says_something_changed() {
        let mut parser = Parser::new(own());
        assert_eq!(parser.line("event: resync"), None);
        assert_eq!(parser.line("event: task_created"), Some(LiveEvent::Changed));
        assert_eq!(parser.line(""), Some(LiveEvent::Changed));
        assert_eq!(parser.line(""), None);
    }

    #[test]
    fn comments_and_other_fields_say_nothing_and_keep_the_name() {
        let mut parser = Parser::new(own());
        for line in [": keep-alive", "id: 7", "retry: 1000", "data: {}"] {
            assert_eq!(parser.line(line), None, "{line}");
        }
        assert_eq!(parser.line("event: resync"), None);
        assert_eq!(parser.line(": keep-alive"), None);
        assert_eq!(parser.line("data: {}"), Some(LiveEvent::Changed));
    }

    fn lines_of(text: &str, max: usize) -> Vec<String> {
        let (tx, rx) = mpsc::channel();
        read_lines(
            Box::new(std::io::Cursor::new(text.as_bytes().to_vec())),
            max,
            &tx,
        );
        drop(tx);
        rx.iter().collect()
    }

    #[test]
    fn an_overlong_line_is_skipped_and_reads_as_a_change() {
        let long = "x".repeat(40);
        let text = format!("event: task_updated\ndata: {long}\n\nevent: resync\n");
        let lines = lines_of(&text, 24);
        assert_eq!(lines, ["event: task_updated", "", "event: resync"]);
        let mut parser = Parser::new(Uuid::nil());
        let events: Vec<_> = lines.iter().filter_map(|l| parser.line(l)).collect();
        assert_eq!(events, [LiveEvent::Changed]);
    }

    #[test]
    fn a_line_at_the_limit_is_kept() {
        let line = "y".repeat(16);
        assert_eq!(
            lines_of(&format!("{line}\n{line}\n"), 16),
            [line.clone(), line.clone()]
        );
        let short = "z".repeat(15);
        assert_eq!(lines_of(&format!("{short}\r\n"), 16), [short]);
        assert_eq!(lines_of(&line, 16), [line]);
    }

    #[test]
    fn a_line_that_is_not_utf8_ends_the_stream() {
        let (tx, rx) = mpsc::channel();
        read_lines(Box::new(&b"a\n\xff\nb\n"[..]), 16, &tx);
        drop(tx);
        assert_eq!(rx.iter().collect::<Vec<_>>(), ["a"]);
    }

    #[test]
    fn rejected_tokens_are_retried_slowly() {
        let mut backoff = Backoff::default();
        for reason in [Offline::Unauthorized, Offline::Forbidden, Offline::Blocked] {
            assert_eq!(backoff.next(reason), AUTH_RETRY, "{reason:?}");
        }
        assert!(Offline::Revoked.is_final());
        assert!(!Offline::Unauthorized.is_final());
        for reason in [Offline::Unreachable, Offline::Status(502), Offline::Dropped] {
            assert_eq!(Backoff::default().next(reason), RETRY, "{reason:?}");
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
        let max_age = Duration::from_secs(3600);
        following_within(script, Limits { silence, max_age })
    }

    fn following_within(script: Vec<Result<Stream, Offline>>, limits: Limits) -> Following {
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
        let thread = std::thread::spawn(move || follow(connect, own(), limits, pause, &tx));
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
        assert_eq!(f.pause(), 2 * RETRY);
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
            .zip([AUTH_RETRY, AUTH_RETRY, RETRY, 2 * RETRY])
        {
            assert_eq!(f.next(1), [Disconnected(reason)]);
            assert_eq!(f.pause(), pause, "{reason:?}");
        }
        f.stop();
    }

    /// The pauses of `count` attempts that all fail the same way.
    fn pauses_of_failures(count: usize) -> Vec<Duration> {
        let script = (0..count).map(|_| Err(Offline::Unreachable)).collect();
        let f = following(script, WAIT);
        let pauses = (0..count)
            .map(|_| {
                f.next(1);
                f.pause()
            })
            .collect();
        f.stop();
        pauses
    }

    #[test]
    fn pauses_double_after_each_failed_connection_up_to_the_cap() {
        let seconds: Vec<_> = pauses_of_failures(7)
            .iter()
            .map(Duration::as_secs)
            .collect();
        assert_eq!(seconds, [3, 6, 12, 24, 48, 60, 60]);
    }

    #[test]
    fn the_pause_starts_again_after_a_stream_that_brought_a_line() {
        let script = vec![
            Err(Offline::Unreachable),
            Err(Offline::Unreachable),
            Ok(text("event: resync\n\n")),
            Err(Offline::Unreachable),
        ];
        let f = following(script, WAIT);
        f.next(1);
        assert_eq!(f.pause(), RETRY);
        f.next(1);
        assert_eq!(f.pause(), 2 * RETRY);
        assert_eq!(
            f.next(4),
            [Connected, Changed, Changed, Disconnected(Offline::Dropped)]
        );
        assert_eq!(f.pause(), RETRY);
        f.next(1);
        assert_eq!(f.pause(), 2 * RETRY);
        f.stop();
    }

    #[test]
    fn a_stream_that_drops_before_its_first_line_keeps_the_pause_growing() {
        let f = following(vec![Ok(text("")), Ok(text("")), Ok(text(""))], WAIT);
        for pause in [RETRY, 2 * RETRY, 4 * RETRY] {
            assert_eq!(
                f.next(3),
                [Connected, Changed, Disconnected(Offline::Dropped)]
            );
            assert_eq!(f.pause(), pause);
        }
        f.stop();
    }

    /// A stream that ends, without a line, after `life`.
    struct EndsAfter(Duration);

    impl Read for EndsAfter {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            std::thread::sleep(self.0);
            Ok(0)
        }
    }

    #[test]
    fn an_aged_stream_is_opened_again_without_going_offline() {
        let old: Stream = Box::new(EndsAfter(Duration::from_millis(60)));
        let limits = Limits {
            silence: WAIT,
            max_age: Duration::from_millis(20),
        };
        let f = following_within(vec![Ok(old), Ok(text(""))], limits);
        // No `Connected` the second time, and no `Disconnected` or pause in between.
        assert_eq!(f.next(3), [Connected, Changed, Changed]);
        assert_eq!(f.next(1), [Disconnected(Offline::Dropped)]);
        assert_eq!(f.pause(), RETRY);
        f.stop();
    }

    #[test]
    fn jitter_stays_within_a_fifth_of_the_pause() {
        let pause = Duration::from_secs(10);
        for random in [0, 1, u64::MAX / 3, u64::MAX / 2, u64::MAX] {
            let jittered = jittered(pause, random);
            assert!(jittered >= pause.mul_f64(0.8), "{random}: {jittered:?}");
            assert!(jittered <= pause.mul_f64(1.2), "{random}: {jittered:?}");
        }
        assert_ne!(jittered(pause, 0), jittered(pause, u64::MAX));
    }

    #[test]
    fn a_revoked_session_is_not_tried_again() {
        // A stream that ends because the session was revoked, and then the refusal.
        let f = following(vec![Ok(text("")), Err(Offline::Revoked)], WAIT);
        assert_eq!(
            f.next(3),
            [Connected, Changed, Disconnected(Offline::Dropped)]
        );
        assert_eq!(f.pause(), RETRY);
        assert_eq!(f.next(1), [Disconnected(Offline::Revoked)]);
        // `follow` is over, so the senders are gone: it neither pauses nor connects again.
        f.thread.join().unwrap();
        assert!(matches!(
            f.pauses.try_recv(),
            Err(TryRecvError::Disconnected)
        ));
        assert!(matches!(
            f.events.try_recv(),
            Err(TryRecvError::Disconnected)
        ));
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
        let (tx, events) = mpsc::channel::<LiveEvent>();
        drop(events);
        let no_pause = |_| panic!("nobody listens");
        let mut opened = 0;
        let connect = || {
            opened += 1;
            Ok(text(""))
        };
        let limits = Limits {
            silence: WAIT,
            max_age: WAIT,
        };
        follow(connect, own(), limits, no_pause, &tx);
        assert_eq!(opened, 1);
        follow(|| Err(Offline::Unreachable), own(), limits, no_pause, &tx);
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
            assert_eq!(
                connector(server, None, STREAM_MAX_AGE)().err(),
                Some(reason),
                "{line}"
            );
            let head = heads.recv_timeout(WAIT).unwrap();
            assert!(!head.contains("authorization:"), "no token: {head}");
        }
    }

    #[test]
    fn the_connector_tells_a_revoked_session_from_an_unknown_token() {
        let reply = |code: &str| {
            let body = format!(r#"{{"error":"x","code":"{code}"}}"#);
            format!(
                "HTTP/1.1 401 Unauthorized\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            )
        };
        for (body, reason) in [
            (reply("session_revoked"), Offline::Revoked),
            (reply("unauthorized"), Offline::Unauthorized),
            (status("401 Unauthorized"), Offline::Unauthorized),
            (
                "HTTP/1.1 401 Unauthorized\r\ncontent-length: 4\r\nconnection: close\r\n\r\nnope"
                    .to_string(),
                Offline::Unauthorized,
            ),
        ] {
            let (server, _heads) = one_reply(body.clone());
            assert_eq!(
                connector(server, None, STREAM_MAX_AGE)().err(),
                Some(reason),
                "{body}"
            );
        }
    }

    #[test]
    fn the_connector_reaches_a_server_mounted_under_a_path() {
        let client = crate::client::tests::nudod_under("/nudo");
        assert!(connector(client.server().to_string(), None, STREAM_MAX_AGE)().is_ok());
        // Outside the prefix there is no stream.
        let bare = client.server().trim_end_matches("/nudo").to_string();
        assert!(matches!(
            connector(bare, None, STREAM_MAX_AGE)(),
            Err(Offline::Status(404))
        ));
    }

    #[test]
    fn the_connector_finds_nobody_on_a_closed_port() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        assert_eq!(
            connector(server, None, STREAM_MAX_AGE)().err(),
            Some(Offline::Unreachable)
        );
    }

    #[test]
    fn the_connector_opens_the_stream_with_the_token() {
        let body = "event: resync\ndata: {}\n\n";
        let (server, heads) = one_reply(stream_of(body));
        let mut stream = connector(server, Some("secret".into()), STREAM_MAX_AGE)().unwrap();
        let mut read = String::new();
        stream.read_to_string(&mut read).unwrap();
        assert_eq!(read, body);
        let head = heads.recv_timeout(WAIT).unwrap();
        assert!(head.starts_with("get /events http/1.1\r\n"), "{head}");
        assert!(head.contains("accept: text/event-stream\r\n"), "{head}");
        assert!(head.contains("authorization: bearer secret\r\n"), "{head}");
    }

    #[test]
    fn the_connector_ends_a_stream_past_its_age() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let (release, held) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
                line.clear();
            }
            let head = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\n\r\n";
            std::io::Write::write_all(&mut stream, head.as_bytes()).unwrap();
            // The stream stays open, with nothing to read, until the test is over.
            let _ = held.recv();
        });
        let mut stream = connector(server, None, Duration::from_millis(200))().unwrap();
        let started = Instant::now();
        assert!(stream.read_to_string(&mut String::new()).is_err());
        assert!(started.elapsed() < WAIT, "{:?}", started.elapsed());
        drop(release);
    }

    #[test]
    fn spawn_follows_the_stream_of_the_server_without_its_own_events() {
        let own_event = api::EventEnvelope {
            event: api::Event::Resync,
            session_id: Some(own()),
        };
        let own_event = serde_json::to_string(&own_event).unwrap();
        let body = format!("event: resync\ndata: {own_event}\n\nevent: resync\ndata: {{}}\n\n");
        let (server, _heads) = one_reply(stream_of(&body));
        let (tx, events) = mpsc::channel::<LiveEvent>();
        spawn(server, None, own(), tx);
        let got: Vec<_> = (0..4).map(|_| events.recv_timeout(WAIT).unwrap()).collect();
        let dropped = Disconnected(Offline::Dropped);
        assert_eq!(got, [Connected, Changed, Changed, dropped]);
    }
}
