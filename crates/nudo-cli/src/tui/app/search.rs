//! What is searched for, when that goes to the server, the [`Search`] it asks for, and the
//! task to select once a search finds it. What the server found is in `Data`, which the rows are built from.

use std::time::{Duration, Instant};

use nudo_core::model::{ProjectId, Task, TaskId};

use super::detail::Way;
use super::{App, Focus, Input, InputKind, Modal, View};
use crate::tui::shared::effect::Search;

/// How long typing has to stop before a search goes to the server.
pub const SEARCH_DEBOUNCE: Duration = Duration::from_millis(200);

#[derive(Default)]
pub struct SearchState {
    /// What was typed in the search box.
    filter: String,
    /// When the search that is due goes to the server.
    at: Option<Instant>,
    /// A task just written that the search has yet to find, to select when it does.
    select_when_found: Option<TaskId>,
    /// The task with the keys and the way to it, when the search was opened with the list
    /// off the row: `esc` goes back there.
    from: Option<(TaskId, Way)>,
}

impl SearchState {
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// When the search that is due goes to the server, if one is.
    pub fn at(&self) -> Option<Instant> {
        self.at
    }

    /// Whether something is searched for. Spaces search for nothing.
    pub(super) fn active(&self) -> bool {
        !self.filter.trim().is_empty()
    }

    /// Whether the search that is due can go at `now`.
    pub(super) fn due(&self, now: Instant) -> bool {
        self.at.is_some_and(|at| at <= now)
    }

    /// The task to select once the search finds it.
    pub(super) fn select_when_found(&self) -> Option<TaskId> {
        self.select_when_found
    }

    /// Sets what is searched for, and returns whether it is something: that goes to the
    /// server once typing stops, from `now`. Nothing is searched for at once.
    pub(super) fn set_filter(&mut self, filter: String, now: Instant) -> bool {
        self.filter = filter;
        if self.active() {
            self.send_at(now + SEARCH_DEBOUNCE);
            return true;
        }
        self.at = None;
        self.select_when_found = None;
        false
    }

    /// The search goes to the server at `at`.
    pub(super) fn send_at(&mut self, at: Instant) {
        self.at = Some(at);
    }

    /// Runs the active search again at `now`, unless it is waiting for typing to stop.
    pub(super) fn soon(&mut self, now: Instant) {
        if self.active() {
            self.at.get_or_insert(now);
        }
    }

    /// The search that was due is on its way.
    pub(super) fn sent(&mut self) {
        self.at = None;
    }

    /// Selects `id` once the search finds it, or nothing.
    pub(super) fn select_once_found(&mut self, id: Option<TaskId>) {
        self.select_when_found = id;
    }
}

impl Search {
    /// The search the app needs now, if any.
    pub fn of(app: &App) -> Option<Self> {
        let query = app.search().filter().trim();
        (!query.is_empty()).then(|| Self {
            query: query.to_string(),
            project: Self::project_of(app.list().view()),
        })
    }

    /// A search for `query` in `view`, as [`Self::of`] makes it.
    #[cfg(test)]
    pub fn new(query: &str, view: View) -> Self {
        Self {
            query: query.into(),
            project: Self::project_of(view),
        }
    }

    fn project_of(view: View) -> Option<ProjectId> {
        match view {
            View::Project(id) => Some(id),
            _ => None,
        }
    }

    /// Whether its results are the ones of `view`. The global views share them.
    pub fn covers_view(&self, view: View) -> bool {
        self.project == Self::project_of(view)
    }
}

impl App {
    /// Whether something is being searched for. Spaces search for nothing.
    pub fn search_active(&self) -> bool {
        self.search.active()
    }

    /// Sets what is searched for. An empty search clears at once, with no request; any
    /// other goes to the server when typing stops, and the list stays until it answers.
    pub(in crate::tui) fn set_filter(&mut self, filter: String) {
        if !self.search.set_filter(filter, Instant::now()) {
            let stale = self.data.clear_search();
            self.data_changed(stale);
        }
    }

    /// Opens the search box. From a task with the list off the row, the keys go to the list
    /// first, so that what is searched is in sight.
    pub(in crate::tui) fn open_search(&mut self) {
        self.search.from = None;
        if self.list_off_row()
            && let Some(id) = self.detail.task()
        {
            let way = self.detail.take_path();
            self.detail.put_path(way.clone());
            self.search.from = Some((id, way));
            self.back_to_list();
        }
        let input = Input::new(InputKind::Search, self.search.filter());
        self.open(Modal::Input(input));
    }

    /// `esc` in the search box: nothing is searched for, and a task whose list was off the
    /// row has the keys again, with its panels as they were.
    pub(in crate::tui) fn cancel_search(&mut self) {
        self.set_filter(String::new());
        if let Some((id, way)) = self.search.from.take()
            && self.task(id).is_some()
        {
            self.select_task(id);
            self.detail.put_path(way);
            self.keep_if_unselected(id);
            self.set_focus(Focus::Detail);
        }
    }

    /// The search box changed.
    pub(in crate::tui) fn search_typed(&mut self, filter: String) {
        self.set_filter(filter);
        if !self.search_active() {
            self.select_first_task();
        }
    }

