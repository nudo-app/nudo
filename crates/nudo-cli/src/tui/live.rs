//! Live updates: a background thread follows the server's `/events` stream and tells
//! the TUI when something changed, reconnecting when the connection drops.

use std::io::{BufRead, BufReader};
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

pub fn spawn(server: String, token: Option<String>) -> Receiver<LiveEvent> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || follow(&server, token.as_deref(), &tx));
    rx
}

fn follow(server: &str, token: Option<&str>, tx: &Sender<LiveEvent>) {
    // No timeout on the body: the stream stays open; silence is watched below.
    let agent: Agent = Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_recv_response(Some(CONNECT_TIMEOUT))
        .build()
        .into();
    loop {
        let mut request = agent
            .get(format!("{server}/events"))
            .header("Accept", "text/event-stream");
        if let Some(token) = token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        let reason = match request.call() {
            Err(_) => Offline::Unreachable,
            Ok(response) if !response.status().is_success() => {
                reason_for(response.status().as_u16())
            }
            Ok(response) => {
                if tx.send(LiveEvent::Connected).is_err() {
                    return;
                }
                // Changes made while we were offline are picked up by this reload.
                let _ = tx.send(LiveEvent::Changed);
                // Lines are read on their own thread so a read that never returns can be
                // abandoned; that thread ends once its read fails or it has nowhere to send.
                let (lines_tx, lines) = mpsc::channel();
                let reader = BufReader::new(response.into_body().into_reader());
                std::thread::spawn(move || {
                    for line in reader.lines() {
                        let Ok(line) = line else { break };
                        if lines_tx.send(line).is_err() {
                            break;
                        }
                    }
                });
                // Ends on silence or when the stream closes.
                // The `event:` line comes first and its `data:` line follows.
                let mut name: Option<String> = None;
                while let Ok(line) = lines.recv_timeout(SILENCE_LIMIT) {
                    let event = if let Some(next) = line.strip_prefix("event:") {
                        // A name whose data never came still means something changed.
                        name.replace(next.trim().to_string())
                            .map(|_| LiveEvent::Changed)
                    } else if let Some(data) = line.strip_prefix("data:") {
                        name.take().map(|name| parse_event(&name, data.trim()))
                    } else if line.is_empty() {
                        name.take().map(|_| LiveEvent::Changed)
                    } else {
                        None
                    };
                    if let Some(event) = event
                        && tx.send(event).is_err()
                    {
                        return;
                    }
                }
                Offline::Dropped
            }
        };
        if tx.send(LiveEvent::Disconnected(reason)).is_err() {
            return;
        }
        std::thread::sleep(if reason.is_auth() { AUTH_RETRY } else { RETRY });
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
}
