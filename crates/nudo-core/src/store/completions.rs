//! The completion history of a project (ADR 0088) or of every project (ADR 0123): when its tasks were completed, in UTC
//! quarter hours, so that a client assigns each one to its local day and the store still
//! never says what day it is.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use rusqlite::params;
use uuid::Uuid;

use super::Store;
use crate::Result;
use crate::api::{CompletionHistory, CompletionSlot};
use crate::model::ProjectId;

/// Length of a slot, in seconds.
const SLOT_SECS: i64 = 15 * 60;

impl Store {
    /// The quarter hours in which `project` completed tasks at or after `since` (all of
    /// them without it), oldest first; empty quarter hours are left out.
    ///
    /// Counts the project's tasks, sub-tasks included, that are completed and not deleted,
    /// by their last completion: reopening a task takes it out. A project that does not
    /// exist has no completions; the route checks that it does.
    pub fn completion_history(
        &self,
        project: ProjectId,
        since: Option<DateTime<Utc>>,
    ) -> Result<CompletionHistory> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT completed_at FROM tasks
             WHERE project_id = ?1 AND deleted_at IS NULL
               AND completed_at IS NOT NULL AND (?2 IS NULL OR completed_at >= ?2)",
        )?;
        let times = stmt.query_map(params![project, since], |row| {
            row.get::<_, DateTime<Utc>>(0)
        })?;
        slots(times)
    }

    /// The quarter hours in which any project completed tasks at or after `since` (all of
    /// them without it), oldest first (ADR 0123). Same rules as [`Store::completion_history`],
    /// with the tasks of every project, the inbox included, added up.
    ///
    /// No index serves it (`tasks_by_project` starts with the project), so it scans `tasks`:
    /// fine with the one-year window a client asks for.
    pub fn all_completion_history(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<CompletionHistory> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT completed_at FROM tasks
             WHERE deleted_at IS NULL
               AND completed_at IS NOT NULL AND (?1 IS NULL OR completed_at >= ?1)",
        )?;
        let times = stmt.query_map(params![since], |row| row.get::<_, DateTime<Utc>>(0))?;
        slots(times)
    }

    /// Like [`Store::all_completion_history`], with the tasks of the projects `user` can
    /// reach.
    pub fn all_completion_history_for(
        &self,
        user: Uuid,
        since: Option<DateTime<Utc>>,
    ) -> Result<CompletionHistory> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT completed_at FROM tasks
             WHERE deleted_at IS NULL
               AND completed_at IS NOT NULL AND (?1 IS NULL OR completed_at >= ?1)
               AND project_id IN (SELECT project_id FROM project_members WHERE user_id = ?2)",
        )?;
        let times = stmt.query_map(params![since, user.to_string()], |row| {
            row.get::<_, DateTime<Utc>>(0)
        })?;
        slots(times)
    }
}

/// Groups completion times in UTC quarter hours, oldest first.
fn slots(
    times: impl Iterator<Item = rusqlite::Result<DateTime<Utc>>>,
) -> Result<CompletionHistory> {
    let mut slots: BTreeMap<i64, u32> = BTreeMap::new();
    for time in times {
        let secs = time?.timestamp();
        *slots.entry(secs - secs.rem_euclid(SLOT_SECS)).or_default() += 1;
    }
    let slots = slots
        .into_iter()
        .filter_map(|(secs, count)| {
            DateTime::from_timestamp(secs, 0).map(|start| CompletionSlot { start, count })
        })
        .collect();
    Ok(CompletionHistory { slots })
}

#[cfg(test)]
mod tests {
    use chrono::{TimeDelta, TimeZone};

    use super::*;
    use crate::model::{NewTask, ProjectKind, TaskId};
    use crate::project::ProjectIdentity;

