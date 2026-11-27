//! Database snapshots. The types describe them over the API; taking, listing and pruning
//! them needs the `store` feature.

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[cfg(feature = "store")]
mod snapshots;

#[cfg(feature = "store")]
pub use snapshots::{PendingSnapshot, Pruned, file_name, list, prune, verify};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub path: PathBuf,
    pub taken_at: DateTime<Utc>,
    pub size: u64,
    /// Taking it found the search index out of sync and rebuilt it, in the live database
    /// too. Only known when the snapshot is taken, so false in a listing.
    #[serde(default)]
    pub search_index_rebuilt: bool,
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
    /// When a backup last had to rebuild the search index, since the server started.
    #[serde(default)]
    pub search_index_rebuilt_at: Option<DateTime<Utc>>,
}

impl BackupStatus {
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            dir: None,
            keep: 0,
            days: 0,
            delay_secs: 0,
            count: 0,
            latest: None,
            pending: false,
            last_error: None,
            search_index_rebuilt_at: None,
        }
    }
}
