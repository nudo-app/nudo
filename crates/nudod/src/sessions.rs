//! Per-device sessions in the server (ADR 0048): resolving a bearer token to a session, and
//! keeping `last_used_at` in memory so that a read never writes.
//!
//! Every request a session makes only touches a map; every [`FLUSH_EVERY`] and on shutdown
//! the map goes to the database through [`AppState::write_unpublished_blocking`], which does not wake
//! the backup loop. The next real write carries the values into the backup.

use std::collections::HashMap;
use std::time::Duration;

use chrono::{DateTime, Utc};
use nudo_core::Error;
use nudo_core::api::Device;
use nudo_core::store::{Session, Store, TokenHash, hash_token};
use tokio::sync::watch;
use uuid::Uuid;

use crate::{ApiError, AppState};

/// The shortest `NUDO_TOKEN` `serve` accepts (ADR 0066): ADR 0050 relies on the token being
/// unguessable, and a short one is not.
pub(crate) const MIN_ENV_TOKEN_CHARS: usize = 32;

/// Refuses a `NUDO_TOKEN` shorter than [`MIN_ENV_TOKEN_CHARS`]. An empty or missing token is
/// fine: it means there is no token. It is not checked in `AppState::try_new`, where tests
/// use short tokens.
pub(crate) fn check_env_token(token: Option<&str>) -> Result<(), String> {
    match token {
        Some(t) if !t.is_empty() && t.chars().count() < MIN_ENV_TOKEN_CHARS => Err(format!(
            "NUDO_TOKEN is too short: use at least {MIN_ENV_TOKEN_CHARS} characters, e.g. openssl rand -hex 24"
        )),
        _ => Ok(()),
    }
}

/// Time between two flushes of `last_used_at`.
const FLUSH_EVERY: Duration = Duration::from_mins(10);

/// What became of `NUDO_TOKEN` at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EnvToken {
    /// There is none.
    Unset,
    /// Its session is valid.
    Valid,
    /// Its session was revoked, so every request with it is refused.
    Revoked,
}

/// Every session by the hash of its token, revoked ones included so that a revoked token is
/// told from an unknown one (ADR 0048, R5). Only nudod writes to `sessions`, so keeping it
/// in step with pairing and revocation is enough for it to match the database.
pub(crate) type SessionCache = HashMap<TokenHash, Session>;

/// When each session was last used and the database does not know yet.
pub(crate) type SessionUse = HashMap<Uuid, DateTime<Utc>>;

impl AppState {
    /// The admin: who acts for the requests of an open server.
    pub(crate) const fn admin(&self) -> Uuid {
        self.admin
    }

    /// Whether requests need a bearer that resolves to a session (ADR 0048, R1): there is a
    /// `NUDO_TOKEN`, or the database has a session, revoked ones included. Otherwise the
    /// server is in open mode and `cross_site` protects it.
    pub(crate) fn session_required(&self) -> bool {
        *self.session_required.borrow()
    }

    /// From now on requests need a session: the first pairing was redeemed (R1). The
    /// `/events` streams opened without a session end.
    pub(crate) fn require_sessions(&self) {
        self.session_required.send_replace(true);
    }

    /// Changes of [`AppState::session_required`], for the streams that opened in open mode.
    pub(crate) fn session_required_changes(&self) -> watch::Receiver<bool> {
        self.session_required.subscribe()
    }

    /// The session that `bearer` is the token of, noting that it was used just now.
    ///
    /// Fails with 401 `unauthorized` for a token the database does not know and with 401
    /// `session_revoked` for one whose session was revoked.
    pub(crate) fn authenticate(&self, bearer: &str) -> Result<Session, ApiError> {
        let session = self
            .session_cache()
            .get(&hash_token(bearer))
            .cloned()
            .ok_or(ApiError::Unauthorized)?;
        if session.is_revoked() {
            return Err(ApiError::SessionRevoked);
        }
        self.session_use().insert(session.id, Utc::now());
        Ok(session)
    }

