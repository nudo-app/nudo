//! Links between tasks: the short ids written in a task's notes and comments that name
//! another task the TUI knows, which the detail underlines. Only what is loaded or was
//! found counts, so nothing goes to the server: every open task of every project is
//! loaded, and a word that happens to read as hex (`decade`) is a link only when a known
//! task's id really ends in it.
//!
//! Following a link opens the task it names wherever it is: the list changes view, shows
//! completed tasks, or drops the search or the label filter that hides it, as needed. A
//! subtask opens in its parent, highlighted; in the factory view, which does not reveal a
//! task with no stage (ADR 0097), in its own row when the parent is hidden, and a task it
//! hides gets its own notice. [`History`] remembers where each link was
//! followed from, for `-` to go back there.
//!
//! From the keyboard, `]` and `[` choose the next or the previous link the detail drew, to
//! a task or not, and `enter` follows the chosen one. A web, mail or file link, clicked or
//! chosen, goes to the system's opener; over SSH, where that would open it on the wrong
//! machine, its address is copied instead, for the terminal's modifier-click (ADR 0033).

use std::collections::HashSet;

use nudo_core::model::{Task, TaskId};

use super::select::{Link, LinkTo};
use super::{App, CompletedFilter, DetailItem, Focus, View};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::links::{self, OpenUrl, TaskRefs};

/// How many places `-` can go back through.
const HISTORY_CAP: usize = 50;

/// Where the TUI was: the view, the open task and its highlighted subtask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
    view: View,
    task: TaskId,
    subtask: Option<TaskId>,
}

/// Why a task cannot be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unreachable {
    /// The task is gone, or not loaded and not found by the search.
    Gone,
    /// The factory view hides the task, and it stays on (ADR 0097).
    Hidden,
}

/// The places links were followed from, the last one on top. The oldest goes once there
/// are [`HISTORY_CAP`] of them.
#[derive(Default)]
pub(super) struct History(Vec<Place>);

impl History {
    fn push(&mut self, place: Place) {
        if self.0.len() == HISTORY_CAP {
            self.0.remove(0);
        }
        self.0.push(place);
    }

    fn pop(&mut self) -> Option<Place> {
        self.0.pop()
    }
}

impl App {
    /// The short ids in `task`'s notes and comments that name one other task, loaded or
    /// found, each with that task. One that names no task, more than one, or `task` itself
    /// is left out.
    pub(in crate::tui) fn task_refs(&self, task: &Task) -> TaskRefs {
        let texts = std::iter::once(task.notes_md.as_str())
            .chain(task.comments.iter().map(|c| c.body_md.as_str()));
        let mut refs = TaskRefs::default();
        let mut seen = HashSet::new();
        for short in texts.flat_map(links::short_ids) {
            if !seen.insert(short) {
                continue;
            }
            match self.data.with_short_id(short) {
                Some(found) if found.id != task.id => refs.insert(short, found.id),
                _ => {}
            }
        }
        self.add_path_refs(task, &mut refs);
        refs
    }

    /// [`Self::task_refs`] of the open task, as found after the last change to the data, the
    /// open task or the paths; found now if nothing has yet (a frame drawn with no message
    /// in between).
    pub(in crate::tui) fn open_task_refs(&self, task: &Task) -> TaskRefs {
        match self.detail.refs(task.id) {
            Some(refs) => refs.clone(),
            None => self.task_refs(task),
        }
    }

    /// Opens the task a link names, as the list shows it: a subtask in its parent, with
    /// it highlighted, or, if the factory view hides the parent, in its own row. The view, the completed tasks shown, the search, the label filter
    /// and the folds change as needed for the list to show it, and the focus goes to the
    /// detail. Where the TUI was goes on the history for `-`. A task that is gone leaves
    /// everything as it is, with a notice. A reload is needed when every completed task
    /// shows after it.
    pub(in crate::tui) fn follow_link(&mut self, id: TaskId) -> Option<Effect> {
        let here = self.place();
        let parent = self.task(id).and_then(|t| t.parent_id);
        let (row, subtask) = match parent.filter(|p| self.task(*p).is_some()) {
            Some(parent) => (parent, Some(id)),
            None => (id, None),
        };
        let mut reached = self.go_to(row, subtask, None);
        if reached == Err(Unreachable::Hidden) && subtask.is_some() {
            // The factory view hides the parent, but lists the subtask in its own row.
            reached = self.go_to(id, None, None);
        }
        if let (Ok(_), Some(here)) = (reached, here) {
            self.history.push(here);
        }
        self.reached(reached)
    }

