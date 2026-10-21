//! Automatic snapshots: a while after the last change, and once more on shutdown.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::Utc;
use nudo_core::backup::{self, Snapshot};
use nudo_core::config;
use serde::Serialize;

use crate::AppState;

#[derive(Debug, Clone)]
pub struct BackupSettings {
    pub dir: PathBuf,
    /// Most recent snapshots to keep.
    pub keep: usize,
    /// Also keep the newest snapshot of each of the last `days` days.
    pub days: u32,
    /// Quiet time after the last change before taking a snapshot.
    pub delay: Duration,
}

impl BackupSettings {
    pub const DEFAULT_KEEP: usize = config::DEFAULT_BACKUP_KEEP;
    pub const DEFAULT_DAYS: u32 = config::DEFAULT_BACKUP_DAYS;
    pub const DEFAULT_DELAY: Duration = Duration::from_secs(config::DEFAULT_BACKUP_DELAY_SECS);
}

pub(crate) struct Backups {
    pub(crate) settings: BackupSettings,
    state: Mutex<State>,
}

struct State {
    /// Store change counter covered by the last snapshot.
    saved_changes: u64,
    last_error: Option<String>,
}

#[derive(Debug, Serialize)]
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

impl Backups {
    pub(crate) fn new(settings: BackupSettings, saved_changes: u64) -> Self {
        Backups {
            settings,
            state: Mutex::new(State {
                saved_changes,
                last_error: None,
            }),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }
}

impl AppState {
    /// Takes a snapshot now and prunes old ones. Blocking: call from a blocking context.
    pub fn backup_now(&self) -> Result<Snapshot, String> {
        let backups = self.backups.as_ref().ok_or("backups are disabled")?;
        let settings = &backups.settings;

        let result = {
            let store = self.store();
            let changes = store.change_counter();
            store.snapshot(&settings.dir).map(|s| (s, changes))
        };
        let mut state = backups.state();
        match result {
            Ok((snapshot, changes)) => {
                state.saved_changes = changes;
                state.last_error = None;
                tracing::info!(
                    "backup: {} ({} bytes)",
                    snapshot.path.display(),
                    snapshot.size
                );
                if let Err(err) =
                    backup::prune(&settings.dir, settings.keep, settings.days, Utc::now())
                {
                    tracing::warn!("backup: pruning {} failed: {err}", settings.dir.display());
                }
                Ok(snapshot)
            }
            Err(err) => {
                let message = format!("snapshot into {} failed: {err}", settings.dir.display());
                tracing::error!("backup: {message}");
                state.last_error = Some(message.clone());
                Err(message)
            }
        }
    }

    pub fn backup_status(&self) -> BackupStatus {
        let Some(backups) = &self.backups else {
            return BackupStatus {
                enabled: false,
                dir: None,
                keep: 0,
                days: 0,
                delay_secs: 0,
                count: 0,
                latest: None,
                pending: false,
                last_error: None,
            };
        };
        let settings = &backups.settings;
        let snapshots = backup::list(&settings.dir).unwrap_or_default();
        let changes = self.store().change_counter();
        let state = backups.state();
        BackupStatus {
            enabled: true,
            dir: Some(settings.dir.clone()),
            keep: settings.keep,
            days: settings.days,
            delay_secs: settings.delay.as_secs(),
            count: snapshots.len(),
            latest: snapshots.into_iter().next(),
            pending: changes != state.saved_changes,
            last_error: state.last_error.clone(),
        }
    }

    fn has_pending_changes(&self) -> bool {
        let Some(backups) = &self.backups else {
            return false;
        };
        let changes = self.store().change_counter();
        changes != backups.state().saved_changes
    }

    /// Runs until shutdown: snapshots once the database has been quiet for `delay` after a
    /// change, and once more at the end if anything is still unsaved. Also takes a first
    /// snapshot when the folder has none.
    pub async fn run_backups(self) {
        let Some(backups) = &self.backups else {
            return;
        };
        let delay = backups.settings.delay;
        let tick = delay.clamp(Duration::from_millis(50), Duration::from_secs(5));

        if backup::list(&backups.settings.dir).map_or(true, |s| s.is_empty()) {
            self.backup_blocking().await;
        }

        let mut seen = self.store().change_counter();
        let mut changed_at = Instant::now();
        loop {
            tokio::select! {
                _ = tokio::time::sleep(tick) => {}
                _ = self.shutdown_requested() => break,
            }
            let changes = self.store().change_counter();
            if changes != seen {
                seen = changes;
                changed_at = Instant::now();
            }
            if changed_at.elapsed() >= delay && self.has_pending_changes() {
                self.backup_blocking().await;
            }
        }

        if self.has_pending_changes() {
            self.backup_blocking().await;
        }
    }

    async fn backup_blocking(&self) {
        let state = self.clone();
        // Errors are logged and kept in the status; the loop just tries again later.
        let _ = tokio::task::spawn_blocking(move || state.backup_now()).await;
    }
}
