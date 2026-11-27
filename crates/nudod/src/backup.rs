//! Automatic snapshots: a while after the last change (at most 6 times the delay after the
//! first one), and once more on shutdown, after the loops have ended
//! ([`AppState::finish_backups`]). A shutdown that finished cleanly leaves a marker in the
//! backup folder, which the next start removes (ADR 0064).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

use chrono::{DateTime, Utc};
use nudo_core::backup::{self, BackupStatus, Snapshot};
use nudo_core::config;

use crate::AppState;

/// The debounce waits at most this many `delay`s after the first change, so a steady trickle of
/// writes cannot postpone the snapshot forever.
const MAX_WAIT_DELAYS: u32 = 6;

/// The file a clean shutdown leaves in the backup folder. It does not start with `nudo-`, so
/// listing and pruning snapshots ignore it.
const CLEAN_SHUTDOWN_MARKER: &str = ".nudo-clean-shutdown";

#[derive(Debug, Clone, thiserror::Error)]
pub enum BackupError {
    #[error("backups are disabled")]
    Disabled,
    #[error("snapshot into {} failed: {source}", dir.display())]
    Snapshot {
        dir: PathBuf,
        source: Arc<nudo_core::Error>,
    },
    /// The blocking task running the snapshot failed (holds the `JoinError` message).
    #[error("backup task failed: {0}")]
    Join(String),
}

