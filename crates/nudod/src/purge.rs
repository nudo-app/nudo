//! Purge of soft-deleted tasks: once at startup and then every 24 hours, tasks deleted
//! longer ago than the retention period are removed for good and the file is compacted.

use std::time::Duration;

use chrono::{TimeDelta, Utc};
use nudo_core::Error;

use crate::AppState;

/// Time between two purges.
const PURGE_EVERY: Duration = Duration::from_hours(24);

impl AppState {
    /// Enables the purge of tasks deleted more than `retention` ago
    /// (see [`AppState::run_purge`]).
    #[must_use]
    pub fn with_purge(mut self, retention: TimeDelta) -> Self {
        self.purge = Some(retention);
        self
    }

    /// Purges once and returns how many tasks it removed (0 when the purge is disabled). After
    /// the tasks it removes the projects of removed users that have none left (private ones,
    /// the inbox included). Blocking: call from a blocking context.
    ///
    /// The retention is elapsed time, not a calendar day, so the server's clock is fine.
    /// No event is sent: deleted tasks, and the projects of removed users, are already hidden
    /// from every client.
    pub(crate) fn purge_once(&self) -> Result<usize, Error> {
        let Some(retention) = self.purge else {
            return Ok(0);
        };
        // Through the store guard, so a purge that removes rows wakes the backup loop.
        self.write_unannounced_blocking(|store| {
            let purged = store.purge_deleted_tasks(Utc::now() - retention)?;
            tracing::info!(
                "purged {purged} deleted tasks older than {} days",
                retention.num_days()
            );
            let projects = store.purge_removed_users_projects()?;
            if projects > 0 {
                tracing::info!("purged {projects} projects of removed users");
            }
            if purged > 0 || projects > 0 {
                // Requests wait on the store lock meanwhile. On a single-user database this
                // takes well under a second, and it runs at most once a day.
                if let Err(err) = store.vacuum() {
                    tracing::warn!("purge: VACUUM failed, the next purge tries again: {err}");
                }
            }
            Ok(purged)
        })
    }

    /// Runs until shutdown: purges right away, then every 24 hours. Errors are logged and
    /// the next run tries again. Returns at once when the purge is disabled.
    pub async fn run_purge(self) {
        if self.purge.is_none() {
            return;
        }
        // The first tick completes immediately: that is the run at startup.
        let mut interval = tokio::time::interval(PURGE_EVERY);
        // After a stall, run once and wait a full period for the next.
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                () = self.shutdown_requested() => break,
            }
            let state = self.clone();
            match tokio::task::spawn_blocking(move || state.purge_once()).await {
                Ok(Ok(_)) => {}
                Ok(Err(err)) => tracing::error!("purge: {err}"),
                Err(err) => tracing::error!("purge task failed: {err}"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::Store;
    use nudo_core::model::NewTask;

    use super::*;

    fn state_with_deleted_task() -> (AppState, nudo_core::model::TaskId) {
        let mut store = Store::open_in_memory().unwrap();
        let project = store.inbox().unwrap();
        let task = store
            .add_task(&NewTask {
                project_id: project.id,
                title: "gone".into(),
                ..Default::default()
            })
            .unwrap();
        store.delete_task(task.id).unwrap();
        // A zero retention purges it once the clock has moved on.
        std::thread::sleep(Duration::from_millis(5));
        (AppState::new(store, None), task.id)
    }

    #[test]
    fn purge_once_removes_deleted_tasks_and_signals_a_change() {
        let (state, task) = state_with_deleted_task();
        let state = state.with_purge(TimeDelta::zero());
        let changes = state.changes.subscribe();

        assert_eq!(state.purge_once().unwrap(), 1);
        assert!(changes.has_changed().unwrap());
        assert!(matches!(
            state.store_blocking().task(task),
            Err(Error::NotFound { .. })
        ));
        assert_eq!(state.purge_once().unwrap(), 0);
    }

    #[test]
    fn purge_once_removes_the_projects_of_a_removed_user_with_their_tasks() {
        let mut store = Store::open_in_memory().unwrap();
        let admin = store.ensure_admin().unwrap();
        let now = Utc::now();
        let invitation = store.create_invitation("ana", now).unwrap();
        let ana = store
            .redeem_pairing(&invitation.code, now)
            .unwrap()
            .unwrap()
            .session
            .user_id;
        let inbox = store.inbox_for(ana).unwrap();
        store
            .add_task(&NewTask {
                project_id: inbox.id,
                title: "hers".into(),
                ..Default::default()
            })
            .unwrap();
        store.remove_user(admin, ana, now).unwrap();
        std::thread::sleep(Duration::from_millis(5));
        let state = AppState::new(store, None).with_purge(TimeDelta::zero());

        assert_eq!(state.purge_once().unwrap(), 1);
        assert!(matches!(
            state.store_blocking().project(inbox.id),
            Err(Error::NotFound { .. })
        ));
    }

    #[test]
    fn purge_once_does_nothing_when_disabled() {
        let (state, task) = state_with_deleted_task();
        assert_eq!(state.purge_once().unwrap(), 0);
        assert!(state.store_blocking().task(task).is_ok());
    }

    #[tokio::test]
    async fn run_purge_returns_at_once_when_disabled() {
        let (state, _) = state_with_deleted_task();
        tokio::time::timeout(Duration::from_secs(1), state.run_purge())
            .await
            .expect("run_purge should return when the purge is disabled");
    }

    #[tokio::test]
    async fn run_purge_purges_at_startup_and_stops_on_shutdown() {
        let (state, task) = state_with_deleted_task();
        let state = state.with_purge(TimeDelta::zero());
        let mut changes = state.changes.subscribe();
        let handle = tokio::spawn(state.clone().run_purge());

        tokio::time::timeout(Duration::from_secs(5), changes.changed())
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(
            state.store().await.task(task),
            Err(Error::NotFound { .. })
        ));
        state.shutdown();
        tokio::time::timeout(Duration::from_secs(5), handle)
            .await
            .unwrap()
            .unwrap();
    }
}
