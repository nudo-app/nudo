//! Live updates: a background thread follows the server's `/events` stream and tells
//! the TUI when something changed, reconnecting when the connection drops.

use std::io::{BufRead, BufReader};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use ureq::Agent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveEvent {
    Connected,
    Disconnected,
    /// Something changed on the server; reload.
    Changed,
}

const RETRY: Duration = Duration::from_secs(3);

pub fn spawn(server: String, token: Option<String>) -> Receiver<LiveEvent> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || follow(&server, token.as_deref(), &tx));
    rx
}

fn follow(server: &str, token: Option<&str>, tx: &Sender<LiveEvent>) {
    // No global timeout: the stream stays open; the server sends keep-alives.
    let agent: Agent = Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    loop {
        let mut request = agent
            .get(format!("{server}/events"))
            .header("Accept", "text/event-stream");
        if let Some(token) = token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        if let Ok(response) = request.call()
            && response.status().is_success()
        {
            if tx.send(LiveEvent::Connected).is_err() {
                return;
            }
            // Changes made while we were offline are picked up by this reload.
            let _ = tx.send(LiveEvent::Changed);
            let reader = BufReader::new(response.into_body().into_reader());
            for line in reader.lines() {
                let Ok(line) = line else { break };
                if line.starts_with("event:") && tx.send(LiveEvent::Changed).is_err() {
                    return;
                }
            }
        }
        if tx.send(LiveEvent::Disconnected).is_err() {
            return;
        }
        std::thread::sleep(RETRY);
    }
}
