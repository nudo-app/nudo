//! Links between tasks: the short ids written in a task's notes and comments that name
//! another task the TUI knows, which the detail underlines. Only what is loaded or was
//! found counts, so nothing goes to the server: every open task of every project is
//! loaded, and a word that happens to read as hex (`decade`) is a link only when a known
//! task's id really ends in it.
//!
//! Following a link opens the task it names itself, wherever it is, as a double click on
//! it does: its row is selected if the list shows it, and otherwise it opens alone in the
//! detail. The view and its filters (completed tasks, search, labels, the factory view)
//! never change. [`History`] remembers where each link was followed from, for `-` to go
//! back there.
//!
//! From the keyboard, `]` and `[` choose the next or the previous link the detail drew, to
//! a task or not, and `enter` follows the chosen one. A web, mail or file link, clicked or
//! chosen, goes to the system's opener; over SSH, where that would open it on the wrong
//! machine, its address is copied instead, for the terminal's modifier-click (ADR 0033).

use std::collections::HashSet;

use nudo_core::model::{Task, TaskId};
use nudo_core::text::escape_line;

use super::local_paths::{self, Reason, Vetted};
use super::select::{Link, LinkTo};
use super::{App, DetailItem, Focus};
use crate::tui::components::confirm::Confirm;
use crate::tui::shared::effect::Effect;
use crate::tui::shared::links::{self, OpenUrl, TaskRefs};

/// How many places `-` can go back through.
const HISTORY_CAP: usize = 50;

/// Where the TUI was: the open task and its highlighted subtask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
    task: TaskId,
    subtask: Option<TaskId>,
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

    /// Opens the task a link names itself: see [`Self::open_linked`]. Where the TUI was
    /// goes on the history for `-`. A task that is gone leaves everything as it is, with a
    /// notice.
    pub(in crate::tui) fn follow_link(&mut self, id: TaskId) -> Option<Effect> {
        let here = self.place();
        if self.open_linked(id, None)
            && let Some(here) = here
        {
            self.history.push(here);
        }
        None
    }

    /// `-`: goes back to where the last link was followed from, or says there is nowhere
    /// to go.
    pub(in crate::tui) fn go_back(&mut self) -> Option<Effect> {
        let Some(place) = self.history.pop() else {
            self.set_status(fl!("tui-history-empty"), false);
            return None;
        };
        self.open_linked(place.task, place.subtask);
        None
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
    /// opener. A file that can run something, or on another machine, is asked about first
    /// (see [`local_paths::vet`]). Over SSH, it copies the address instead and says why.
    pub(in crate::tui) fn open_link(&mut self, url: OpenUrl) {
        if self.chrome.over_ssh() {
            self.copy_to_clipboard(url.as_str().to_owned());
            self.set_status(fl!("tui-link-copied-ssh"), false);
            return;
        }
        match local_paths::vet(url) {
            Vetted::Open(url) => self.open_vetted(url),
            Vetted::Ask { url, path, reason } => {
                let message = move |path: &str| match reason {
                    Reason::Runs => fl!("tui-link-ask-runs", path = path),
                    Reason::Elsewhere => fl!("tui-link-ask-elsewhere", path = path),
                };
                let path = escape_line(&path).into_owned();
                let question = Confirm::new(path, message, Effect::OpenLink(url));
                self.ask(question.keeping_end());
            }
            Vetted::Gone => self.set_status(fl!("tui-link-file-gone"), true),
        }
    }

    /// Leaves for the opener an address that needs no question, or that got a yes.
    pub(in crate::tui) fn open_vetted(&mut self, url: OpenUrl) {
        self.outbox.open_url(url);
    }

    /// The links the last frame drew in the open task, in reading order.
    fn drawn_links(&self) -> &[Link] {
        let open = self.detail.task();
        open.and_then(|open| self.frame_map.text_of(open))
            .map_or(&[], |text| &text.links)
    }

    /// Where the TUI is, if a task is open.
    fn place(&self) -> Option<Place> {
        Some(Place {
            task: self.detail.task()?,
            subtask: self.detail.subtask(),
        })
    }

    /// Opens task `id` itself with `subtask` highlighted, and moves the focus to the
    /// detail: its row is selected if the list shows it, and otherwise it opens alone,
    /// leaving the list as it is. Returns whether the task exists; if not, says so and
    /// leaves everything as it was.
    fn open_linked(&mut self, id: TaskId, subtask: Option<TaskId>) -> bool {
        if self.task(id).is_none() {
            self.set_status(fl!("tui-link-gone"), true);
            return false;
        }
        self.select_task(id);
        if self.selected_task().is_some_and(|t| t.id == id) {
            self.open_detail();
            self.set_focus(Focus::Detail);
        } else {
            self.open_unlisted(id);
        }
        self.highlight_subtask(subtask);
        true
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