    /// The devices of `user` whose session is not revoked, oldest first, with `current` set
    /// on the one of `current`. Each `last_used_at` is the later of the one the database has
    /// and the one not yet flushed to it.
    pub(crate) async fn devices(
        &self,
        user: Uuid,
        current: Option<Uuid>,
    ) -> Result<Vec<Device>, ApiError> {
        let sessions = self.store().await.active_sessions_of(user)?;
        let pending = self.session_use();
        Ok(sessions
            .into_iter()
            .map(|s| Device {
                id: s.id,
                device_name: s.device_name,
                created_at: s.created_at,
                last_used_at: s.last_used_at.max(pending.get(&s.id).copied()),
                current: current == Some(s.id),
            })
            .collect())
    }

    /// Revokes the session of `user` that `reference`, a full ID or a fragment of one, names,
    /// and ends its `/events` streams. A session of someone else is not found. Revoking one that already was is not an error. The
    /// session's id goes out while the store is still locked, so a stream that opens
    /// concurrently either sees the revocation in the store or hears of it. `device` is the
    /// one that asks ([`AppState::check_live`]).
    pub(crate) async fn revoke_device(
        &self,
        user: Uuid,
        device: Option<Uuid>,
        reference: &str,
    ) -> Result<(), ApiError> {
        self.write_unannounced(|store| {
            self.check_live(store, device)?;
            let session = store.find_session_of(user, reference)?;
            if store.revoke_session(session.id)? {
                self.sessions_revoked(store, &[session.id])?;
                tracing::info!("revoked the device {:?}", session.device_name);
            }
            Ok(())
        })
        .await
    }

    /// Notes in the cache that the sessions `ids`, which the store has revoked, are revoked,
    /// and ends their `/events` streams. Call it under the store lock, before it is released,
    /// so a stream that opens concurrently either sees the revocation in the store or hears
    /// of it.
    ///
    /// # Errors
    ///
    /// If the database cannot be read.
    pub(crate) fn sessions_revoked(&self, store: &Store, ids: &[Uuid]) -> Result<(), Error> {
        for &id in ids {
            if let Some(revoked) = store.session(id)? {
                let mut cache = self.session_cache_mut();
                if let Some(cached) = cache.values_mut().find(|s| s.id == revoked.id) {
                    *cached = revoked;
                }
            }
            // No stream open is not an error.
            let _ = self.revoked.send(id);
        }
        Ok(())
    }

    /// Notes in the cache the session a pairing created. Call it while the store is locked.
    pub(crate) fn cache_session(&self, hash: TokenHash, session: Session) {
        self.session_cache_mut().insert(hash, session);
    }

    /// Whether the session `id` is revoked. A session the database does not have counts as
    /// revoked, so a doubtful answer closes the stream instead of opening it.
    ///
    /// # Errors
    ///
    /// If the database cannot be read.
    pub(crate) async fn is_revoked(&self, id: Uuid) -> Result<bool, Error> {
        Ok(self
            .store()
            .await
            .session(id)?
            .is_none_or(|s| s.is_revoked()))
    }

    /// Fails with 401 `session_revoked` if the session `device` was revoked since its request
    /// was let in: a request is authenticated by its headers, and its body may end much
    /// later. A write calls it with the locked store, before it changes anything. `None` is a
    /// request let in without a session, in open mode: 401 `unauthorized` if the server has
    /// started to require one since.
    pub(crate) fn check_live(&self, store: &Store, device: Option<Uuid>) -> Result<(), ApiError> {
        let Some(id) = device else {
            return if self.session_required() {
                Err(ApiError::Unauthorized)
            } else {
                Ok(())
            };
        };
        match store.session(id)? {
            Some(session) if !session.is_revoked() => Ok(()),
            _ => Err(ApiError::SessionRevoked),
        }
    }

    /// What became of `NUDO_TOKEN` when the server started.
    pub(crate) const fn env_token(&self) -> EnvToken {
        self.env_token
    }

