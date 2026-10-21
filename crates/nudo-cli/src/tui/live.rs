//! Live updates: a background thread follows the server's `/events` stream and tells
//! the TUI when something changed, reconnecting when the connection drops.

use std::io::{BufRead, BufReader};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use ureq::Agent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveEvent {
    Connected,
    Disconnected(Offline),
    /// Something changed on the server; reload.
    Changed,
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
            Offline::Unauthorized => "unauthorized".into(),
            Offline::Forbidden => "forbidden".into(),
            Offline::Unreachable => "unreachable".into(),
            Offline::Status(code) => format!("offline (HTTP {code})"),
            Offline::Dropped => "offline".into(),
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
                while let Ok(line) = lines.recv_timeout(SILENCE_LIMIT) {
                    if line.starts_with("event:") && tx.send(LiveEvent::Changed).is_err() {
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
}
