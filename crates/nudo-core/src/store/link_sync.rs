//! The sync state rule of remote links (ADR 0038, point 6, amended by 0094): what a remote
//! item's new state does to each task that links it. Only transitions count: a task that
//! every live link has closed is completed once, and one that the sync completed is reopened when a
//! link opens again. A task that the user completes or reopens in between is left alone.
//! Nothing here is reachable over HTTP: a transport calls [`Store::apply_remote_state`].

use chrono::{DateTime, Utc};
use rusqlite::{Connection, params};

use super::{COMPLETE_COLUMNS, Store};
use crate::Result;
use crate::model::{LinkId, LinkState, Task, TaskId};
use crate::remote::RemoteItem;

impl Store {
    /// Records that the remote `item` is in `state` as of `at` and applies the rule to the
    /// task of each of its live links (ADR 0094, point 6). Returns the tasks that the rule
    /// completed or reopened, so that a transport can announce them.
    ///
    /// Each live row of the item is handled on its own: nothing happens to a row when `at`
    /// is not after the last event it heard, and an event with the state the row already
    /// has only refreshes its `state_at` (the rule is not evaluated, so a task the user
    /// reopened stays open). Detached links are never touched; an item with no live link
    /// gives an empty list. A task in the trash gets its link updated and nothing else.
    ///
    /// - Completes a task if none of its live links is `open` and one is `closed` or
    ///   `merged`. The time is `at`, but not before the task was created and not after now.
    ///   A task that is already completed is left as is, and then the link stores no
    ///   `completed_task_at`.
    /// - On a transition to `open`, reopens a task if any of its live links stored the
    ///   completion that the task still has, and forgets those stored completions.
    ///
    /// It does not use [`Store::complete_task_at`]: that one refuses an `at` ahead of the
    /// clock, and the event would be lost.
    pub fn apply_remote_state(
        &mut self,
        item: &RemoteItem,
        state: LinkState,
        at: DateTime<Utc>,
    ) -> Result<Vec<Task>> {
        let tx = self.tx()?;
        let rows: Vec<Heard> = {
            let mut stmt = tx.prepare(
                "SELECT id, task_id, state, state_at FROM task_links
                 WHERE source = ?1 AND kind = ?2 AND remote_id = ?3 AND detached_at IS NULL
                 ORDER BY created_at, id",
            )?;
            stmt.query_map(params![item.source, item.kind, item.remote_id], |r| {
                Ok(Heard {
                    link: r.get(0)?,
                    task: r.get(1)?,
                    stored: LinkState::parse(&r.get::<_, String>(2)?),
                    state_at: r.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?
        };
        let now = Utc::now();
        let mut changed = Vec::new();
        for Heard {
            link,
            task,
            stored,
            state_at,
        } in rows
        {
            if state_at.is_some_and(|last| at <= last) {
                continue;
            }
            if stored == state {
                tx.execute(
                    "UPDATE task_links SET state_at = ?2 WHERE id = ?1",
                    params![link, at],
                )?;
                continue;
            }
            tx.execute(
                "UPDATE task_links SET state = ?2, state_at = ?3, updated_at = ?4
                 WHERE id = ?1",
                params![link, state.as_str(), at, now],
            )?;
            let touched = if state == LinkState::Open {
                reopen(&tx, task, now)?
            } else {
                complete(&tx, task, link, at, now)?
            };
            if touched {
                changed.push(task);
            }
        }
        tx.commit()?;
        changed.into_iter().map(|task| self.task(task)).collect()
    }
}

/// A link as stored, before an event.
struct Heard {
    link: LinkId,
    task: TaskId,
    stored: LinkState,
    state_at: Option<DateTime<Utc>>,
}

/// Completes the live task if the rule says so, and `link` remembers it did.
fn complete(
    tx: &Connection,
    task: TaskId,
    link: LinkId,
    at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<bool> {
    let (created_at, deleted): (DateTime<Utc>, bool) = tx.query_row(
        "SELECT created_at, deleted_at IS NOT NULL FROM tasks WHERE id = ?1",
        params![task],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let (open, closed): (bool, bool) = tx.query_row(
        "SELECT coalesce(sum(state = 'open'), 0) > 0,
                coalesce(sum(state IN ('closed', 'merged')), 0) > 0
         FROM task_links WHERE task_id = ?1 AND detached_at IS NULL",
        params![task],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if deleted || open || !closed {
        return Ok(false);
    }
    let when = at.max(created_at).min(now);
    let done = tx.execute(
        &format!(
            "UPDATE tasks SET {COMPLETE_COLUMNS}, completed_at = ?2, updated_at = ?3
             WHERE id = ?1 AND completed_at IS NULL"
        ),
        params![task, when, now],
    )?;
    if done == 0 {
        return Ok(false);
    }
    tx.execute(
        "UPDATE task_links SET completed_task_at = ?2 WHERE id = ?1",
        params![link, when],
    )?;
    Ok(true)
}

/// Reopens the live task if a live link stored the completion that it still has.
fn reopen(tx: &Connection, task: TaskId, now: DateTime<Utc>) -> Result<bool> {
    let deleted: bool = tx.query_row(
        "SELECT deleted_at IS NOT NULL FROM tasks WHERE id = ?1",
        params![task],
        |r| r.get(0),
    )?;
    if deleted {
        return Ok(false);
    }
    let ours: bool = tx.query_row(
        "SELECT EXISTS (
             SELECT 1 FROM task_links k JOIN tasks t ON t.id = k.task_id
             WHERE k.task_id = ?1 AND k.detached_at IS NULL
               AND k.completed_task_at = t.completed_at)",
        params![task],
        |r| r.get(0),
    )?;
    if !ours {
        return Ok(false);
    }
    tx.execute(
        "UPDATE tasks SET completed_at = NULL, completed_from = NULL, completed_by = NULL,
                updated_at = ?2
         WHERE id = ?1",
        params![task, now],
    )?;
    tx.execute(
        "UPDATE task_links SET completed_task_at = NULL WHERE task_id = ?1",
        params![task],
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta, Utc};
    use rusqlite::params;

    use super::super::testing::{store_with_factory, store_with_task};
    use super::Store;
    use crate::api::AddLink;
    use crate::model::{LinkState, NewTask, StageId, TaskId, TaskPatch};
    use crate::remote::{RemoteItem, parse_item_url};

    fn url(n: u32) -> String {
        format!("https://forgejo/xleon/foo/issues/{n}")
    }

    fn add(url: &str, service: Option<&str>, name: Option<&str>) -> AddLink {
        AddLink {
            url: url.into(),
            service: service.map(Into::into),
            name: name.map(Into::into),
            ..Default::default()
        }
    }

    fn item(n: u32) -> RemoteItem {
        parse_item_url(&url(n), Some("forgejo")).unwrap()
    }

    fn link(store: &mut Store, task: TaskId, n: u32) {
        store
            .link_task(task, &add(&url(n), Some("forgejo"), None))
            .unwrap();
    }

    fn secs(s: i64) -> DateTime<Utc> {
        Utc::now() - TimeDelta::seconds(s)
    }

    /// `Some(completed)` if the task came back (the rule touched it), `None` if not.
    fn apply(store: &mut Store, n: u32, state: LinkState, at: DateTime<Utc>) -> Option<bool> {
        store
            .apply_remote_state(&item(n), state, at)
            .unwrap()
            .first()
            .map(|t| t.completed_at.is_some())
    }

    fn done(store: &Store, task: TaskId) -> Option<DateTime<Utc>> {
        store.task(task).unwrap().completed_at
    }

    fn stored(store: &Store, n: u32) -> Option<DateTime<Utc>> {
        store
            .conn
            .query_row(
                "SELECT completed_task_at FROM task_links WHERE remote_id = ?1",
                params![n.to_string()],
                |r| r.get(0),
            )
            .unwrap()
    }

    #[test]
    fn a_sync_leaves_the_name_of_a_link_alone() {
        let (mut store, task) = store_with_task("t");
        store
            .link_task(task, &add(&url(1), Some("forgejo"), Some("mine")))
            .unwrap();
        apply(&mut store, 1, LinkState::Closed, secs(100));
        apply(&mut store, 1, LinkState::Open, secs(50));
        assert_eq!(store.task(task).unwrap().links[0].name, "mine");
    }

    #[test]
    fn closing_the_only_link_completes_the_task_and_opening_reopens_it() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, 1);
        // The first event, from Unknown, is a transition.
        assert_eq!(
            apply(&mut store, 1, LinkState::Closed, secs(100)),
            Some(true)
        );
        let at = done(&store, task).unwrap();
        assert_eq!(stored(&store, 1), Some(at));
        assert_eq!(apply(&mut store, 1, LinkState::Open, secs(50)), Some(false));
        assert_eq!(done(&store, task), None);
        assert_eq!(stored(&store, 1), None);
    }

    #[test]
    fn completing_from_the_forge_clears_the_stage_and_reopening_does_not_restore_it() {
        let (mut store, task) = store_with_factory("t");
        link(&mut store, task, 1);
        store
            .update_task(
                task,
                TaskPatch {
                    stage: Some(Some(StageId::ON_REVIEW)),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            apply(&mut store, 1, LinkState::Merged, secs(100)),
            Some(true)
        );
        assert_eq!(store.task(task).unwrap().stage, None);
        assert_eq!(store.task(task).unwrap().stage_entered_at, None);
        assert_eq!(
            store.task(task).unwrap().completed_from,
            Some(StageId::ON_REVIEW)
        );
        assert_eq!(apply(&mut store, 1, LinkState::Open, secs(50)), Some(false));
        assert_eq!(store.task(task).unwrap().stage, None);
    }

    #[test]
    fn reopening_from_the_forge_clears_where_the_task_was_completed_from() {
        let (mut store, task) = store_with_factory("t");
        link(&mut store, task, 1);
        store
            .update_task(
                task,
                TaskPatch {
                    stage: Some(Some(StageId::IN_PROGRESS)),
                    ..Default::default()
                },
            )
            .unwrap();
        apply(&mut store, 1, LinkState::Merged, secs(100));
        assert_eq!(
            store.task(task).unwrap().completed_from,
            Some(StageId::IN_PROGRESS)
        );
        assert_eq!(apply(&mut store, 1, LinkState::Open, secs(50)), Some(false));
        assert_eq!(done(&store, task), None);
        assert_eq!(store.task(task).unwrap().completed_from, None);
    }

    #[test]
    fn a_merge_completes_and_a_deleted_or_unknown_item_alone_does_not() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, 1);
        assert_eq!(apply(&mut store, 1, LinkState::Deleted, secs(9)), None);
        assert_eq!(apply(&mut store, 1, LinkState::Unknown, secs(8)), None);
        assert_eq!(done(&store, task), None);
        assert_eq!(apply(&mut store, 1, LinkState::Merged, secs(7)), Some(true));
    }

    #[test]
    fn the_same_state_later_only_refreshes_state_at_and_does_not_recomplete() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, 1);
        apply(&mut store, 1, LinkState::Closed, secs(100));
        store.uncomplete_task(task).unwrap();
        assert_eq!(apply(&mut store, 1, LinkState::Closed, secs(50)), None);
        assert_eq!(done(&store, task), None);
        let at: Option<DateTime<Utc>> = store
            .conn
            .query_row("SELECT state_at FROM task_links", [], |r| r.get(0))
            .unwrap();
        assert!(at.unwrap() > secs(60));
    }

    #[test]
    fn an_old_or_repeated_event_is_ignored() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, 1);
        let heard = secs(50);
        apply(&mut store, 1, LinkState::Closed, heard);
        let at = done(&store, task);
        assert_eq!(apply(&mut store, 1, LinkState::Open, heard), None);
        assert_eq!(apply(&mut store, 1, LinkState::Open, secs(60)), None);
        assert_eq!(done(&store, task), at);
    }

    #[test]
    fn a_task_the_user_completed_or_reopened_in_between_is_left_alone() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, 1);
        store.complete_task(task).unwrap();
        // Already completed by the user: nothing stored, and opening does not reopen.
        assert_eq!(apply(&mut store, 1, LinkState::Closed, secs(50)), None);
        assert_eq!(stored(&store, 1), None);
        assert_eq!(apply(&mut store, 1, LinkState::Open, secs(40)), None);
        assert!(done(&store, task).is_some());

        // Completed by the sync, then by the user again at another time.
        store.uncomplete_task(task).unwrap();
        apply(&mut store, 1, LinkState::Closed, secs(30));
        store.uncomplete_task(task).unwrap();
        store.complete_task(task).unwrap();
        assert_eq!(apply(&mut store, 1, LinkState::Open, secs(20)), None);
        assert!(done(&store, task).is_some());
    }

    #[test]
    fn with_two_links_the_last_close_completes_and_any_link_stored_value_reopens() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, 1);
        link(&mut store, task, 2);
        assert_eq!(apply(&mut store, 1, LinkState::Open, secs(100)), None);
        assert_eq!(apply(&mut store, 2, LinkState::Open, secs(100)), None);
        assert_eq!(apply(&mut store, 1, LinkState::Closed, secs(90)), None);
        assert_eq!(
            apply(&mut store, 2, LinkState::Merged, secs(80)),
            Some(true)
        );
        assert_eq!(stored(&store, 1), None);
        assert!(stored(&store, 2).is_some());
        // The first link, which stored nothing, reopens it.
        assert_eq!(apply(&mut store, 1, LinkState::Open, secs(70)), Some(false));
        assert_eq!(stored(&store, 2), None);
    }

    #[test]
    fn a_task_in_the_trash_and_a_detached_link_are_not_touched() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, 1);
        store.delete_task(task).unwrap();
        assert_eq!(apply(&mut store, 1, LinkState::Closed, secs(50)), None);
        let row = store.task(task).unwrap();
        assert_eq!(row.completed_at, None);
        assert_eq!(row.links[0].state, LinkState::Closed);
        store.restore_task(task).unwrap();

        let id = store.task(task).unwrap().links[0].id.to_string();
        store.detach_link(task, &id).unwrap();
        assert_eq!(apply(&mut store, 1, LinkState::Open, secs(40)), None);
        let state: String = store
            .conn
            .query_row("SELECT state FROM task_links", [], |r| r.get(0))
            .unwrap();
        assert_eq!(state, "closed");
        // An item nobody links.
        assert_eq!(apply(&mut store, 9, LinkState::Closed, secs(40)), None);
    }

    #[test]
    fn two_tasks_on_one_item_follow_the_rule_each_on_its_own_links() {
        let (mut store, alone) = store_with_task("alone");
        let project = store.task(alone).unwrap().project_id;
        let busy = store
            .add_task(&NewTask {
                project_id: project,
                title: "busy".into(),
                ..Default::default()
            })
            .unwrap()
            .id;
        link(&mut store, alone, 1);
        link(&mut store, busy, 1);
        link(&mut store, busy, 2);
        assert_eq!(apply(&mut store, 2, LinkState::Open, secs(100)), None);

        // The item closes: the task with nothing else open completes, the other does not.
        let changed = store
            .apply_remote_state(&item(1), LinkState::Closed, secs(90))
            .unwrap();
        assert_eq!(changed.iter().map(|t| t.id).collect::<Vec<_>>(), [alone]);
        assert!(done(&store, alone).is_some());
        assert_eq!(done(&store, busy), None);
        // Both rows heard the event.
        let states: Vec<String> = store
            .conn
            .prepare("SELECT state FROM task_links WHERE remote_id = '1'")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(states, ["closed", "closed"]);

        // The other pull request merges: now the second task completes too.
        let changed = store
            .apply_remote_state(&item(2), LinkState::Merged, secs(80))
            .unwrap();
        assert_eq!(changed.iter().map(|t| t.id).collect::<Vec<_>>(), [busy]);

        // The item opens again: each task reopens from its own stored completion.
        let changed = store
            .apply_remote_state(&item(1), LinkState::Open, secs(70))
            .unwrap();
        assert_eq!(changed.len(), 2);
        assert_eq!(done(&store, alone), None);
        assert_eq!(done(&store, busy), None);
    }

    #[test]
    fn a_detached_link_of_one_task_does_not_stop_the_event_for_the_other() {
        let (mut store, left) = store_with_task("left");
        let project = store.task(left).unwrap().project_id;
        let kept = store
            .add_task(&NewTask {
                project_id: project,
                title: "kept".into(),
                ..Default::default()
            })
            .unwrap()
            .id;
        link(&mut store, left, 1);
        link(&mut store, kept, 1);
        let id = store.task(left).unwrap().links[0].id.to_string();
        store.detach_link(left, &id).unwrap();
        let changed = store
            .apply_remote_state(&item(1), LinkState::Closed, secs(50))
            .unwrap();
        assert_eq!(changed.iter().map(|t| t.id).collect::<Vec<_>>(), [kept]);
        assert_eq!(done(&store, left), None);
    }

    #[test]
    fn the_completion_time_stays_between_the_creation_and_now() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, 1);
        let future = Utc::now() + TimeDelta::days(2);
        apply(&mut store, 1, LinkState::Closed, future);
        assert!(done(&store, task).unwrap() <= Utc::now());

        let project = store.task(task).unwrap().project_id;
        let other = store
            .add_task(&NewTask {
                project_id: project,
                title: "o".into(),
                ..Default::default()
            })
            .unwrap()
            .id;
        link(&mut store, other, 2);
        let created = store.task(other).unwrap().created_at;
        apply(
            &mut store,
            2,
            LinkState::Closed,
            created - TimeDelta::days(2),
        );
        assert_eq!(done(&store, other), Some(created));
    }
}