    fn session_cache(&self) -> std::sync::RwLockReadGuard<'_, SessionCache> {
        self.sessions
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn session_cache_mut(&self) -> std::sync::RwLockWriteGuard<'_, SessionCache> {
        self.sessions
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn session_use(&self) -> std::sync::MutexGuard<'_, SessionUse> {
        self.session_use
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Writes the `last_used_at` noted since the last flush and returns how many sessions it
    /// updated. Blocking: call from a blocking context.
    ///
    /// It publishes no change, so it does not wake the backup loop. If the write fails the
    /// values are kept for the next flush.
    pub(crate) fn flush_session_use(&self) -> Result<usize, Error> {
        let used: Vec<_> = self.session_use().drain().collect();
        if used.is_empty() {
            return Ok(0);
        }
        let result = self.write_unpublished_blocking(|store| store.record_session_use(&used));
        if let Err(err) = result {
            let mut pending = self.session_use();
            for (id, at) in used {
                let kept = pending.entry(id).or_insert(at);
                *kept = (*kept).max(at);
            }
            return Err(err);
        }
        Ok(used.len())
    }

    /// Runs until shutdown: flushes `last_used_at` every 10 minutes, and once more when the
    /// server is asked to stop. Errors are logged and the next flush tries again.
    pub async fn run_session_flush(self) {
        let mut interval = tokio::time::interval(FLUSH_EVERY);
        // After a stall, run once and wait a full period for the next.
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        // The first tick completes at once, and there is nothing to write at startup.
        interval.tick().await;
        loop {
            let stop = tokio::select! {
                _ = interval.tick() => false,
                () = self.shutdown_requested() => true,
            };
            let state = self.clone();
            match tokio::task::spawn_blocking(move || state.flush_session_use()).await {
                Ok(Ok(_)) => {}
                Ok(Err(err)) => tracing::error!("session use: {err}"),
                Err(err) => tracing::error!("session use task failed: {err}"),
            }
            if stop {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::Store;

    use super::*;

    #[test]
    fn a_short_env_token_is_refused() {
        let err = check_env_token(Some(&"a".repeat(31))).unwrap_err();
        assert!(err.contains("NUDO_TOKEN"), "{err}");
        assert!(check_env_token(Some(&"a".repeat(32))).is_ok());
        assert!(check_env_token(Some("")).is_ok());
        assert!(check_env_token(None).is_ok());
    }

    fn state_with_session() -> (AppState, String) {
        (
            AppState::new(Store::open_in_memory().unwrap(), Some("secret".into())),
            "secret".into(),
        )
    }

    /// Flushes on a blocking thread, as the loop does.
    async fn flush(state: &AppState) -> Result<usize, Error> {
        let state = state.clone();
        tokio::task::spawn_blocking(move || state.flush_session_use())
            .await
            .unwrap()
    }

    async fn last_used(state: &AppState) -> Option<DateTime<Utc>> {
        state
            .store()
            .await
            .session_by_hash(&hash_token("secret"))
            .unwrap()
            .unwrap()
            .last_used_at
    }

    #[tokio::test]
    async fn a_flush_writes_the_use_without_publishing_a_change() {
        let (state, token) = state_with_session();
        let changes = state.changes.subscribe();
        assert_eq!(flush(&state).await.unwrap(), 0);

        state.authenticate(&token).unwrap();
        assert_eq!(last_used(&state).await, None, "it is only in memory so far");
        assert_eq!(flush(&state).await.unwrap(), 1);
        assert!(last_used(&state).await.is_some());
        assert!(!changes.has_changed().unwrap());
        assert_eq!(flush(&state).await.unwrap(), 0, "nothing new to write");
    }

    #[tokio::test]
    async fn a_failed_flush_keeps_the_values_for_the_next_one() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("nudo.db");
        let state = AppState::new(Store::open(&db).unwrap(), Some("secret".into()));
        state.authenticate("secret").unwrap();
        let other = rusqlite::Connection::open(&db).unwrap();
        other
            .execute_batch("ALTER TABLE sessions RENAME TO sessions_gone")
            .unwrap();
        assert!(matches!(flush(&state).await, Err(Error::Db(_))));
        other
            .execute_batch("ALTER TABLE sessions_gone RENAME TO sessions")
            .unwrap();
        assert_eq!(flush(&state).await.unwrap(), 1);
        assert!(last_used(&state).await.is_some());
    }

    #[tokio::test]
    async fn is_revoked_fails_when_the_sessions_table_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("nudo.db");
        let state = AppState::new(Store::open(&db).unwrap(), Some("secret".into()));
        let id = state.authenticate("secret").unwrap().id;
        assert!(!state.is_revoked(id).await.unwrap());
        let other = rusqlite::Connection::open(&db).unwrap();
        other
            .execute_batch("ALTER TABLE sessions RENAME TO sessions_gone")
            .unwrap();
        assert!(matches!(state.is_revoked(id).await, Err(Error::Db(_))));
    }

    #[tokio::test]
    async fn is_revoked_treats_an_unknown_session_as_revoked() {
        let (state, _) = state_with_session();
        assert!(state.is_revoked(Uuid::from_u128(1)).await.unwrap());
    }

    #[tokio::test]
    async fn the_loop_flushes_on_shutdown() {
        let (state, token) = state_with_session();
        state.authenticate(&token).unwrap();
        let handle = tokio::spawn(state.clone().run_session_flush());
        state.shutdown();
        tokio::time::timeout(Duration::from_secs(5), handle)
            .await
            .unwrap()
            .unwrap();
        assert!(last_used(&state).await.is_some());
    }

    #[tokio::test]
    async fn a_session_that_only_reads_leaves_nothing_to_back_up() {
        use axum::body::Body;
        use axum::extract::connect_info::MockConnectInfo;
        use axum::http::{Request, StatusCode, header};
        use tower::ServiceExt;

        let tmp = tempfile::tempdir().unwrap();
        let (state, token) = state_with_session();
        let state = state.with_backups(crate::BackupSettings {
            dir: tmp.path().to_path_buf(),
            keep: 10,
            days: 30,
            delay: Duration::from_secs(60),
        });
        let app = crate::router(state.clone()).layer(MockConnectInfo(std::net::SocketAddr::from(
            ([127, 0, 0, 1], 0),
        )));
        let pending = |state: &AppState| {
            let state = state.clone();
            async move {
                tokio::task::spawn_blocking(move || state.backup_status().pending)
                    .await
                    .unwrap()
            }
        };
        assert!(!pending(&state).await);

        let req = Request::get("/projects")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(nudo_core::api::CLIENT_HEADER, "test")
            .body(Body::empty())
            .unwrap();
        assert_eq!(app.oneshot(req).await.unwrap().status(), StatusCode::OK);
        assert_eq!(flush(&state).await.unwrap(), 1);
        assert!(!pending(&state).await, "the flush woke nobody");
    }

    #[tokio::test]
    async fn authenticate_works_while_the_store_is_locked() {
        let (state, token) = state_with_session();
        let _held = state.store().await;
        assert!(state.authenticate(&token).is_ok());
        assert!(matches!(
            state.authenticate("nope"),
            Err(ApiError::Unauthorized)
        ));
    }

    #[tokio::test]
    async fn a_revoked_session_is_refused_at_once() {
        let (state, token) = state_with_session();
        let id = state.authenticate(&token).unwrap().id;
        state
            .revoke_device(state.admin(), Some(id), &id.to_string())
            .await
            .unwrap();
        assert!(matches!(
            state.authenticate(&token),
            Err(ApiError::SessionRevoked)
        ));
    }

    #[tokio::test]
    async fn sessions_of_a_previous_run_are_loaded() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("nudo.db");
        let first = AppState::new(Store::open(&db).unwrap(), Some("secret".into()));
        let id = first.authenticate("secret").unwrap().id;
        first
            .revoke_device(first.admin(), Some(id), &id.to_string())
            .await
            .unwrap();
        drop(first);
        let second = AppState::new(Store::open(&db).unwrap(), None);
        assert!(second.session_required());
        assert!(matches!(
            second.authenticate("secret"),
            Err(ApiError::SessionRevoked)
        ));
    }
}