    /// `-`: goes back to where the last link was followed from, or says there is nowhere
    /// to go.
    pub(in crate::tui) fn go_back(&mut self) -> Option<Effect> {
        let Some(place) = self.history.pop() else {
            self.set_status(fl!("tui-history-empty"), false);
            return None;
        };
        let reached = self.go_to(place.task, place.subtask, Some(place.view));
        self.reached(reached)
    }

    /// `]` (`forward`) or `[`: chooses the link after or before the chosen one in the open
    /// task, going round at the ends; with none chosen, the first or the
    /// last. A task with no links says so.
    pub(in crate::tui) fn step_link(&mut self, forward: bool) {
        let count = self.drawn_links().len();
        if count == 0 {
            self.set_status(fl!("tui-no-links"), false);
            return;
        }
        let next = match self.detail.link().filter(|at| *at < count) {
            Some(at) if forward => (at + 1) % count,
            Some(at) => (at + count - 1) % count,
            None if forward => 0,
            None => count - 1,
        };
        self.detail.highlight(Some(DetailItem::Link(next)));
    }

    /// `enter`: follows the chosen link, if any: to a task, see [`Self::follow_link`]; to
    /// an address, see [`Self::open_link`].
    pub(in crate::tui) fn follow_chosen_link(&mut self) -> Option<Effect> {
        let at = self.detail.link()?;
        match self.drawn_links().get(at)?.to.clone() {
            LinkTo::Task(task) => self.follow_link(task),
            LinkTo::Url(url) => {
                self.open_link(url);
                None
            }
        }
    }

    /// Whether the TUI runs over SSH, where it leaves links to the terminal: the system's
    /// opener would open them on the wrong machine.
    pub fn set_over_ssh(&mut self, over_ssh: bool) {
        self.chrome.set_over_ssh(over_ssh);
    }

    /// Leaves a web, mail or file address for the event loop to open with the system's
    /// opener. Over SSH, it copies the address instead and says why.
    pub(in crate::tui) fn open_link(&mut self, url: OpenUrl) {
        if self.chrome.over_ssh() {
            self.copy_to_clipboard(url.as_str().to_owned());
            self.set_status(fl!("tui-link-copied-ssh"), false);
        } else {
            self.outbox.open_url(url);
        }
    }

    /// The links the last frame drew in the open task, in reading order.
    fn drawn_links(&self) -> &[Link] {
        let open = self.detail.task();
        self.frame_map
            .detail_text()
            .filter(|text| Some(text.task) == open)
            .map_or(&[], |text| &text.links)
    }

    /// Where the TUI is, if a task is open.
    fn place(&self) -> Option<Place> {
        let task = self.detail.task()?;
        // A task opened alone is only reached through its parent's detail.
        let parent = self
            .detail
            .alone()
            .then(|| self.task(task)?.parent_id)
            .flatten();
        Some(match parent {
            Some(parent) => Place {
                view: self.list.view(),
                task: parent,
                subtask: Some(task),
            },
            None => Place {
                view: self.list.view(),
                task,
                subtask: self.detail.subtask(),
            },
        })
    }

    /// What getting to a task needs (see [`Self::go_to`]), or a notice of why it cannot.
    fn reached(&mut self, reached: Result<bool, Unreachable>) -> Option<Effect> {
        match reached {
            Ok(reload) => reload.then_some(Effect::Reload),
            Err(Unreachable::Gone) => {
                self.set_status(fl!("tui-link-gone"), true);
                None
            }
            Err(Unreachable::Hidden) => {
                self.set_status(fl!("tui-link-factory-hides"), true);
                None
            }
        }
    }