    fn at(h: u32, m: u32, s: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 1, h, m, s).unwrap()
    }

    fn project(store: &mut Store, key: &str) -> ProjectId {
        let identity = ProjectIdentity {
            aliases: Vec::new(),
            key: key.into(),
            name: key.into(),
            kind: ProjectKind::Git,
            root: format!("/src/{key}").into(),
        };
        store.resolve_project(&identity, "laptop").unwrap().id
    }

    fn done(store: &mut Store, project: ProjectId, when: DateTime<Utc>) -> TaskId {
        let new = NewTask {
            project_id: project,
            title: "t".into(),
            ..Default::default()
        };
        let id = store.add_task(&new).unwrap().id;
        store.complete_task_at(id, when).unwrap();
        id
    }

    #[test]
    fn groups_completions_in_utc_quarter_hours() {
        let mut store = Store::open_in_memory().unwrap();
        let p = project(&mut store, "a");
        done(&mut store, p, at(9, 0, 0));
        done(&mut store, p, at(9, 14, 59));
        done(&mut store, p, at(9, 15, 0));
        done(&mut store, p, at(8, 3, 0));
        let slots = store.completion_history(p, None).unwrap().slots;
        let got: Vec<_> = slots.iter().map(|s| (s.start, s.count)).collect();
        assert_eq!(got, [(at(8, 0, 0), 1), (at(9, 0, 0), 2), (at(9, 15, 0), 1)]);
    }

    #[test]
    fn leaves_out_what_is_not_a_completion_of_the_project() {
        let mut store = Store::open_in_memory().unwrap();
        let p = project(&mut store, "a");
        let other = project(&mut store, "b");
        done(&mut store, other, at(9, 0, 0));
        let deleted = done(&mut store, p, at(9, 0, 0));
        store.delete_task(deleted).unwrap();
        let reopened = done(&mut store, p, at(9, 0, 0));
        store.uncomplete_task(reopened).unwrap();
        let new = NewTask {
            project_id: p,
            title: "open".into(),
            ..Default::default()
        };
        store.add_task(&new).unwrap();
        assert_eq!(store.completion_history(p, None).unwrap().slots.len(), 0);
    }

    #[test]
    fn since_keeps_the_completions_at_or_after_it() {
        let mut store = Store::open_in_memory().unwrap();
        let p = project(&mut store, "a");
        done(&mut store, p, at(9, 0, 0));
        done(&mut store, p, at(10, 0, 0));
        let slots = store
            .completion_history(p, Some(at(10, 0, 0)))
            .unwrap()
            .slots;
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].start, at(10, 0, 0));
        let later = at(10, 0, 0) + TimeDelta::seconds(1);
        let none = store.completion_history(p, Some(later)).unwrap();
        assert_eq!(none.slots.len(), 0);
    }

    #[test]
    fn all_history_adds_up_every_project() {
        let mut store = Store::open_in_memory().unwrap();
        let a = project(&mut store, "a");
        let b = project(&mut store, "b");
        done(&mut store, a, at(9, 0, 0));
        done(&mut store, b, at(9, 10, 0));
        done(&mut store, b, at(10, 0, 0));
        let slots = store.all_completion_history(None).unwrap().slots;
        let got: Vec<_> = slots.iter().map(|s| (s.start, s.count)).collect();
        assert_eq!(got, [(at(9, 0, 0), 2), (at(10, 0, 0), 1)]);
    }

    #[test]
    fn all_history_leaves_out_deleted_reopened_and_open_tasks() {
        let mut store = Store::open_in_memory().unwrap();
        let p = project(&mut store, "a");
        let deleted = done(&mut store, p, at(9, 0, 0));
        store.delete_task(deleted).unwrap();
        let reopened = done(&mut store, p, at(9, 0, 0));
        store.uncomplete_task(reopened).unwrap();
        let new = NewTask {
            project_id: p,
            title: "open".into(),
            ..Default::default()
        };
        store.add_task(&new).unwrap();
        assert_eq!(store.all_completion_history(None).unwrap().slots.len(), 0);
    }

    #[test]
    fn all_history_honours_since() {
        let mut store = Store::open_in_memory().unwrap();
        let a = project(&mut store, "a");
        let b = project(&mut store, "b");
        done(&mut store, a, at(9, 0, 0));
        done(&mut store, b, at(10, 0, 0));
        let slots = store
            .all_completion_history(Some(at(10, 0, 0)))
            .unwrap()
            .slots;
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].start, at(10, 0, 0));
        let later = at(10, 0, 0) + TimeDelta::seconds(1);
        assert_eq!(
            store
                .all_completion_history(Some(later))
                .unwrap()
                .slots
                .len(),
            0
        );
    }
}
