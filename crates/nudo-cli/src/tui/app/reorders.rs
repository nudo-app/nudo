//! The moves made with `J`/`K` that the server has yet to be told. Each one is on screen
//! from the first press: it moved the task in the `Data`. It goes to the server once the
//! presses stop, and the task goes back to where it was if that fails.

use std::time::{Duration, Instant};

use nudo_core::api::Anchor;
use nudo_core::model::TaskId;

use super::data::{Data, RowsStale};
use super::{App, DetailItem, Focus};
use crate::tui::shared::effect::Effect;

/// How long `J`/`K` wait for the next press before the new place of the task is saved.
pub const REORDER_DEBOUNCE: Duration = Duration::from_millis(500);

/// A task moved with `J`/`K` whose new place is yet to be saved.
#[derive(Debug, Clone, Copy)]
struct PendingReorder {
    id: TaskId,
    /// Where it goes, as the server will be told.
    anchor: Anchor,
    /// Where it was before the presses, to go back to if the write fails.
    saved: Option<Anchor>,
    /// When it is saved, unless another press comes first.
    at: Instant,
}

#[derive(Default)]
pub struct Reorders {
    /// In the order they were made. Only the last one gathers the presses that follow on
    /// the same task.
    pending: Vec<PendingReorder>,
    /// The task of the move on its way, and where it was before.
    sent: Option<(TaskId, Option<Anchor>)>,
}

impl Reorders {
    /// Whether a move has yet to go to the server.
    pub(super) fn is_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// A press moved task `id` to `anchor` at `now`, from `saved`. A press on the task
    /// of the last move gathers into it: the task goes back to where it was before the
    /// first one if the write fails.
    pub(super) fn record(
        &mut self,
        id: TaskId,
        anchor: Anchor,
        saved: Option<Anchor>,
        now: Instant,
    ) {
        let at = now + REORDER_DEBOUNCE;
        match self.pending.last_mut() {
            Some(last) if last.id == id => {
                last.anchor = anchor;
                last.at = at;
            }
            _ => self.pending.push(PendingReorder {
                id,
                anchor,
                saved,
                at,
            }),
        }
    }

    /// Makes every move due by `now`.
    pub(super) fn flush(&mut self, now: Instant) {
        for reorder in &mut self.pending {
            reorder.at = reorder.at.min(now);
        }
    }

    /// The move that is due at `now`, the oldest first. It is on its way from here on;
    /// see [`Self::take_sent`].
    pub(super) fn due(&mut self, now: Instant) -> Option<(TaskId, Anchor)> {
        let first = self.pending.first().filter(|r| r.at <= now)?;
        let PendingReorder {
            id, anchor, saved, ..
        } = *first;
        self.pending.remove(0);
        self.sent = Some((id, saved));
        Some((id, anchor))
    }

    /// How long until the next move is due.
    pub(super) fn wait(&self, now: Instant) -> Option<Duration> {
        let first = self.pending.first()?;
        Some(first.at.saturating_duration_since(now))
    }

    /// The task of the move just taken by [`Self::due`], and where it was before.
    pub(super) fn take_sent(&mut self) -> Option<(TaskId, Option<Anchor>)> {
        self.sent.take()
    }

    /// Moves the tasks of `data`, which a reload just replaced and whose rows are `stale`
    /// already, as the moves not saved yet left them. One whose task or anchor is gone, or
    /// no longer a sibling, is dropped: the server has changed under it.
    pub(super) fn reapply(&mut self, data: &mut Data, _stale: &RowsStale) {
        self.pending
            .retain(|r| data.move_task(r.id, r.anchor).is_some());
    }

    /// Moves the subtasks fetched for the results as the moves not saved yet left them.
    /// The loaded tasks have carried the moves since they came, and the rows are not
    /// built from these.
    pub(super) fn reapply_to_found(&self, data: &mut Data) {
        for reorder in &self.pending {
            data.move_found(reorder.id, reorder.anchor);
        }
    }

    /// Drops every move not saved yet, newest first, putting each task back where it
    /// was. Returns whether there were any, and whether a task moved.
    #[must_use = "the rows are built from the tasks moved: hand it to `App::data_changed`"]
    pub(super) fn drop_all(&mut self, data: &mut Data) -> (bool, Option<RowsStale>) {
        let dropped = std::mem::take(&mut self.pending);
        let mut moved = None;
        for reorder in dropped.iter().rev() {
            if let Some(anchor) = reorder.saved {
                moved = data.move_task(reorder.id, anchor).or(moved);
            }
        }
        (!dropped.is_empty(), moved)
    }

