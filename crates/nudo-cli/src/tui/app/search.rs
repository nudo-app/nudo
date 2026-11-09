//! What is searched for, when that goes to the server, and the task to select once a
//! search finds it. What the server found is in `Data`, which the rows are built from.

use std::time::{Duration, Instant};

use nudo_core::model::TaskId;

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