    /// Runs the active search again, as soon as the wait for typing to stop allows.
    pub(super) fn search_soon(&mut self) {
        self.search.soon(Instant::now());
    }

    /// The search to send at `now`, if one is due.
    pub fn search_due(&self, now: Instant) -> Option<Search> {
        self.search.due(now).then(|| Search::of(self)).flatten()
    }

    /// The search that was due is on its way.
    pub fn search_sent(&mut self) {
        self.search.sent();
    }

    /// Takes in the answer to a search. An answer to anything but the search of the
    /// moment is dropped, which also means that one is still to be sent.
    pub fn search_ended(&mut self, search: Search, result: crate::error::Result<Vec<Task>>) {
        if Search::of(self).as_ref() != Some(&search) {
            self.search_soon();
            return;
        }
        match result {
            Ok(hits) => {
                let same = self.data.results().is_some_and(|r| r.search == search);
                let stale = self.data.set_results(search, hits);
                self.data_changed(stale);
                let shown = self
                    .search
                    .select_when_found()
                    .filter(|id| self.list.shows(*id));
                match shown {
                    Some(id) => self.select_written(id),
                    None if !same => {
                        self.select_first_task();
                        self.sync_detail();
                    }
                    None => {}
                }
                // With a search still due, this answer may predate the write.
                if self.search.at().is_none() {
                    self.search.select_once_found(None);
                }
            }
            Err(e) => self.set_status(e.localized(), true),
        }
    }

    /// Whether the list shows what the server found.
    pub fn searched(&self) -> bool {
        self.list.shown_results(&self.data).is_some()
    }

    /// The first task of the panels, the one with the keys first, when what is under it
    /// may not all be loaded and has not come since the reload: a result need not be
    /// loaded, and neither need what is under it, and a loaded task misses the completed
    /// tasks under it older than yesterday unless they are shown. The details draw all of
    /// them, so they ask for them, one at a time.
    pub fn subtasks_wanted(&self) -> Option<TaskId> {
        let open = self.detail.task();
        let others = self.detail.path().filter(|id| Some(*id) != open);
        (open.into_iter().chain(others)).find_map(|id| self.subtasks_wanted_by(id))
    }

    /// What to ask for to draw the panel of `id`, if anything.
    fn subtasks_wanted_by(&self, id: TaskId) -> Option<TaskId> {
        let task = self.task(id)?;
        // A subtask opened alone that only what is under another brought: its parent's are
        // asked again after a reload, so that it shows what was written to it, or goes.
        if self.detail.alone_of(id)
            && self.data.loaded(id).is_none()
            && let Some(parent) = task.parent_id
        {
            return (!self.data.subtasks_fresh(parent)).then_some(parent);
        }
        // Fetched subtasks are asked again after a reload even when nothing old is left,
        // so one the server no longer has does not stay.
        let may_miss = self.data.results().is_some()
            || self.data.older().by_project.get(&task.project_id) > Some(&0)
            || self.data.has_found_subtasks(id);
        (may_miss && !self.data.subtasks_fresh(id)).then_some(id)
    }

    /// Takes in the subtasks of the open task.
    pub fn subtasks_ended(&mut self, id: TaskId, result: crate::error::Result<Vec<Task>>) {
        match result {
            Ok(subtasks) => {
                let above = self.open_task().map(|t| self.above(t));
                self.data.subtasks_came(id, Some(subtasks));
                self.reorders.reapply_to_found(&mut self.data);
                // The task opened alone is gone: back to what it was under.
                if self.detail.alone() && self.open_task().is_none() {
                    let path = self.detail.take_path();
                    if !self.open_above(path, &above.unwrap_or_default()) {
                        self.select_task(id);
                        self.open_detail();
                    }
                }
                self.prune_panels();
                self.drop_gone_highlight();
                self.drop_orphan_subtask_draft();
            }
            Err(e) => {
                // Asked once per reload, whatever the answer.
                self.data.subtasks_came(id, None);
                self.set_status(e.localized(), true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_waits_for_typing_to_stop() {
        let mut search = SearchState::default();
        let now = Instant::now();
        assert!(search.set_filter("milk".into(), now));
        assert!(search.active());
        assert!(!search.due(now));
        assert!(search.due(now + SEARCH_DEBOUNCE));
        // A reload asks for it again, but not sooner than typing allows.
        search.soon(now);
        assert_eq!(search.at(), Some(now + SEARCH_DEBOUNCE));
        search.sent();
        assert!(!search.due(now + SEARCH_DEBOUNCE));
        search.soon(now);
        assert!(search.due(now));
    }

    #[test]
    fn spaces_search_for_nothing_at_once() {
        let mut search = SearchState::default();
        let now = Instant::now();
        search.set_filter("milk".into(), now);
        search.select_once_found(Some(TaskId::now_v7()));
        assert!(!search.set_filter("  ".into(), now));
        assert_eq!((search.filter(), search.at()), ("  ", None));
        assert_eq!(search.select_when_found(), None);
        search.soon(now);
        assert_eq!(search.at(), None, "nothing to run again");
    }
}