    /// Selects and opens task `row` with `subtask` highlighted, first in `view` if one is
    /// given, revealing it if the list does not show it, and moves the focus there.
    /// Returns whether a reload is needed, or why the list cannot show the task, leaving
    /// everything as it was. A loaded task can be shown unless the factory view hides it
    /// (it does not reveal a task with no stage, ADR 0097); one only a search found, only
    /// while that search shows it here.
    fn go_to(
        &mut self,
        row: TaskId,
        subtask: Option<TaskId>,
        view: Option<View>,
    ) -> Result<bool, Unreachable> {
        let task = self.task(row).ok_or(Unreachable::Gone)?.clone();
        let switch = view.filter(|v| *v != self.list.view());
        let found_here = switch.is_none() && self.list.found_in_view(&task, &self.data);
        if self.data.loaded(row).is_none() && !found_here {
            return Err(Unreachable::Gone);
        }
        if !(found_here || switch.is_none() && self.list.shows(row)) {
            // The view the reveal would take the task to.
            let at = switch.unwrap_or_else(|| self.list.view());
            let at = if self.list.shows_under(&task, at, CompletedFilter::All) {
                at
            } else {
                View::Project(task.project_id)
            };
            if self.list.factory_would_hide(&task, at, &self.data) {
                return Err(Unreachable::Hidden);
            }
        }
        let mut reload = false;
        if let Some(view) = switch {
            reload |= self.change_view(view);
        }
        // A subtask folded under its parent unfolds as it is selected.
        self.select_task(row);
        if !self.list.shows(row) {
            reload |= self.reveal(&task);
            self.select_task(row);
        }
        if !self.list.shows(row) {
            return Err(Unreachable::Hidden);
        }
        self.detail.open(Some(row));
        self.highlight_subtask(subtask);
        self.set_focus(Focus::Detail);
        Ok(reload)
    }

    /// Makes the list show a task it does not: within the search if it found the task,
    /// and otherwise in its project's view if the view does not list it, among the
    /// completed tasks shown and without the search; then without the label filter that
    /// hides it, and with its section unfolded. Returns whether a reload is needed.
    fn reveal(&mut self, task: &Task) -> bool {
        let reload = !self.list.found_in_view(task, &self.data) && self.reveal_unsearched(task);
        if !self.list.labels().passes(task, &self.data) {
            self.clear_label_filter();
            self.set_status(fl!("tui-link-labels-cleared"), false);
        }
        if let Some(rows) = self.list.unfold_section_of(task, &self.data) {
            self.rows_changed(rows);
        }
        reload
    }

    /// For a task the search does not show: its project's view if the view does not list
    /// it, the completed tasks it is among, and no search. Returns whether a reload is
    /// needed.
    fn reveal_unsearched(&mut self, task: &Task) -> bool {
        let mut reload = false;
        let view = self.list.view();
        if !self.list.shows_under(task, view, CompletedFilter::All) {
            reload |= self.change_view(View::Project(task.project_id));
        }
        reload |= self.show_done_of(task);
        // The search hides the task, or would run again here and select its first hit.
        if self.search.active() {
            self.set_filter(String::new());
            self.set_status(fl!("tui-link-search-cleared"), false);
        }
        reload
    }

    /// Shows another view. Returns whether a reload is needed.
    fn change_view(&mut self, view: View) -> bool {
        let changed = self.set_view(view);
        self.view_changed(changed).is_some()
    }

    /// Shows the completed tasks a completed task is among, if the list does not: the
    /// narrowest way that shows it, today's, then the recent ones, or else all of them,
    /// which needs a reload. Each shows what the one before it does, so one the list does
    /// not show already is always wider than the list's.
    fn show_done_of(&mut self, task: &Task) -> bool {
        let view = self.list.view();
        if self.list.shows_under(task, view, self.list.done()) {
            return false;
        }
        let done = [CompletedFilter::Today, CompletedFilter::Recent]
            .into_iter()
            .find(|&done| self.list.shows_under(task, view, done))
            .unwrap_or(CompletedFilter::All);
        self.widen_done(done)
    }

