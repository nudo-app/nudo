//! What the live stream announces that the state cares about: which task changed and
//! how, and why the connection is down. The stream itself is followed in `runtime/live.rs`.

use nudo_core::model::{ProjectId, TaskId};

/// What happened to one task, as the server announced it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskChange {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Created,
    Updated,
    Deleted,
}

/// Why the live connection is down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offline {
    /// The server rejected the token (401).
    Unauthorized,
    /// The server knows the token, and its session was revoked (401 `session_revoked`).
    /// Unlike the others it does not pass: the TUI stops trying.
    Revoked,
    /// The server refused access (403).
    Forbidden,
    /// The server blocked this address for failing too often (429).
    Blocked,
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
            Self::Unauthorized => fl!("tui-live-unauthorized"),
            Self::Forbidden => fl!("tui-live-forbidden"),
            Self::Blocked => fl!("tui-live-blocked"),
            Self::Revoked => fl!("tui-live-revoked"),
            Self::Unreachable => fl!("tui-live-unreachable"),
            Self::Status(code) => fl!("tui-live-offline-http", code = code),
            Self::Dropped => fl!("tui-live-offline"),
        }
    }

    /// Whether retrying soon is pointless: the token only changes with the config.
    pub(in crate::tui) fn is_auth(self) -> bool {
        matches!(self, Self::Unauthorized | Self::Forbidden | Self::Blocked)
    }

    /// Whether retrying is pointless until the user acts: a revoked session stays so, and
    /// only `nudo login` gives the device a new one.
    pub(in crate::tui) fn is_final(self) -> bool {
        self == Self::Revoked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reason_to_be_offline_has_its_own_label() {
        let labels: std::collections::HashSet<String> = [
            Offline::Unauthorized,
            Offline::Forbidden,
            Offline::Blocked,
            Offline::Revoked,
            Offline::Unreachable,
            Offline::Status(502),
            Offline::Dropped,
        ]
        .into_iter()
        .map(Offline::label)
        .collect();
        assert_eq!(labels.len(), 7, "{labels:?}");
        assert!(
            labels.iter().any(|label| label.contains("502")),
            "{labels:?}"
        );
    }
}