    /// The move of task `id` failed: it goes back to `saved`, and the moves of it made
    /// since, which counted on that one, are dropped.
    #[must_use = "the rows are built from the tasks moved: hand it to `App::data_changed`"]
    pub(super) fn revert(
        &mut self,
        id: TaskId,
        saved: Option<Anchor>,
        data: &mut Data,
    ) -> Option<RowsStale> {
        self.pending.retain(|r| r.id != id);
        saved.and_then(|anchor| data.move_task(id, anchor))
    }
}

impl App {
    /// Moves the task on screen at once; the server is told once the presses stop, see
    /// [`Self::reorder_due`].
    pub(in crate::tui) fn reorder_locally(&mut self, id: TaskId, anchor: Anchor, now: Instant) {
        // A press on another task ends the burst of the one before.
        self.flush_reorders(now);
        let saved = self.data.place_of(id);
        let Some(stale) = self.data.move_task(id, anchor) else {
            return;
        };
        self.reorders.record(id, anchor, saved, now);
        self.data_changed(stale);
        self.select_moved(id);
    }

    /// Makes the moves not saved yet due now, before something that needs them on the
    /// server or takes them out of sight.
    pub fn flush_reorders(&mut self, now: Instant) {
        self.reorders.flush(now);
    }

    /// Whether a move made with `J`/`K` has yet to go to the server.
    pub fn reorder_pending(&self) -> bool {
        self.reorders.is_pending()
    }

    /// The write of the move made with `J`/`K` that is due at `now`, the oldest first.
    /// It is on its way from here on; see [`Self::take_reorder_sent`].
    pub fn reorder_due(&mut self, now: Instant) -> Option<Effect> {
        let (id, anchor) = self.reorders.due(now)?;
        Some(Effect::Reorder(id, anchor))
    }

    /// How long until a move made with `J`/`K` is due; see
    /// [`crate::tui::runtime::worker::Worker::reorder_wait`].
    pub fn reorder_wait(&self, now: Instant) -> Option<Duration> {
        self.reorders.wait(now)
    }

    /// The task of the move just taken by [`Self::reorder_due`], and where it was before.
    pub fn take_reorder_sent(&mut self) -> Option<(TaskId, Option<Anchor>)> {
        self.reorders.take_sent()
    }

    /// Drops the moves not saved yet, newest first, putting each task back where it was.
    /// Returns whether there were any.
    pub fn drop_reorders(&mut self) -> bool {
        let (any, moved) = self.reorders.drop_all(&mut self.data);
        if let Some(stale) = moved {
            self.data_changed(stale);
        }
        any
    }

    /// A move failed: the task goes back to where it was, and the moves of it made since,
    /// which counted on that one, are dropped.
    pub fn revert_reorder(&mut self, id: TaskId, saved: Option<Anchor>) {
        if let Some(stale) = self.reorders.revert(id, saved, &mut self.data) {
            self.data_changed(stale);
        }
    }

