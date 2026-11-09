//! The lock on the store, which publishes the change counter when a write is done.

use std::ops::{Deref, DerefMut};
use std::sync::MutexGuard;

use nudo_core::Store;
use tokio::sync::watch;

use crate::AppState;

impl AppState {
    pub(crate) fn store(&self) -> StoreGuard<'_> {
        // A panic while holding the lock leaves SQLite consistent (each call is atomic).
        let guard = self
            .store
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        StoreGuard {
            before: guard.change_counter(),
            guard,
            changes: &self.changes,
        }
    }
}

/// The locked store. Publishes the change counter on release if anything was written,
/// so every write, with or without an event, wakes the backup loop.
pub(crate) struct StoreGuard<'a> {
    guard: MutexGuard<'a, Store>,
    before: u64,
    changes: &'a watch::Sender<u64>,
}

impl Deref for StoreGuard<'_> {
    type Target = Store;

    fn deref(&self) -> &Store {
        &self.guard
    }
}

impl DerefMut for StoreGuard<'_> {
    fn deref_mut(&mut self) -> &mut Store {
        &mut self.guard
    }
}

impl Drop for StoreGuard<'_> {
    fn drop(&mut self) {
        // Still under the lock: the mutex guard is dropped after this.
        let now = self.guard.change_counter();
        if now != self.before {
            self.changes.send_replace(now);
        }
    }
}
