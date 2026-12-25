//! The lock on the store, which publishes the change counter when a write is done.
//!
//! [`AppState::store`] hands out the store to read. Writing takes
//! [`AppState::write_unannounced`], which the [`Writer`](crate::writes::Writer) builds on
//! and which only the writes that clients are not told about call directly.
//!
//! The lock is a `tokio::sync::Mutex`: a request that waits for it yields its worker thread
//! instead of blocking it, so `/health`, the keep-alives and the timers keep running while a
//! `VACUUM` or a snapshot holds the store. Code that already runs on a blocking thread
//! (`spawn_blocking`) takes the `_blocking` variants, which panic if called from async code.

use std::ops::Deref;

use nudo_core::Store;
use tokio::sync::{MutexGuard, watch};

use crate::AppState;

impl AppState {
    /// The locked store, to read. It gives no `&mut Store`, so nothing writes through it.
    /// Waiting for the lock yields the worker thread.
    pub(crate) async fn store(&self) -> StoreGuard<'_> {
        StoreGuard::new(self.store.lock().await, &self.changes)
    }

    /// [`AppState::store`] for code on a blocking thread. Panics if called from async code.
    pub(crate) fn store_blocking(&self) -> StoreGuard<'_> {
        StoreGuard::new(self.store.blocking_lock(), &self.changes)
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
    ///   its own channel (see `AppState::revoke_device`);
    /// - `POST /users/invitations`, which only writes a code: a user is born when it is redeemed.
    ///
    /// Those that act for a session check it first, with [`AppState::check_live`], as `Writer`
    /// does. All of them wake the backup loop; [`AppState::write_unpublished_blocking`] does not.
    pub(crate) async fn write_unannounced<T>(
        &self,
        write: impl FnOnce(&mut Store) -> T + Send,
    ) -> T {
        let mut store = self.store().await;
        write(&mut store.guard)
    }

    /// [`AppState::write_unannounced`] for code on a blocking thread.
    pub(crate) fn write_unannounced_blocking<T>(&self, write: impl FnOnce(&mut Store) -> T) -> T {
        let mut store = self.store_blocking();
        write(&mut store.guard)
    }

    /// Like [`AppState::write_unannounced`], and the rows it writes are not published nor
    /// counted as pending, so the backup loop is not woken and no snapshot is taken for them
    /// (unless other changes are pending). For bookkeeping that is not worth a snapshot by
    /// itself, such as `last_used_at`: the next real write carries it into the backup.
    /// For code on a blocking thread, which is where its only caller runs.
    pub(crate) fn write_unpublished_blocking<T>(&self, write: impl FnOnce(&mut Store) -> T) -> T {
        let mut store = self.store_blocking();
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
/// [`AppState::write_unpublished_blocking`]).
pub(crate) struct StoreGuard<'a> {
    guard: MutexGuard<'a, Store>,
    before: u64,
    changes: &'a watch::Sender<u64>,
}

impl<'a> StoreGuard<'a> {
    fn new(guard: MutexGuard<'a, Store>, changes: &'a watch::Sender<u64>) -> Self {
        Self {
            before: guard.change_counter(),
            guard,
            changes,
        }
    }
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use nudo_core::api::CLIENT_HEADER;
    use tower::ServiceExt;

    use super::*;

    /// A long store call (a `VACUUM`, a snapshot) must not take `/health` down with it: the
    /// request that waits for the lock gives its worker back, even with a single worker.
    #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
    async fn health_answers_while_a_long_store_call_holds_the_lock() {
        let state = AppState::new(Store::open_in_memory().unwrap(), None);
        let app = crate::router(state.clone()).layer(axum::extract::connect_info::MockConnectInfo(
            std::net::SocketAddr::from(([127, 0, 0, 1], 0)),
        ));

        let (locked_tx, locked_rx) = tokio::sync::oneshot::channel();
        let holder = state.clone();
        let long_call = tokio::task::spawn_blocking(move || {
            let _store = holder.store_blocking();
            locked_tx.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(500));
        });
        locked_rx.await.unwrap();

        let waiting = app.clone();
        let read = tokio::spawn(async move {
            let req = Request::get("/projects?today=2026-01-01")
                .header(CLIENT_HEADER, "test")
                .body(Body::empty())
                .unwrap();
            waiting.oneshot(req).await.unwrap().status()
        });
        tokio::task::yield_now().await;

        let req = Request::get("/health").body(Body::empty()).unwrap();
        let health = tokio::time::timeout(Duration::from_millis(200), app.oneshot(req))
            .await
            .expect("/health did not answer while the store was locked")
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);
        assert!(!read.is_finished(), "the read should wait for the lock");

        long_call.await.unwrap();
        assert_eq!(read.await.unwrap(), StatusCode::OK);
    }
}