    /// Shows a task just moved: the highlighted subtask when the open task has the keys,
    /// otherwise its row.
    pub fn select_moved(&mut self, id: TaskId) {
        let open = self.detail.task().filter(|_| self.focus == Focus::Detail);
        let row = open.and_then(|open| self.detail_row_for(open, id));
        if let Some(row) = row {
            self.choose_item(Some(DetailItem::Subtask(row)));
        } else {
            self.select_written(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::{ProjectId, Task, TaskCount};

    use super::*;
    use crate::tui::tests::fixture::task;

    /// The tests of `Reorders` have no rows to rebuild.
    fn no_rows(_: Option<RowsStale>) {}

    fn loaded(tasks: &[&Task]) -> Data {
        let mut data = Data::default();
        let tasks = tasks.iter().map(|t| (*t).clone()).collect();
        no_rows(Some(data.replace(Vec::new(), tasks, TaskCount::default())));
        data
    }

    fn order(data: &Data) -> Vec<&str> {
        data.tasks().iter().map(|t| t.title.as_str()).collect()
    }

    #[test]
    fn presses_on_one_task_gather_and_another_task_starts_a_move_of_its_own() {
        let mut reorders = Reorders::default();
        let (a, b) = (TaskId::now_v7(), TaskId::now_v7());
        let now = Instant::now();
        reorders.record(a, Anchor::After(b), Some(Anchor::Before(b)), now);
        let later = now + REORDER_DEBOUNCE / 2;
        reorders.record(a, Anchor::Before(b), Some(Anchor::After(b)), later);
        assert_eq!(
            reorders.wait(now),
            Some(REORDER_DEBOUNCE + REORDER_DEBOUNCE / 2)
        );
        reorders.record(b, Anchor::After(a), None, later);

        assert_eq!(
            reorders.due(now + REORDER_DEBOUNCE),
            None,
            "the last press counts"
        );
        let due = later + REORDER_DEBOUNCE;
        assert_eq!(reorders.due(due), Some((a, Anchor::Before(b))));
        assert_eq!(
            reorders.take_sent(),
            Some((a, Some(Anchor::Before(b)))),
            "where it was before the first press"
        );
        assert_eq!(reorders.take_sent(), None);
        assert!(reorders.is_pending());
        assert_eq!(reorders.due(due), Some((b, Anchor::After(a))));
        assert!(!reorders.is_pending());
        assert_eq!(reorders.wait(due), None);
    }

    #[test]
    fn flushing_makes_every_move_due_now() {
        let mut reorders = Reorders::default();
        let now = Instant::now();
        reorders.record(TaskId::now_v7(), Anchor::After(TaskId::now_v7()), None, now);
        assert!(reorders.due(now).is_none());
        reorders.flush(now);
        assert_eq!(reorders.wait(now), Some(Duration::ZERO));
        assert!(reorders.due(now).is_some());
    }

    #[test]
    fn dropping_the_moves_puts_the_tasks_back_newest_first() {
        let p = ProjectId::now_v7();
        let (a, b, c) = (
            task("a", p, None, None),
            task("b", p, None, None),
            task("c", p, None, None),
        );
        let mut data = loaded(&[&a, &b, &c]);
        let mut reorders = Reorders::default();
        let now = Instant::now();
        // `a` after `b`, then `c` before `b`.
        for (id, anchor) in [(a.id, Anchor::After(b.id)), (c.id, Anchor::Before(b.id))] {
            let saved = data.place_of(id);
            no_rows(data.move_task(id, anchor));
            reorders.record(id, anchor, saved, now);
        }
        assert_eq!(order(&data), ["c", "b", "a"]);

        let (any, moved) = reorders.drop_all(&mut data);
        assert!(any && moved.is_some());
        assert_eq!(order(&data), ["a", "b", "c"]);
        assert!(!reorders.is_pending());
        let (any, moved) = reorders.drop_all(&mut data);
        assert!(!any && moved.is_none(), "nothing left");
    }

    #[test]
    fn a_failed_move_goes_back_and_drops_the_later_moves_of_its_task() {
        let p = ProjectId::now_v7();
        let (a, b, c) = (
            task("a", p, None, None),
            task("b", p, None, None),
            task("c", p, None, None),
        );
        let mut data = loaded(&[&a, &b, &c]);
        let mut reorders = Reorders::default();
        let now = Instant::now();
        reorders.record(a.id, Anchor::After(b.id), Some(Anchor::Before(b.id)), now);
        reorders.record(c.id, Anchor::Before(a.id), None, now);
        reorders.record(a.id, Anchor::After(c.id), None, now);
        no_rows(data.move_task(a.id, Anchor::After(c.id)));
        assert_eq!(order(&data), ["b", "c", "a"]);

        let moved = reorders.revert(a.id, Some(Anchor::Before(b.id)), &mut data);
        assert!(moved.is_some());
        assert_eq!(order(&data), ["a", "b", "c"]);
        reorders.flush(now);
        assert_eq!(reorders.due(now), Some((c.id, Anchor::Before(a.id))));
        assert!(!reorders.is_pending(), "the later move of `a` is gone");
    }

    #[test]
    fn a_reload_keeps_the_moves_that_still_apply() {
        let p = ProjectId::now_v7();
        let (a, b, c) = (
            task("a", p, None, None),
            task("b", p, None, None),
            task("c", p, None, None),
        );
        let mut reorders = Reorders::default();
        let now = Instant::now();
        reorders.record(a.id, Anchor::After(b.id), None, now);
        reorders.record(c.id, Anchor::Before(TaskId::now_v7()), None, now);

        let mut data = Data::default();
        let stale = data.replace(Vec::new(), vec![a, b, c], TaskCount::default());
        reorders.reapply(&mut data, &stale);
        no_rows(Some(stale));
        assert_eq!(order(&data), ["b", "a", "c"]);
        reorders.flush(now);
        assert!(reorders.due(now).is_some());
        assert_eq!(reorders.due(now), None, "the move of `c` lost its anchor");
    }
}
