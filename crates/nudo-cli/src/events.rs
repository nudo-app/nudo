//! The `/events` stream of the server, followed on one long-lived connection of its own:
//! the TUI (`tui/runtime/live.rs`) and `nudo watch` read it through [`follow`] (ADR 0101).
//!
//! It reconnects with a growing pause when the connection drops and renews the stream every
//! [`STREAM_MAX_AGE`]. What it says, it says as [`Feed`]s, in the order they happen; what each
//! reader makes of them is its own business, including whether its own session's events matter.

use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Read};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use nudo_core::api;
use ureq::Agent;

use crate::client::is_unreachable;

/// Why the live connection is down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offline {
    /// The server rejected the token (401).
    Unauthorized,
    /// The server knows the token, and its session was revoked (401 `session_revoked`).
    /// Unlike the others it does not pass: the stream stops trying.
    Revoked,
    /// The server refused access (403).
    Forbidden,
    /// The server blocked this address for failing too often (429).
    Blocked,
    /// No response at all: connection refused, DNS failure or timeout.
    Unreachable,
    /// The server answered, but not with valid HTTP (TLS, a proxy in the way…): the reason.
    Transport(Arc<str>),
    /// Any other non-success status.
    Status(u16),
    /// The stream was open and then closed or went silent.
    Dropped,
}

impl Offline {
    pub fn label(&self) -> String {
        match self {
            Self::Unauthorized => fl!("tui-live-unauthorized"),
            Self::Forbidden => fl!("tui-live-forbidden"),
            Self::Blocked => fl!("tui-live-blocked"),
            Self::Revoked => fl!("tui-live-revoked"),
            Self::Unreachable => fl!("tui-live-unreachable"),
            Self::Transport(_) => fl!("tui-live-transport"),
            Self::Status(code) => fl!("tui-live-offline-http", code = code),
            Self::Dropped => fl!("tui-live-offline"),
        }
    }

    /// The label, with the full reason when there is one: for `nudo watch`, which has the
    /// room the header does not.
    pub fn describe(&self) -> String {
        match self {
            Self::Transport(reason) => fl!("live-transport-reason", reason = reason.to_string()),
            _ => self.label(),
        }
    }

    /// Whether retrying soon is pointless: the token only changes with the config.
    pub(crate) fn is_auth(&self) -> bool {
        matches!(self, Self::Unauthorized | Self::Forbidden | Self::Blocked)
    }

    /// Whether retrying is pointless until the user acts: a revoked session stays so, and
    /// only `nudo login` gives the device a new one.
    pub(crate) fn is_final(&self) -> bool {
        *self == Self::Revoked
    }
}

/// What [`follow`] reports.
#[derive(Debug, Clone, PartialEq)]
pub enum Feed {
    /// A stream is open after the connection was down, or for the first time. Not sent when
    /// a stream that reached [`STREAM_MAX_AGE`] is replaced by the next one.
    Connected,
    /// A stream was opened: the first one, one after a failure or one that replaced an old
    /// one. Unless it `resumed`, whatever changed while there was none is missing: this is
    /// the cue to reload. A stream resumes when a cursor was sent and the server says it
    /// keeps a log ([`api::RESUMABLE_HEADER`]): what was missed then comes down the stream.
    Opened { resumed: bool },
    /// The connection is down, and why. It is tried again after a pause, unless the reason is
    /// final.
    Disconnected(Offline),
    /// An event of the server, with the session that caused it.
    Event(Box<api::EventEnvelope>),
    /// Something came that is not an event this client reads: one of a newer server, a
    /// broken one or a line that was too long. It says only that something changed.
    Unreadable,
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

/// Follows the `/events` stream of `server` until `emit` says to stop, by returning `false`,
/// or the server says the session is revoked: it blocks the thread that calls it. See
/// [`follow`].
pub(crate) fn follow_server(
    server: String,
    token: Option<String>,
    since: Option<String>,
    emit: impl FnMut(Feed) -> bool,
) {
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
        limits,
        since,
        pause,
        emit,
    );
}

