//! Database snapshots. The types describe them over the API; taking, listing and pruning
//! them needs the `store` feature.

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[cfg(feature = "store")]
mod snapshots;

#[cfg(feature = "store")]
pub use snapshots::{file_name, list, prune, verify};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub path: PathBuf,
    pub taken_at: DateTime<Utc>,
    pub size: u64,
}

/// What `GET /backup` reports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackupStatus {
    pub enabled: bool,
    pub dir: Option<PathBuf>,
    pub keep: usize,
    pub days: u32,
    pub delay_secs: u64,
    pub count: usize,
    pub latest: Option<Snapshot>,
    /// There are changes not covered by any snapshot yet.
    pub pending: bool,
    pub last_error: Option<String>,
}

impl BackupStatus {
    pub fn disabled() -> Self {
        BackupStatus {
            enabled: false,
            dir: None,
            keep: 0,
            days: 0,
            delay_secs: 0,
            count: 0,
            latest: None,
            pending: false,
            last_error: None,
        }
    }
}
