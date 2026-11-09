//! The lock on the store, which publishes the change counter when a write is done.
//!
//! [`AppState::store`] hands out the store to read. Writing takes
//! [`AppState::write_unannounced`], which the [`Writer`](crate::writes::Writer) builds on
//! and which only the writes that clients are not told about call directly.

use std::ops::Deref;
use std::sync::MutexGuard;

use nudo_core::Store;
use tokio::sync::watch;

use crate::AppState;

impl AppState {
    /// The locked store, to read. It gives no `&mut Store`, so nothing writes through it.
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

    /// Runs `write` on the locked store and tells no client about it. A route that writes
    /// takes a [`Writer`](crate::writes::Writer) instead, which announces the change on
    /// `/events`.
    ///
    /// The only other callers, whose writes are deliberately not announced:
    /// - `POST /projects/resolve`, which may create a repo project or add a path alias;
    /// - `GET /projects/inbox`, which creates the inbox the first time;
    /// - [`AppState::purge_once`], which removes tasks that were announced when deleted.
    pub(crate) fn write_unannounced<T>(&self, write: impl FnOnce(&mut Store) -> T) -> T {
        let mut store = self.store();
        write(&mut store.guard)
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

impl Drop for StoreGuard<'_> {
    fn drop(&mut self) {
        // Still under the lock: the mutex guard is dropped after this.
        let now = self.guard.change_counter();
        if now != self.before {
            self.changes.send_replace(now);
        }
    }
}