/// `pause` plus or minus up to a fifth of it, as `random` says.
fn jittered(pause: Duration, random: u64) -> Duration {
    // The top 32 bits make an `f64` in [0, 1).
    let top = u32::try_from(random >> 32).unwrap_or(u32::MAX);
    let unit = f64::from(top) / 4_294_967_296.0;
    pause.mul_f64(0.8 + 0.4 * unit)
}

/// An open stream, and what the server said of its log in the head of the response.
struct Opening {
    stream: Stream,
    /// The server resumes streams (it sent [`api::RESUMABLE_HEADER`]).
    resumable: bool,
    /// The newest event of its log when the stream opened ([`api::CURSOR_HEADER`]).
    head: Option<String>,
}

/// Opens the `/events` stream of `server`, each time it is called, after the event whose
/// cursor it is given, if any. The stream is cut `max_age` after the call.
fn connector(
    server: String,
    token: Option<String>,
    max_age: Duration,
) -> impl FnMut(Option<&str>) -> Result<Opening, Offline> {
    // The body has no idle timeout (ureq has none): `read_stream` watches the silence, and
    // `max_age` is what ends a read that stays blocked after it gave up.
    let agent: Agent = Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_recv_response(Some(CONNECT_TIMEOUT))
        .timeout_recv_body(Some(max_age))
        .build()
        .into();
    move |last_event_id| {
        let mut request = agent
            .get(format!("{server}/events"))
            .header("Accept", "text/event-stream");
        if let Some(token) = &token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        if let Some(cursor) = last_event_id {
            request = request.header("Last-Event-ID", cursor);
        }
        match request.call() {
            Err(e) if is_unreachable(&e) => Err(Offline::Unreachable),
            Err(e) => Err(Offline::Transport(e.to_string().into())),
            Ok(response) if !response.status().is_success() => {
                let status = response.status().as_u16();
                if status == 401 && says_revoked(response) {
                    Err(Offline::Revoked)
                } else {
                    Err(reason_for(status))
                }
            }
            Ok(response) => {
                let headers = response.headers();
                let resumable = headers.contains_key(api::RESUMABLE_HEADER);
                let head = headers
                    .get(api::CURSOR_HEADER)
                    .and_then(|value| value.to_str().ok())
                    .map(String::from);
                Ok(Opening {
                    stream: Box::new(response.into_body().into_reader()),
                    resumable,
                    head,
                })
            }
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
    fn next(&mut self, reason: &Offline) -> Duration {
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
/// reload, or not even that when the server resumes it. Each time, it asks to go on after
/// the last cursor it saw, or after `since` before any. A stream with no line for `limits.silence` is taken as dead. Each thing that
/// happens goes to `emit` as a [`Feed`], and it returns `false` once nobody wants more:
/// that ends this, and so does the server saying the session is revoked, which does not
/// pass.
fn follow(
    mut connect: impl FnMut(Option<&str>) -> Result<Opening, Offline>,
    limits: Limits,
    since: Option<String>,
    mut pause: impl FnMut(Duration),
    mut emit: impl FnMut(Feed) -> bool,
) {
    let mut backoff = Backoff::default();
    // The last event seen, which is where to go on from.
    let mut cursor = since;
    // Whether the reader still thinks it is connected: the last stream was only renewed.
    let mut renewing = false;
    loop {
        let opened = Instant::now();
        let reason = match connect(cursor.as_deref()) {
            Err(reason) => {
                renewing = false;
                reason
            }
            Ok(Opening {
                stream,
                resumable,
                head,
            }) => {
                let resumed = cursor.is_some() && resumable;
                // With no cursor yet, the head of the log is where to go on from: a stream
                // that sees no event can then be resumed too.
                if cursor.is_none() {
                    cursor.clone_from(&head);
                }
                if !renewing && !emit(Feed::Connected) {
                    return;
                }
                renewing = false;
                // Changes made while we were offline, or in the gap of a renewal, are
                // for the reader to pick up, unless the stream brings them.
                if !emit(Feed::Opened { resumed }) {
                    return;
                }
                let mut remembering = |feed: Feed| {
                    remember(&mut cursor, head.as_deref(), &feed);
                    emit(feed)
                };
                let (end, brought_lines) = read_stream(stream, (limits, opened), &mut remembering);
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
        let is_final = reason.is_final();
        let wait = backoff.next(&reason);
        if !emit(Feed::Disconnected(reason)) || is_final {
            return;
        }
        pause(wait);
    }
}

/// Keeps in `cursor` where `feed` leaves the stream: the cursor of an event that has one, or
/// the `head` of the log after a `resync`, which replaces a cursor the server did not have.
fn remember(cursor: &mut Option<String>, head: Option<&str>, feed: &Feed) {
    let Feed::Event(envelope) = feed else {
        return;
    };
    match (&envelope.cursor, &envelope.event) {
        (Some(seen), _) => *cursor = Some(seen.clone()),
        (None, api::Event::Resync) => *cursor = head.map(String::from),
        (None, _) => {}
    }
}

/// How a stream ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StreamEnd {
    /// Nobody wants more events.
    Gone,
    /// No line for the silence limit.
    Silent,
    /// The server, or the network, closed it.
    Closed,
    /// It had lived as long as it may: not a failure.
    Aged,
}

/// Sends the events of an open stream to `emit` until it closes or goes silent. `life` is
/// the limits and when the stream was opened. Says how it ended and whether it brought at
/// least one line.
fn read_stream(
    stream: Stream,
    life: (Limits, Instant),
    emit: &mut impl FnMut(Feed) -> bool,
) -> (StreamEnd, bool) {
    let (limits, opened) = life;
    // Lines are read on their own thread so a read that never returns can be abandoned;
    // that thread ends once its read fails or it has nowhere to send.
    let (lines_tx, lines) = mpsc::channel();
    std::thread::spawn(move || read_lines(stream, MAX_LINE, &lines_tx));
    let mut parser = Parser::default();
    let mut brought_lines = false;
    let end = loop {
        match lines.recv_timeout(limits.silence) {
            Ok(line) => {
                brought_lines = true;
                if let Some(feed) = parser.line(&line)
                    && !emit(feed)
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
fn read_lines(stream: Stream, max: usize, tx: &mpsc::Sender<String>) {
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

/// Turns the lines of the stream into [`Feed`]s. The `event:` line comes first and its
/// `data:` line follows.
#[derive(Debug, Default)]
struct Parser {
    /// The name of the event whose data has not come yet.
    name: Option<String>,
}

impl Parser {
    fn line(&mut self, line: &str) -> Option<Feed> {
        if let Some(next) = line.strip_prefix("event:") {
            // A name whose data never came still means something changed.
            self.name
                .replace(next.trim().to_string())
                .map(|_| Feed::Unreadable)
        } else if let Some(data) = line.strip_prefix("data:") {
            let name = self.name.take()?;
            Some(read_event(&name, data.trim()))
        } else if line.is_empty() {
            self.name.take().map(|_| Feed::Unreadable)
        } else {
            None
        }
    }
}

/// The event that `data` says it is, if it parses and is the one `name` announced; an
/// event of a newer server, for one, is only [`Feed::Unreadable`].
fn read_event(name: &str, data: &str) -> Feed {
    match serde_json::from_str::<api::EventEnvelope>(data) {
        Ok(envelope) if envelope.event.name() == name => Feed::Event(Box::new(envelope)),
        _ => Feed::Unreadable,
    }
}

/// A server that answers one request, for the tests of this and of its readers.
#[cfg(test)]
pub(crate) mod testing {
    use std::io::{BufRead, BufReader};
    use std::sync::mpsc::{self, Receiver};

    /// Answers one request with `reply`, and sends the head of the request, lowercased,
    /// down the channel.
    pub(crate) fn one_reply(reply: String) -> (String, Receiver<String>) {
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

    pub(crate) fn status(line: &str) -> String {
        format!("HTTP/1.1 {line}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
    }

    pub(crate) fn stream_of(body: &str) -> String {
        let length = body.len();
        format!(
            "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncontent-length: {length}\r\n\r\n{body}"
        )
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, Sender, TryRecvError};

    use super::testing::{one_reply, status, stream_of};
    use super::*;

    #[test]
    fn every_reason_to_be_offline_has_its_own_label() {
        let labels: std::collections::HashSet<String> = [
            Offline::Unauthorized,
            Offline::Forbidden,
            Offline::Blocked,
            Offline::Revoked,
            Offline::Unreachable,
            Offline::Transport("bad certificate".into()),
            Offline::Status(502),
            Offline::Dropped,
        ]
        .iter()
        .map(Offline::label)
        .collect();
        assert_eq!(labels.len(), 8, "{labels:?}");
        assert!(
            labels.iter().any(|label| label.contains("502")),
            "{labels:?}"
        );
    }

    #[test]
    fn rejected_statuses_name_their_reason() {
        assert_eq!(reason_for(401), Offline::Unauthorized);
        assert_eq!(reason_for(403), Offline::Forbidden);
        assert_eq!(reason_for(429), Offline::Blocked);
        assert_eq!(reason_for(502), Offline::Status(502));
    }

    fn envelope(event: api::Event) -> api::EventEnvelope {
        event.into()
    }

    #[test]
    fn a_name_and_its_data_make_one_event() {
        let event = api::Event::Resync;
        let mut parser = Parser::default();
        assert_eq!(parser.line("event: resync"), None);
        let data = format!("data: {}", serde_json::to_string(&event).unwrap());
        assert_eq!(
            parser.line(&data),
            Some(Feed::Event(Box::new(envelope(event))))
        );
        assert_eq!(parser.line(""), None, "the event is over");
    }

    #[test]
    fn the_session_of_an_event_comes_with_it() {
        let session = Some(uuid::Uuid::now_v7());
        let sent = api::EventEnvelope {
            event: api::Event::Resync,
            session_id: session,
            cursor: None,
        };
        let mut parser = Parser::default();
        assert_eq!(parser.line("event: resync"), None);
        let data = format!("data: {}", serde_json::to_string(&sent).unwrap());
        assert_eq!(parser.line(&data), Some(Feed::Event(Box::new(sent))));
    }

    #[test]
    fn data_that_is_not_the_named_event_is_unreadable() {
        let data = serde_json::to_string(&api::Event::Resync).unwrap();
        assert_eq!(read_event("task_created", &data), Feed::Unreadable);
        assert_eq!(read_event("something_new", &data), Feed::Unreadable);
        assert_eq!(read_event("task_created", "{not json"), Feed::Unreadable);
        let future = r#"{"type":"from_the_future"}"#;
        assert_eq!(read_event("from_the_future", future), Feed::Unreadable);
    }

    #[test]
    fn a_name_whose_data_never_came_is_unreadable() {
        let mut parser = Parser::default();
        assert_eq!(parser.line("event: resync"), None);
        assert_eq!(parser.line("event: task_created"), Some(Feed::Unreadable));
        assert_eq!(parser.line(""), Some(Feed::Unreadable));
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
        assert_eq!(parser.line("data: {}"), Some(Feed::Unreadable));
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
        let mut parser = Parser::default();
        let feeds: Vec<_> = lines.iter().filter_map(|l| parser.line(l)).collect();
        assert_eq!(feeds, [Feed::Unreadable]);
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
            assert_eq!(backoff.next(&reason), AUTH_RETRY, "{reason:?}");
        }
        assert!(Offline::Revoked.is_final());
        assert!(!Offline::Unauthorized.is_final());
        for reason in [
            Offline::Unreachable,
            Offline::Transport("x".into()),
            Offline::Status(502),
            Offline::Dropped,
        ] {
            assert_eq!(Backoff::default().next(&reason), RETRY, "{reason:?}");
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
        events: Receiver<Feed>,
        pauses: Receiver<Duration>,
        gate: Sender<()>,
        thread: std::thread::JoinHandle<()>,
        /// The cursor each connection was asked to go on from.
        sent: Receiver<Option<String>>,
    }

    /// Streams of a server that keeps no log.
    fn unresumable(script: Vec<Result<Stream, Offline>>) -> Vec<Result<Opening, Offline>> {
        script
            .into_iter()
            .map(|r| r.map(|stream| opening(stream, false, None)))
            .collect()
    }

    fn following(script: Vec<Result<Stream, Offline>>, silence: Duration) -> Following {
        let max_age = Duration::from_secs(3600);
        following_within(script, Limits { silence, max_age })
    }

    fn following_within(script: Vec<Result<Stream, Offline>>, limits: Limits) -> Following {
        following_from(unresumable(script), limits, None)
    }

    fn following_from(
        script: Vec<Result<Opening, Offline>>,
        limits: Limits,
        since: Option<String>,
    ) -> Following {
        let (sent_tx, sent) = mpsc::channel();
        let (tx, events) = mpsc::channel();
        let (paused, pauses) = mpsc::channel();
        let (gate, closed) = mpsc::channel::<()>();
        let mut script = script.into_iter();
        let connect = move |cursor: Option<&str>| {
            let _ = sent_tx.send(cursor.map(String::from));
            script.next().unwrap_or_else(|| {
                let _ = closed.recv();
                Err(Offline::Unreachable)
            })
        };
        let pause = move |time| paused.send(time).unwrap();
        let thread = std::thread::spawn(move || {
            follow(connect, limits, since, pause, |feed| tx.send(feed).is_ok());
        });
        Following {
            events,
            pauses,
            gate,
            thread,
            sent,
        }
    }

    impl Following {
        fn next(&self, count: usize) -> Vec<Feed> {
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

    use Feed::{Connected, Disconnected};

    const OPENED: Feed = Feed::Opened { resumed: false };
    const RESUMED: Feed = Feed::Opened { resumed: true };

    #[test]
    fn a_stream_brings_its_events_and_is_opened_again_once_it_ends() {
        let deleted = api::Event::TaskDeleted {
            id: nudo_core::model::TaskId::now_v7(),
            project_id: nudo_core::model::ProjectId::now_v7(),
        };
        let data = serde_json::to_string(&deleted).unwrap();
        let body = format!("event: task_deleted\ndata: {data}\n\n");
        let f = following(vec![Ok(text(&body)), Ok(text(""))], WAIT);
        let created = Feed::Event(Box::new(deleted.into()));
        let dropped = Disconnected(Offline::Dropped);
        assert_eq!(f.next(4), [Connected, OPENED, created, dropped.clone()]);
        assert_eq!(f.pause(), RETRY);
        // With a cue to reload for what changed while it was closed.
        assert_eq!(f.next(3), [Connected, OPENED, dropped]);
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
        let f = following(
            reasons.iter().map(|reason| Err(reason.clone())).collect(),
            WAIT,
        );
        for (reason, pause) in reasons
            .into_iter()
            .zip([AUTH_RETRY, AUTH_RETRY, RETRY, 2 * RETRY])
        {
            assert_eq!(f.next(1), [Disconnected(reason.clone())]);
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
            [
                Connected,
                OPENED,
                Feed::Unreadable,
                Disconnected(Offline::Dropped)
            ]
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
                [Connected, OPENED, Disconnected(Offline::Dropped)]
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
        // The second stream stays open, so it never ages by ending late.
        let (line, live) = piped();
        let f = following_within(vec![Ok(old), Ok(live)], limits);
        // No `Connected` the second time, and no `Disconnected` in between.
        assert_eq!(f.next(3), [Connected, OPENED, OPENED]);
        // A pause would have been sent before the second `Opened`.
        assert!(matches!(f.pauses.try_recv(), Err(TryRecvError::Empty)));
        drop(line);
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
            [Connected, OPENED, Disconnected(Offline::Dropped)]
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
            [Connected, OPENED, Disconnected(Offline::Dropped)]
        );
        assert_eq!(f.pause(), RETRY);
        assert_eq!(f.next(2), [Connected, OPENED]);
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
        assert_eq!(first, [Connected, OPENED]);
        drop(events);
        line.send("event: resync".into()).unwrap();
        line.send(String::new()).unwrap();
        thread.join().unwrap();
        drop(gate);

        // As it connects, or after a refusal.
        let (tx, events) = mpsc::channel::<Feed>();
        drop(events);
        let no_pause = |_| panic!("nobody listens");
        let mut opened = 0;
        let connect = |_: Option<&str>| {
            opened += 1;
            Ok(opening(text(""), false, None))
        };
        let limits = Limits {
            silence: WAIT,
            max_age: WAIT,
        };
        follow(connect, limits, None, no_pause, |feed| {
            tx.send(feed).is_ok()
        });
        assert_eq!(opened, 1);
        follow(
            |_| Err(Offline::Unreachable),
            limits,
            None,
            no_pause,
            |feed| tx.send(feed).is_ok(),
        );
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
                connector(server, None, STREAM_MAX_AGE)(None).err(),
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
                connector(server, None, STREAM_MAX_AGE)(None).err(),
                Some(reason),
                "{body}"
            );
        }
    }

    #[test]
    fn the_connector_reaches_a_server_mounted_under_a_path() {
        let client = crate::client::tests::nudod_under("/nudo");
        assert!(connector(client.server().to_string(), None, STREAM_MAX_AGE)(None).is_ok());
        // Outside the prefix there is no stream.
        let bare = client.server().trim_end_matches("/nudo").to_string();
        assert!(matches!(
            connector(bare, None, STREAM_MAX_AGE)(None),
            Err(Offline::Status(404))
        ));
    }

    #[test]
    fn the_connector_finds_nobody_on_a_closed_port() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        assert_eq!(
            connector(server, None, STREAM_MAX_AGE)(None).err(),
            Some(Offline::Unreachable)
        );
    }

    #[test]
    fn the_connector_tells_why_a_server_gave_no_valid_answer() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            use std::io::{BufRead, BufReader, Write};
            let (mut conn, _) = listener.accept().unwrap();
            // Read the request first: closing a socket with unread data resets the
            // connection on Windows, which would look like an unreachable server.
            let mut request = BufReader::new(conn.try_clone().unwrap());
            let mut line = String::new();
            while request.read_line(&mut line).unwrap() > 0 && line.trim_end() != "" {
                line.clear();
            }
            conn.write_all(b"not http\r\n\r\n").unwrap();
        });
        match connector(server, None, STREAM_MAX_AGE)(None).err() {
            Some(Offline::Transport(reason)) => assert!(!reason.is_empty()),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_connector_opens_the_stream_with_the_token() {
        let body = "event: resync\ndata: {}\n\n";
        let (server, heads) = one_reply(stream_of(body));
        let Opening { mut stream, .. } =
            connector(server, Some("secret".into()), STREAM_MAX_AGE)(None).unwrap();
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
        let Opening { mut stream, .. } =
            connector(server, None, Duration::from_millis(200))(None).unwrap();
        let started = Instant::now();
        assert!(stream.read_to_string(&mut String::new()).is_err());
        assert!(started.elapsed() < WAIT, "{:?}", started.elapsed());
        drop(release);
    }

    /// An event of the server with this cursor, as the stream says it.
    fn logged(cursor: &str) -> String {
        let envelope = api::EventEnvelope {
            cursor: Some(cursor.into()),
            ..api::Event::LabelsChanged {
                project_id: nudo_core::model::ProjectId::now_v7(),
            }
            .into()
        };
        let data = serde_json::to_string(&envelope).unwrap();
        format!("event: labels_changed\nid: {cursor}\ndata: {data}\n\n")
    }

    fn opening(stream: Stream, resumable: bool, head: Option<&str>) -> Opening {
        Opening {
            stream,
            resumable,
            head: head.map(String::from),
        }
    }

    fn resumable(body: &str) -> Opening {
        opening(text(body), true, None)
    }

    fn limits_of(max_age: Duration) -> Limits {
        Limits {
            silence: WAIT,
            max_age,
        }
    }

    #[test]
    fn a_reconnection_goes_on_after_the_last_cursor_seen() {
        let script = vec![
            Ok(resumable(&logged("1.a"))),
            Ok(resumable(&format!("{}{}", logged("2.a"), logged("3.a")))),
            Ok(resumable("")),
        ];
        let f = following_from(script, limits_of(WAIT), None);
        // The first connection has no cursor, so it cannot resume; the next ones do.
        assert_eq!(f.next(1), [Connected]);
        assert_eq!(f.next(1), [OPENED]);
        assert_eq!(f.next(2).len(), 2);
        assert_eq!(f.pause(), RETRY);
        assert_eq!(f.next(2), [Connected, RESUMED]);
        assert_eq!(f.next(3).len(), 3);
        assert_eq!(f.pause(), RETRY);
        assert_eq!(f.next(2), [Connected, RESUMED]);
        let sent: Vec<_> = (0..3).map(|_| f.sent.recv_timeout(WAIT).unwrap()).collect();
        assert_eq!(sent, [None, Some("1.a".into()), Some("3.a".into())]);
        f.stop();
    }

    #[test]
    fn a_renewal_goes_on_after_the_last_cursor_seen() {
        let old: Stream = Box::new(std::io::Read::chain(
            std::io::Cursor::new(logged("5.a").into_bytes()),
            EndsAfter(Duration::from_millis(60)),
        ));
        let (line, live) = piped();
        let script = vec![Ok(opening(old, true, None)), Ok(opening(live, true, None))];
        let f = following_from(script, limits_of(Duration::from_millis(20)), None);
        assert_eq!(f.next(1), [Connected]);
        assert_eq!(f.next(1), [OPENED]);
        assert!(matches!(f.next(1)[0], Feed::Event(_)));
        // No `Connected` and no pause: the stream is renewed and resumed.
        assert_eq!(f.next(1), [RESUMED]);
        assert!(matches!(f.pauses.try_recv(), Err(TryRecvError::Empty)));
        let sent: Vec<_> = (0..2).map(|_| f.sent.recv_timeout(WAIT).unwrap()).collect();
        assert_eq!(sent, [None, Some("5.a".into())]);
        drop(line);
        f.stop();
    }

    #[test]
    fn a_stream_resumes_only_if_the_server_says_so() {
        let since = Some("9.a".to_string());
        // An old server sends no header: what it was asked for does not count.
        let f = following_from(
            unresumable(vec![Ok(text(""))]),
            limits_of(WAIT),
            since.clone(),
        );
        assert_eq!(f.next(2), [Connected, OPENED]);
        assert_eq!(f.sent.recv_timeout(WAIT).unwrap(), since);
        f.stop();
        // A new one, asked for nothing, has nothing to resume.
        let f = following_from(vec![Ok(resumable(""))], limits_of(WAIT), None);
        assert_eq!(f.next(2), [Connected, OPENED]);
        f.stop();
        // A new one, asked for a cursor, resumes.
        let f = following_from(vec![Ok(resumable(""))], limits_of(WAIT), since);
        assert_eq!(f.next(2), [Connected, RESUMED]);
        f.stop();
    }

    #[test]
    fn a_resync_with_an_empty_log_forgets_the_cursor() {
        let script = vec![
            Ok(resumable(&logged("4.a"))),
            Ok(resumable("event: resync\ndata: {\"type\":\"resync\"}\n\n")),
            Ok(resumable("")),
        ];
        let f = following_from(script, limits_of(WAIT), None);
        f.next(1 + 1 + 2);
        f.pause();
        f.next(2 + 2);
        f.pause();
        f.next(2);
        let sent: Vec<_> = (0..3).map(|_| f.sent.recv_timeout(WAIT).unwrap()).collect();
        assert_eq!(sent, [None, Some("4.a".into()), None]);
        f.stop();
    }

    fn headed(body: &str, head: &str) -> Opening {
        opening(text(body), true, Some(head))
    }

    #[test]
    fn a_quiet_stream_is_resumed_from_the_head_of_the_log() {
        // The first stream sees no event; its renewal and the reconnection go on after the
        // head, which the first one told.
        let script = vec![
            Ok(headed("", "8.a")),
            Ok(headed("", "8.a")),
            Ok(headed("", "8.a")),
        ];
        let f = following_from(script, limits_of(WAIT), None);
        assert_eq!(
            f.next(3),
            [Connected, OPENED, Disconnected(Offline::Dropped)]
        );
        f.pause();
        assert_eq!(
            f.next(3),
            [Connected, RESUMED, Disconnected(Offline::Dropped)]
        );
        f.pause();
        assert_eq!(f.next(2), [Connected, RESUMED]);
        let sent: Vec<_> = (0..3).map(|_| f.sent.recv_timeout(WAIT).unwrap()).collect();
        assert_eq!(sent, [None, Some("8.a".into()), Some("8.a".into())]);
        f.stop();
    }

    #[test]
    fn an_event_wins_over_the_head_of_the_log() {
        let script = vec![
            Ok(headed("", "8.a")),
            Ok(headed(&logged("9.a"), "9.a")),
            Ok(headed("", "9.a")),
        ];
        let f = following_from(script, limits_of(WAIT), None);
        f.next(3);
        f.pause();
        f.next(4);
        f.pause();
        f.next(2);
        let sent: Vec<_> = (0..3).map(|_| f.sent.recv_timeout(WAIT).unwrap()).collect();
        assert_eq!(sent, [None, Some("8.a".into()), Some("9.a".into())]);
        f.stop();
    }

    #[test]
    fn after_a_resync_the_head_of_the_log_replaces_the_cursor_that_was_not_known() {
        let resync = "event: resync\ndata: {\"type\":\"resync\"}\n\n";
        let script = vec![Ok(headed(resync, "20.b")), Ok(headed("", "20.b"))];
        let f = following_from(script, limits_of(WAIT), Some("1.stale".into()));
        assert_eq!(f.next(4).len(), 4);
        f.pause();
        assert_eq!(f.next(2), [Connected, RESUMED]);
        let sent: Vec<_> = (0..2).map(|_| f.sent.recv_timeout(WAIT).unwrap()).collect();
        assert_eq!(sent, [Some("1.stale".into()), Some("20.b".into())]);
        f.stop();
    }

    #[test]
    fn the_connector_sends_the_cursor_and_reads_the_resumable_header() {
        let reply = |header: &str| {
            let head = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\n{header}content-length: 0\r\n\r\n"
            );
            one_reply(head)
        };
        let (server, heads) = reply("nudo-events-resumable: 1\r\nnudo-events-cursor: 3.t\r\n");
        let opened = connector(server, None, STREAM_MAX_AGE)(Some("7.x")).unwrap();
        assert!(opened.resumable);
        assert_eq!(opened.head.as_deref(), Some("3.t"));
        let head = heads.recv_timeout(WAIT).unwrap();
        assert!(head.contains("last-event-id: 7.x\r\n"), "{head}");
        let (server, heads) = reply("");
        let opened = connector(server, None, STREAM_MAX_AGE)(None).unwrap();
        assert!(!opened.resumable);
        assert_eq!(opened.head, None);
        let head = heads.recv_timeout(WAIT).unwrap();
        assert!(!head.contains("last-event-id"), "{head}");
    }

    #[test]
    fn follow_server_follows_the_stream_of_the_server() {
        let body = "event: resync\ndata: {\"type\":\"resync\"}\n\n";
        let (server, _heads) = one_reply(stream_of(body));
        let mut got = Vec::new();
        follow_server(server, None, None, |feed| {
            let ends = matches!(feed, Feed::Disconnected(_));
            got.push(feed);
            !ends
        });
        let resync = Feed::Event(Box::new(envelope(api::Event::Resync)));
        let dropped = Feed::Disconnected(Offline::Dropped);
        assert_eq!(got, [Feed::Connected, OPENED, resync, dropped]);
    }
}