    /// Shows completed tasks as `done`. Returns whether a reload is needed.
    fn widen_done(&mut self, done: CompletedFilter) -> bool {
        if done == CompletedFilter::All {
            self.data.first_older_page();
        }
        let rows = self.list.set_done(done, &self.data);
        self.rows_changed(rows);
        self.set_status(fl!("tui-done-shown", what = done.label()), false);
        done == CompletedFilter::All
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::{ProjectId, TaskCount, TaskId};
    use uuid::Uuid;

    use super::*;
    use crate::tui::tests::fixture::{comment, local_noon, project, task};

    fn with_id(title: &str, project: ProjectId, id: u128) -> Task {
        Task {
            id: TaskId::from_uuid(Uuid::from_u128(id)),
            ..task(title, project, None, None)
        }
    }

    #[test]
    fn the_short_ids_of_known_tasks_in_notes_and_comments_are_links() {
        let here = project("here", nudo_core::model::ProjectKind::Git);
        let p = here.project.id;
        let mut open = with_id("open", p, 0x1_00aa_a001);
        let target = with_id("target", p, 0x1_00bb_b002);
        let in_comment = with_id("in a comment", p, 0x1_00cc_c003);
        let twin = with_id("twin", p, 0x1_00dd_d004);
        let other_twin = with_id("other twin", p, 0x2_00dd_d004);
        open.notes_md = "Depends on bbb002 and bbb002, and on decade.\n\
                         Not aaa001 (itself), nor ddd004 (two tasks), nor eee005."
            .into();
        open.comments = vec![comment(open.id, "Also #ccc003.", local_noon("2026-10-17"))];
        let mut app = App::new(
            Some(p),
            local_noon("2026-10-19").date_naive(),
            "test".into(),
        );
        let tasks = vec![
            open.clone(),
            target.clone(),
            in_comment.clone(),
            twin,
            other_twin,
        ];
        app.set_data(vec![here], tasks, TaskCount::default());

        let refs = app.task_refs(&open);
        let mut expected = TaskRefs::default();
        expected.insert("bbb002", target.id);
        expected.insert("ccc003", in_comment.id);
        assert_eq!(refs, expected);
    }

    #[test]
    fn the_history_goes_back_last_first_and_forgets_the_oldest_past_its_cap() {
        let place = |n: usize| Place {
            view: View::All,
            task: TaskId::from_uuid(Uuid::from_u128(n as u128)),
            subtask: None,
        };
        let mut history = History::default();
        assert_eq!(history.pop(), None);
        for n in 0..=HISTORY_CAP {
            history.push(place(n));
        }
        assert_eq!(history.0.len(), HISTORY_CAP);
        assert_eq!(history.0.first(), Some(&place(1)), "the oldest is gone");
        assert_eq!(history.pop(), Some(place(HISTORY_CAP)));
        assert_eq!(history.pop(), Some(place(HISTORY_CAP - 1)));
    }

    fn app_with(tasks: Vec<Task>, p: ProjectId) -> App {
        let mut app = App::new(
            Some(p),
            local_noon("2026-10-19").date_naive(),
            "test".into(),
        );
        app.set_data(
            vec![project("here", nudo_core::model::ProjectKind::Git)],
            tasks,
            TaskCount::default(),
        );
        app
    }

    #[test]
    fn a_short_id_shared_by_two_tasks_names_none() {
        let p = ProjectId::now_v7();
        let app = app_with(
            vec![
                with_id("one", p, 0x1_00dd_d004),
                with_id("two", p, 0x2_00dd_d004),
            ],
            p,
        );
        assert!(app.data.with_short_id("ddd004").is_none());
    }

    #[test]
    fn a_short_id_of_a_found_task_is_a_ref() {
        let p = ProjectId::now_v7();
        let mut app = app_with(vec![with_id("loaded", p, 0x1_00aa_a001)], p);
        let found = with_id("found", p, 0x1_00bb_b002);
        app.data.subtasks_came(
            found.parent_id.unwrap_or(found.id),
            Some(vec![found.clone()]),
        );
        assert_eq!(
            app.data.with_short_id("bbb002").map(|t| t.id),
            Some(found.id)
        );
    }

    #[test]
    fn a_short_id_of_a_loaded_and_another_found_task_names_none() {
        let p = ProjectId::now_v7();
        let mut app = app_with(vec![with_id("loaded", p, 0x1_00aa_a001)], p);
        let found = with_id("found", p, 0x2_00aa_a001);
        app.data.subtasks_came(found.id, Some(vec![found]));
        assert!(app.data.with_short_id("aaa001").is_none());
    }

    #[test]
    fn task_refs_find_a_task_by_its_short_id_among_thousands() {
        let p = ProjectId::now_v7();
        let tasks: Vec<Task> = (0..5000u128)
            .map(|n| with_id(&format!("task {n}"), p, (n << 24) | n))
            .collect();
        let wanted = tasks[1234].id;
        let short = nudo_core::model::short_id(&wanted);
        let mut open = with_id("open", p, u128::MAX);
        open.notes_md = format!("See {short}.");
        let app = app_with(tasks, p);
        let mut expected = TaskRefs::default();
        expected.insert(&short, wanted);
        assert_eq!(app.task_refs(&open), expected);
    }

    #[test]
    fn a_task_with_no_short_ids_has_no_links() {
        let app = App::new(None, local_noon("2026-10-19").date_naive(), "test".into());
        let lonely = task("lonely", ProjectId::now_v7(), None, None);
        assert!(app.task_refs(&lonely).is_empty());
    }
}
