//! The lock on the store, which publishes the change counter when a write is done.
//!
//! [`AppState::store`] hands out the store to read. Writing takes
//! [`AppState::write_unannounced`], which the [`Writer`](crate::writes::Writer) builds on
//! and which only the writes that clients are not told about call directly.

use std::ops::Deref;
use std::sync::{MutexGuard, PoisonError};

use nudo_core::Store;
use tokio::sync::watch;

use crate::AppState;

impl AppState {
    /// The locked store, to read. It gives no `&mut Store`, so nothing writes through it.
    pub(crate) fn store(&self) -> StoreGuard<'_> {
        // A panic while holding the lock leaves SQLite consistent (each call is atomic).
        let guard = self.store.lock().unwrap_or_else(PoisonError::into_inner);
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
    /// - [`AppState::purge_once`], which removes tasks that were announced when deleted;
    /// - the device routes (creating a pairing, redeeming one, revoking a device), which
    ///   announce nothing on `/events`: revoking ends the streams of the session through
    ///   its own channel (see `AppState::revoke_device`).
    ///
    /// All of them wake the backup loop; [`AppState::write_unpublished`] does not.
    pub(crate) fn write_unannounced<T>(&self, write: impl FnOnce(&mut Store) -> T) -> T {
        let mut store = self.store();
        write(&mut store.guard)
    }

    /// Like [`AppState::write_unannounced`], and the rows it writes are not published nor
    /// counted as pending, so the backup loop is not woken and no snapshot is taken for them
    /// (unless other changes are pending). For bookkeeping that is not worth a snapshot by
    /// itself, such as `last_used_at`: the next real write carries it into the backup.
    pub(crate) fn write_unpublished<T>(&self, write: impl FnOnce(&mut Store) -> T) -> T {
        let mut store = self.store();
        let before = store.before;
        let out = write(&mut store.guard);
        let after = store.guard.change_counter();
        // Taken after writing, so that `Drop` finds nothing changed.
        store.before = after;
        if let Some(backups) = &self.backups {
            backups.absorb(before, after);
        }
        out
    }
}

/// The locked store. Publishes the change counter on release if anything was written,
/// so every write, with or without an event, wakes the backup loop (but for
/// [`AppState::write_unpublished`]).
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