impl BackupError {
    /// The text a client gets: no path, no SQLite or I/O message. The detail stays in the log.
    #[must_use]
    pub fn client_message(&self) -> &'static str {
        match self {
            Self::Disabled => "backups are disabled",
            Self::Snapshot { .. } | Self::Join(_) => "the snapshot failed; see the server log",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BackupSettings {
    pub dir: PathBuf,
    /// Most recent snapshots to keep.
    pub keep: usize,
    /// Also keep the newest snapshot of each of the last `days` days.
    pub days: u32,
    /// Quiet time after the last change before taking a snapshot. The wait never exceeds
    /// `MAX_WAIT_DELAYS` times this after the first change.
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
    /// Held for the whole of `backup_now`, prune included, so two snapshots never overlap.
    /// Lock order: `running`, then the store; nothing takes `running` with the store or
    /// `state` held.
    running: Mutex<()>,
}

/// Prunes old snapshots and logs what happened: a `warn` per snapshot it could not delete.
/// It never affects the result of the backup.
fn prune_and_log(settings: &BackupSettings) {
    match backup::prune(&settings.dir, settings.keep, settings.days, Utc::now()) {
        Ok(pruned) => {
            for err in &pruned.failed {
                tracing::warn!("backup: pruning failed: {err}");
            }
            if !pruned.deleted.is_empty() {
                tracing::info!("backup: pruned {} old snapshots", pruned.deleted.len());
            }
        }
        Err(err) => tracing::warn!("backup: pruning {} failed: {err}", settings.dir.display()),
    }
}

struct State {
    /// Store change counter covered by the last snapshot. `None`: the last run did not stop
    /// cleanly, so the database may hold changes no snapshot has, and one is needed.
    saved_changes: Option<u64>,
    last_error: Option<BackupError>,
    search_index_rebuilt_at: Option<DateTime<Utc>>,
}

impl Backups {
    pub(crate) fn new(settings: BackupSettings, saved_changes: u64) -> Self {
        Self {
            settings,
            state: Mutex::new(State {
                saved_changes: Some(saved_changes),
                last_error: None,
                search_index_rebuilt_at: None,
            }),
            running: Mutex::new(()),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Counts the rows a write changed, from counter `before` to `after`, as already saved,
    /// when nothing else was waiting for a snapshot: a write that is not worth a snapshot
    /// by itself (see [`AppState::write_unpublished`]) leaves nothing pending. If other
    /// changes were pending, the next snapshot has it anyway.
    pub(crate) fn absorb(&self, before: u64, after: u64) {
        let mut state = self.state();
        if state.saved_changes == Some(before) {
            state.saved_changes = Some(after);
        }
    }
}

impl AppState {
    /// Takes a snapshot now and prunes old ones. Blocking: call from a blocking context.
    pub(crate) fn backup_now(&self) -> Result<Snapshot, BackupError> {
        let backups = self.backups.as_ref().ok_or(BackupError::Disabled)?;
        let settings = &backups.settings;

        let _running = backups
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        match self.take_snapshot(&settings.dir) {
            Ok((snapshot, changes)) => {
                {
                    let mut state = backups.state();
                    state.saved_changes = Some(changes);
                    state.last_error = None;
                    if snapshot.search_index_rebuilt {
                        state.search_index_rebuilt_at = Some(snapshot.taken_at);
                    }
                }
                tracing::info!(
                    "backup: {} ({} bytes)",
                    snapshot.path.display(),
                    snapshot.size
                );
                prune_and_log(settings);
                Ok(snapshot)
            }
            Err(err) => {
                let err = BackupError::Snapshot {
                    dir: settings.dir.clone(),
                    source: Arc::new(err),
                };
                tracing::error!("backup: {err}");
                backups.state().last_error = Some(err.clone());
                Err(err)
            }
        }
    }

    /// Takes a snapshot into `dir`, and returns it with the change counter it covers. The
    /// store is locked only to copy the database and, if the copy's search index was out
    /// of sync, to rebuild the live one; verifying the copy and renaming it run without
    /// the lock, so requests are not held up meanwhile.
    fn take_snapshot(&self, dir: &Path) -> nudo_core::Result<(Snapshot, u64)> {
        // The counter is read under the same lock as the copy, so it matches what was copied.
        let (pending, mut changes) = {
            let store = self.store_blocking();
            (store.start_snapshot(dir)?, store.change_counter())
        };
        let search_index_rebuilt = pending.verify()?;
        if search_index_rebuilt {
            let store = self.store_blocking();
            let before = store.change_counter();
            store.rebuild_search_index()?;
            // The rebuild isn't a change to back up; writes made since the copy still are.
            changes += store.change_counter() - before;
        }
        Ok((pending.finish(search_index_rebuilt)?, changes))
    }

    /// The state of the backups. Blocking: call from a blocking context.
    pub(crate) fn backup_status(&self) -> BackupStatus {
        let Some(backups) = &self.backups else {
            return BackupStatus::disabled();
        };
        let settings = &backups.settings;
        let snapshots = backup::list(&settings.dir).unwrap_or_default();
        let changes = self.store_blocking().change_counter();
        let state = backups.state();
        BackupStatus {
            enabled: true,
            dir: Some(settings.dir.clone()),
            keep: settings.keep,
            days: settings.days,
            delay_secs: settings.delay.as_secs(),
            count: snapshots.len(),
            latest: snapshots.into_iter().next(),
            pending: state.saved_changes != Some(changes),
            last_error: state
                .last_error
                .as_ref()
                .map(|e| e.client_message().to_owned()),
            search_index_rebuilt_at: state.search_index_rebuilt_at,
        }
    }

    async fn has_pending_changes(&self) -> bool {
        let Some(backups) = &self.backups else {
            return false;
        };
        let changes = self.store().await.change_counter();
        backups.state().saved_changes != Some(changes)
    }

    /// Removes the marker of the last clean shutdown. A marker that was there means the last
    /// run stopped cleanly, so its snapshot is current; without one (or if it cannot be
    /// removed) a snapshot is needed.
    async fn forget_clean_shutdown(&self) {
        let Some(backups) = &self.backups else {
            return;
        };
        let marker = backups.settings.dir.join(CLEAN_SHUTDOWN_MARKER);
        let removed = tokio::task::spawn_blocking(move || std::fs::remove_file(marker))
            .await
            .map_err(std::io::Error::other)
            .and_then(|removed| removed);
        match removed {
            Ok(()) => {}
            Err(err) => {
                if err.kind() != std::io::ErrorKind::NotFound {
                    tracing::warn!("backup: removing the clean-shutdown marker failed: {err}");
                }
                backups.state().saved_changes = None;
            }
        }
    }

    /// Takes the last snapshot if anything is unsaved, and, when `drained` (the server
    /// stopped with every connection finished) and nothing is unsaved any more, leaves the
    /// clean-shutdown marker. Call it after [`AppState::run_backups`] has returned and the
    /// other loops have ended, so the snapshot has every write.
    pub async fn finish_backups(&self, drained: bool) {
        let Some(backups) = &self.backups else {
            return;
        };
        if self.has_pending_changes().await {
            self.backup_blocking().await;
        }
        if drained && !self.has_pending_changes().await {
            let marker = backups.settings.dir.join(CLEAN_SHUTDOWN_MARKER);
            let written = tokio::task::spawn_blocking(move || std::fs::write(marker, b""))
                .await
                .map_err(std::io::Error::other)
                .and_then(|written| written);
            if let Err(err) = written {
                tracing::warn!("backup: leaving the clean-shutdown marker failed: {err}");
            }
        }
    }

    /// Runs until shutdown: snapshots once the database has been quiet for `delay` after a
    /// change (or `MAX_WAIT_DELAYS` times that after the first one, if writes never stop). Also
    /// takes a first snapshot when the folder has none. Sleeps until a store call changes
    /// something. The last snapshot is [`AppState::finish_backups`], not part of this loop.
    pub async fn run_backups(self) {
        let Some(backups) = &self.backups else {
            return;
        };
        let delay = backups.settings.delay;

        self.forget_clean_shutdown().await;
        if self.dir_has_no_snapshots().await {
            self.backup_blocking().await;
        }

        let mut changes = self.changes.subscribe();
        // Writes made before the loop started.
        if self.has_pending_changes().await {
            changes.mark_changed();
        }
        loop {
            tokio::select! {
                changed = changes.changed() => if changed.is_err() { break },
                () = self.shutdown_requested() => break,
            }
            if !self.wait_for_quiet(&mut changes, delay).await {
                break;
            }
            if self.has_pending_changes().await {
                self.backup_blocking().await;
            }
        }
    }

    /// Debounce: waits until the store has been quiet for `delay`, but never longer than
    /// `MAX_WAIT_DELAYS` times `delay` from the call. Returns `false` when the loop must stop
    /// (the channel closed or shutdown was requested). The arithmetic saturates because `delay`
    /// comes from an unbounded number of seconds.
    async fn wait_for_quiet(&self, changes: &mut watch::Receiver<u64>, delay: Duration) -> bool {
        let started = Instant::now();
        let cap = delay.saturating_mul(MAX_WAIT_DELAYS);
        loop {
            let wait = delay.min(cap.saturating_sub(started.elapsed()));
            tokio::select! {
                () = tokio::time::sleep(wait) => return true,
                changed = changes.changed() => if changed.is_err() { return false },
                () = self.shutdown_requested() => return false,
            }
        }
    }

    /// Whether the backup folder has no snapshot. Reads the folder on a blocking thread.
    async fn dir_has_no_snapshots(&self) -> bool {
        let Some(backups) = &self.backups else {
            return false;
        };
        let dir = backups.settings.dir.clone();
        tokio::task::spawn_blocking(move || backup::list(&dir).map_or(true, |s| s.is_empty()))
            .await
            .unwrap_or(false)
    }

    async fn backup_blocking(&self) {
        let state = self.clone();
        // Snapshot errors are logged and kept in the status; the loop just tries again later.
        if let Err(err) = tokio::task::spawn_blocking(move || state.backup_now()).await {
            tracing::error!("backup: {}", BackupError::Join(err.to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_backups_each_finish_their_own_copy() {
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::new(nudo_core::Store::open_in_memory().unwrap(), None).with_backups(
            BackupSettings {
                dir: dir.path().to_path_buf(),
                keep: 100,
                days: 30,
                delay: Duration::from_secs(1),
            },
        );
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..8).map(|_| scope.spawn(|| state.backup_now())).collect();
            for handle in handles {
                handle.join().unwrap().unwrap();
            }
        });
        let leftovers: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .filter(|n| n.to_string_lossy().ends_with(".partial"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let snapshots = backup::list(dir.path()).unwrap();
        assert_ne!(snapshots.len(), 0);
        for snapshot in &snapshots {
            backup::verify(&snapshot.path).unwrap();
        }
        assert!(!state.backup_status().pending);
    }

    #[test]
    fn the_cap_of_an_enormous_delay_saturates() {
        assert_eq!(Duration::MAX.saturating_mul(MAX_WAIT_DELAYS), Duration::MAX);
    }

    #[test]
    fn an_io_error_names_its_path_in_the_log_but_not_to_the_client() {
        let io = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let err = BackupError::Snapshot {
            dir: PathBuf::from("/secret/backups"),
            source: Arc::new(nudo_core::Error::io("/secret/backups/x.db")(io)),
        };
        assert!(err.to_string().contains("/secret/backups/x.db"), "{err}");
        assert!(!err.client_message().contains("/secret"));
    }

    #[test]
    fn the_client_message_of_a_snapshot_error_has_no_path() {
        let err = BackupError::Snapshot {
            dir: PathBuf::from("/secret/backups"),
            source: Arc::new(nudo_core::Error::Invalid("disk full".into())),
        };
        assert!(err.to_string().contains("/secret/backups"));
        let message = err.client_message();
        assert!(!message.contains("/secret") && !message.contains("disk full"));
        let join = BackupError::Join("panicked at /x".into());
        assert_eq!(join.client_message(), message);
        assert_eq!(
            BackupError::Disabled.client_message(),
            "backups are disabled"
        );
    }
}
