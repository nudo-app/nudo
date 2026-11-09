//! TUI state, and the operations that change it. No terminal or network here: the handlers
//! of `super::update` turn each message into calls to these operations and the [`Effect`]s
//! the worker carries out against the server.
//!
//! [`App`] is a composition of slices, one per child module, each owning its fields and
//! the invariants between them: [`Data`] (what the server sent), [`ListView`] (what the
//! list shows, and its rows), [`SearchState`], `Reorders` (the `J`/`K` moves not saved
//! yet), [`Detail`] (the open task), `Changes` (what other clients changed), [`Chrome`]
//! (theme, server, sidebar, footer message, clocks) and [`Session`]. Every field is private;
//! the view, the worker, the update handlers and the tests read a slice through its getter
//! (`app.list().view()`) and change state only through `App`'s methods, as the slices'
//! setters are `pub(super)`. The operations that drive a single slice sit next to it, in an
//! `impl App` block of that slice's module: search, changes, undo (in `session`) and
//! reorders. The types around `App` have modules of their own: [`View`] and
//! [`CompletedFilter`] in `views`, [`Modal`] and its [`Input`] in `modal`, and [`Focus`],
//! [`Target`], [`Viewpoint`] and [`HintContext`] in `focus`.
//!
//! The rows of the list are kept, not built at every key. A change to what they are built
//! from returns a `#[must_use]` token: a `RowsStale` from [`Data`], which only
//! `App::data_changed` takes, rebuilding them; a `RowsChanged` from [`ListView`], which only
//! `App::rows_changed` takes, keeping the open task on the selection. A debug build checks
//! the rows against a fresh build whenever the view or a test reads them ([`App::rows`]).

use std::borrow::Cow;
use std::time::Instant;

use chrono::NaiveDate;
use nudo_core::model::{
    ProjectId, ProjectKind, ProjectPath, ProjectSummary, Task, TaskCount, TaskId,
};
use nudo_core::project::ProjectIdentity;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::components::confirm::{self, Confirm};
use super::effect::Effect;
use super::frame_map::{FrameMap, Scroll};
use super::keymap::{self, Action};
use super::select::Selection;
use super::theme::Theme;

mod changes;
mod chrome;
mod data;
mod detail;
mod focus;
mod list;
mod modal;
mod reorders;
mod search;
mod session;
/// Stand-ins for the state set outside key handling, for the tests to reach it.
#[cfg(test)]
mod testing;
mod views;

use changes::Changes;
pub use chrome::{Chrome, Live, Status};
pub use data::Data;
use data::RowsStale;
pub use detail::Detail;
pub use focus::{Focus, HintContext, Target, Viewpoint};
use list::RowsChanged;
pub use list::{ListView, Row, RowId, SectionKey};
pub use modal::{Input, InputKind, Modal, is_interrupt};
#[cfg(test)]
pub use reorders::REORDER_DEBOUNCE;
use reorders::Reorders;
#[cfg(test)]
pub use search::SEARCH_DEBOUNCE;
pub use search::SearchState;
pub use session::{LoadState, Session};
pub use views::{CompletedFilter, View};

pub struct App {
    /// What the server sent.
    data: Data,
    /// What the list shows, and its rows.
    list: ListView,
    /// What is searched for, and when it goes to the server.
    search: SearchState,
    /// Moves made with `J`/`K` that the server has yet to be told.
    reorders: Reorders,
    /// The panel the keys act on.
    focus: Focus,
    /// The open task, the text selected in it, and the text copied from it.
    detail: Detail,
    /// How far the list and the sidebar are scrolled, as the last frame left them.
    scroll: Scroll,
    /// Where the last frame drew each panel, for the mouse. Only [`App::drawn`] writes it.
    frame_map: FrameMap,
    /// What is open over the panels, and takes the keys first.
    modal: Modal,
    /// What other clients changed, until it has shown.
    changes: Changes,
    /// Everything on screen around the tasks: theme, server, sidebar, footer message and
    /// animation clocks.
    chrome: Chrome,
    /// The first load, leaving, undo and the home project.
    session: Session,
}

impl App {
    pub fn new(home_project: Option<ProjectId>, today: NaiveDate, server_label: String) -> Self {
        Self {
            data: Data::default(),
            list: ListView::new(home_project.map_or(View::Today, View::Project), today),
            search: SearchState::default(),
            reorders: Reorders::default(),
            focus: Focus::List,
            detail: Detail::default(),
            scroll: Scroll::default(),
            frame_map: FrameMap::default(),
            modal: Modal::None,
            changes: Changes::default(),
            chrome: Chrome::new(server_label),
            session: Session::new(home_project),
        }
    }

    /// What the server sent.
    pub fn data(&self) -> &Data {
        &self.data
    }

    /// What the list shows, and its rows (read them through [`Self::rows`]).
    pub fn list(&self) -> &ListView {
        &self.list
    }

    /// What is searched for, and when it goes to the server.
    pub fn search(&self) -> &SearchState {
        &self.search
    }

    /// The open task, the text selected in it, and the text copied from it.
    pub fn detail(&self) -> &Detail {
        &self.detail
    }

    /// Everything on screen around the tasks.
    pub fn chrome(&self) -> &Chrome {
        &self.chrome
    }

    /// The session as a whole: the first load, leaving, undo and the home project.
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// The panel the keys act on.
    pub fn focus(&self) -> Focus {
        self.focus
    }

    /// What is open over the panels.
    pub fn modal(&self) -> &Modal {
        &self.modal
    }

    /// Moves the keys to another panel.
    pub(super) fn set_focus(&mut self, focus: Focus) {
        self.focus = focus;
    }

    /// Opens a prompt, a question or a popup over the panels, in place of what was open.
    pub(super) fn open(&mut self, modal: Modal) {
        self.modal = modal;
    }

    /// Takes what is open over the panels out for a key to act on, leaving nothing open;
    /// [`Self::open`] puts it back while it stays open.
    pub(super) fn take_modal(&mut self) -> Modal {
        std::mem::replace(&mut self.modal, Modal::None)
    }

    /// The user did something new: the footer message goes, and a task just written is no
    /// longer selected once a search finds it.
    pub(super) fn dismiss(&mut self) {
        self.chrome.clear_status();
        self.search.select_once_found(None);
    }

    /// The client's date.
    pub fn today(&self) -> NaiveDate {
        self.list.today()
    }

    /// Replaces the data, with `older` completed tasks counted on the server, keeping the
    /// selection on the same row when it still exists. When the open task was deleted,
    /// here or elsewhere, the detail closes and the list shows nothing selected, rather
    /// than opening whatever takes its place; a deleted subtask goes back to its parent, if
    /// the view lists it.
    pub fn set_data(&mut self, projects: Vec<ProjectSummary>, tasks: Vec<Task>, older: TaskCount) {
        let open = self.open_task().map(|t| (t.id, t.parent_id));
        let open_selected =
            open.is_some_and(|(id, _)| self.selected_task().is_some_and(|t| t.id == id));
        let stale = self.data.replace(projects, tasks, older);
        if let Modal::Pick(picker) = &mut self.modal {
            picker.rename(|id| self.data.project_name(id).into_owned());
        }
        if let Some(home) = self.session.home_project()
            && !self.data.has_project(home)
        {
            self.session.set_home(None);
        }
        self.reorders.reapply(&mut self.data, &stale);
        self.search_soon();
        match open.filter(|(id, _)| self.is_gone(*id)) {
            Some((_, parent)) => self.open_task_deleted(stale, parent, open_selected),
            None => self.data_changed(stale),
        }
        if self.detail.subtask().is_some_and(|id| self.is_gone(id)) {
            self.highlight_subtask(None);
        }
    }

    /// The open task is gone: closes it, then opens its parent if the view lists it, or
    /// else leaves nothing selected if the list was on it.
    fn open_task_deleted(&mut self, stale: RowsStale, parent: Option<TaskId>, was_selected: bool) {
        let focus = self.focus;
        // Closed first, so that the rows have no detail to move to the next task.
        self.close_detail();
        self.data_changed(stale);
        match parent.filter(|p| self.list.shows(*p)) {
            Some(parent) => {
                self.select_task(parent);
                self.open_detail();
                self.focus = focus;
            }
            None if was_selected => self.list.unselect(),
            None => {}
        }
    }

    /// Whether a task is known to be gone: no reload brings it, and no search shows it
    /// but as one a reload has shown to be gone.
    fn is_gone(&self, id: TaskId) -> bool {
        if self.data.loaded(id).is_some() {
            return false;
        }
        match self.data.found_task(id) {
            None => true,
            Some(hit) => {
                self.data.results().is_some_and(|r| r.loaded.contains(&id))
                    && self.list.reloads_bring(hit)
            }
        }
    }

    /// What the worker is doing, for what the screen says about it. `writing` is whether
    /// something is being saved.
    pub fn set_work(&mut self, pending: bool, writing: bool, now: Instant) {
        self.chrome.set_work(pending, writing, now);
    }

    /// The project of the starting directory, for [`Self::go_home`]. Under `--follow`,
    /// [`Self::open_followed`] replaces it with the project followed.
    pub fn set_home(&mut self, id: ProjectId) {
        self.session.set_home(Some(id));
    }

    /// Of the first load, which the worker follows.
    pub fn set_load_state(&mut self, state: LoadState) {
        self.session.set_load_state(state);
    }

    /// Ends the session.
    pub fn quit(&mut self) {
        self.session.quit();
    }

    /// Opens the project to start on, once there is data to name it; an explicit `--all`
    /// stays.
    pub fn go_home(&mut self) {
        if let Some(id) = self.session.home_project()
            && self.list.view() != View::All
        {
            self.set_view(View::Project(id));
        }
    }

    /// Whether the key does anything before the first data has come.
    pub fn key_works_at_start(&self, key: KeyEvent) -> bool {
        self.key_quits(key)
            || (keymap::action(key) == Some(Action::Reload)
                && !matches!(self.session.load_state(), LoadState::Stopped(_)))
    }

    /// Moves to another day, which moves tasks between sections.
    pub fn set_today(&mut self, today: NaiveDate) {
        let rows = self.list.set_today(today, &self.data);
        self.rows_changed(rows);
    }

    /// Shows a message in the footer, its time starting now even if it is already shown.
    pub fn set_status(&mut self, text: impl Into<String>, error: bool) {
        self.chrome.set_status(text.into(), error);
    }

    /// Colors for the terminal's background, which `tui::run` detects before the first
    /// frame.
    pub fn set_theme(&mut self, theme: Theme) {
        self.chrome.set_theme(theme);
    }

    /// The `tui.icons` setting.
    pub fn set_icons(&mut self, icons: bool) {
        self.chrome.set_icons(icons);
    }

    /// Whether the server runs on this machine, for its icon.
    pub fn set_server_is_local(&mut self, local: bool) {
        self.chrome.set_server_is_local(local);
    }

    /// Whether the sidebar shows when the terminal is wide enough, as the last session
    /// left it.
    pub fn set_sidebar(&mut self, shown: bool) {
        self.chrome.set_sidebar(shown);
    }

    /// Whether the terminal is wide enough for the sidebar's column, which the event loop
    /// checks at every frame.
    pub fn set_sidebar_fits(&mut self, fits: bool) {
        self.chrome.set_sidebar_fits(fits);
    }

    /// The live connection changed. Going offline forgets the server's version.
    pub fn connection_changed(&mut self, live: Live) {
        self.chrome.connection_changed(live);
    }

    /// The server told its version, which is kept while the live connection is up.
    pub fn server_answered(&mut self, version: Option<String>) {
        self.chrome.server_answered(version);
    }

    /// Per-frame bookkeeping: starts the logo when the sidebar comes into view, moves
    /// to a new day and lets the footer message expire. Returns whether to redraw.
    pub fn tick(&mut self, now: Instant, today: NaiveDate, sidebar_visible: bool) -> bool {
        let mut redraw = self.chrome.tick(now, sidebar_visible);
        // The sidebar under the focus is gone: a window wide enough for its column while
        // that is hidden.
        if !sidebar_visible && self.focus == Focus::Sidebar {
            self.focus = Focus::List;
            redraw = true;
        }
        if today != self.list.today() {
            self.set_today(today);
            redraw = true;
        }
        redraw | self.changes.fade(now)
    }

    /// Whether the logo was still being drawn at the last tick.
    pub fn animating(&self) -> bool {
        self.chrome.animating()
    }

    /// The data the rows are built from changed: rebuilds them.
    fn data_changed(&mut self, stale: RowsStale) {
        let rows = self.list.rebuild(stale, &self.data);
        self.rows_changed(rows);
    }

    /// The rows were rebuilt: keeps the open task on the selection.
    fn rows_changed(&mut self, _rows: RowsChanged) {
        self.sync_detail();
    }

    /// Moves the selection to a task, if the current view shows it.
    pub fn select_task(&mut self, id: TaskId) {
        self.list.select_task(id);
    }

    /// Whether the list shows a selected row.
    pub fn has_selection(&self) -> bool {
        self.list.has_selection()
    }

    /// Moves the selection by `delta` rows, stopping at both ends.
    pub(super) fn move_selection(&mut self, delta: isize) {
        self.list.move_selection(delta);
    }

    /// Selects row `i` of the list.
    pub(super) fn select_row(&mut self, i: usize) {
        self.list.select_row(i);
    }

    /// The last click on a row of the list, which any click takes: only another one on a
    /// row puts one back ([`Self::remember_click`]).
    pub(super) fn take_click(&mut self) -> Option<(Instant, RowId)> {
        self.list.take_click()
    }

    /// Whether a click at `now` on row `i` of the list makes a double click with `last`.
    pub(super) fn is_double_click(
        &self,
        i: usize,
        now: Instant,
        last: Option<(Instant, RowId)>,
    ) -> bool {
        self.list.is_double(i, now, last)
    }

    /// Remembers a click at `now` on row `i` of the list, to tell a double click.
    pub(super) fn remember_click(&mut self, i: usize, now: Instant) {
        self.list.clicked(i, now);
    }

    /// A loaded task, or else one a search found.
    pub fn task(&self, id: TaskId) -> Option<&Task> {
        self.data.task(id)
    }

    /// Subtasks of a task, done or not, in the order the detail lists them: the open
    /// ones first, then the completed ones, the most recent first.
    pub fn subtasks(&self, id: TaskId) -> Vec<&Task> {
        self.data.subtasks(id)
    }

    /// The task shown in the detail panel.
    pub fn open_task(&self) -> Option<&Task> {
        self.task(self.detail.task()?)
    }

    pub fn detail_open(&self) -> bool {
        self.open_task().is_some()
    }

    /// Forgets the text selected in the detail with the mouse.
    pub(super) fn clear_text_selection(&mut self) {
        self.detail.set_selection(None);
    }

    /// Selects text in the detail with the mouse, in place of what was selected.
    pub(super) fn select_text(&mut self, selection: Selection) {
        self.detail.set_selection(Some(selection));
    }

    /// Leaves `text` for the event loop to put on the clipboard.
    pub(super) fn copy_to_clipboard(&mut self, text: String) {
        self.detail.copy(text);
    }

    /// First visible line of the open task.
    pub fn detail_scroll(&self) -> Option<usize> {
        self.detail.scroll()
    }

    /// Scrolls the open task to `line`; the next frame caps it at the last screenful.
    pub(super) fn set_detail_scroll(&mut self, line: usize) {
        self.detail.set_scroll(line);
    }

    /// How far the list and the sidebar are scrolled, as the last frame left them.
    pub fn scroll(&self) -> Scroll {
        self.scroll
    }

    /// Scrolls the sidebar a line down or up, leaving the view as it is; the next frame
    /// caps it at the last screenful.
    pub(super) fn scroll_sidebar(&mut self, down: bool) {
        let offset = self.scroll.sidebar;
        self.scroll.sidebar = if down {
            offset + 1
        } else {
            offset.saturating_sub(1)
        };
    }

    /// Takes in the frame just drawn (see [`super::frame_map`]): the offsets it settled,
    /// in place of the state's, and its map, for the mouse. The event loop calls it right
    /// after each frame, with nothing in between.
    pub fn drawn(&mut self, map: FrameMap) {
        self.scroll = map.scroll;
        if let Some(line) = map.detail_scroll {
            self.set_detail_scroll(line);
        }
        // What is open scrolls on its own: it keeps what the frame settled for it.
        let (input, picker, help) = (map.input_scroll, map.picker_scroll, map.help_scroll);
        match (&mut self.modal, input, picker, help) {
            (Modal::Input(input), Some(first), _, _) => input.field.drawn(first),
            (Modal::Pick(picker), _, Some(first), _) => picker.drawn(first),
            (Modal::Help(help), _, _, Some(scroll)) => help.drawn(scroll),
            _ => {}
        }
        self.frame_map = map;
    }

    /// Where the last frame drew each panel, for the mouse.
    pub fn frame_map(&self) -> &FrameMap {
        &self.frame_map
    }

    /// The highlighted subtask, if it still belongs to the open task.
    pub fn detail_subtask(&self) -> Option<&Task> {
        let open = self.detail.task()?;
        self.detail
            .subtask()
            .and_then(|id| self.task(id))
            .filter(|t| t.parent_id == Some(open))
    }

    /// The parent of the open task, when it is a subtask and the view lists the parent:
    /// where ← goes from the open task, instead of the list.
    pub fn parent_in_view(&self) -> Option<TaskId> {
        let parent = self.open_task()?.parent_id?;
        self.list.shows(parent).then_some(parent)
    }

    /// Opens the selected task from its top, with no subtask highlighted.
    pub(super) fn open_detail(&mut self) {
        let selected = self.selected_task().map(|t| t.id);
        self.detail.open(selected);
    }

    /// Moves to the open task, opening the selected one if there is none.
    pub(super) fn focus_detail(&mut self) {
        if self.detail.task().is_none() {
            self.open_detail();
        }
        if self.detail.task().is_some() {
            self.focus = Focus::Detail;
        }
    }

    pub(super) fn close_detail(&mut self) {
        // The subtask moved in it goes out of sight.
        self.flush_reorders(Instant::now());
        self.detail.open(None);
        if self.focus == Focus::Detail {
            self.focus = Focus::List;
        }
    }

    pub(super) fn highlight_subtask(&mut self, id: Option<TaskId>) {
        self.detail.highlight(id);
    }

    /// Keeps the detail on the selected task. On a section header there is no selected
    /// task, so it stays on the last one rather than reflowing the list at every header;
    /// it closes when that task is gone too.
    pub(super) fn sync_detail(&mut self) {
        let Some(open) = self.detail.task() else {
            return;
        };
        match self.selected_task().map(|t| t.id) {
            Some(id) if id != open => self.detail.open(Some(id)),
            None if self.task(open).is_none() => self.close_detail(),
            _ => {}
        }
    }

    /// Empties the subtask input, which stays open after a subtask was saved, ready for
    /// the next one.
    pub fn added(&mut self) {
        if let Modal::Input(input) = &mut self.modal
            && matches!(input.kind, InputKind::Add { .. })
        {
            input.field.clear();
        }
    }

    /// The add input as its task goes to the server. The New task prompt closes; the
    /// subtask prompt stays open, emptied for the next subtask.
    pub fn take_added(&mut self) -> Option<Input> {
        let input = match &self.modal {
            Modal::Input(input) if matches!(input.kind, InputKind::Add { .. }) => input.clone(),
            _ => return None,
        };
        if matches!(input.kind, InputKind::Add { parent: None, .. }) {
            self.modal = Modal::None;
        } else {
            self.added();
        }
        Some(input)
    }

    /// Brings back the text of a task that could not be added: into the add input if it
    /// is open and empty, or by reopening the prompt if nothing else has been opened and
    /// the user is still at `viewpoint`. Returns whether it did.
    pub fn restore_added(&mut self, added: &Input, viewpoint: &Viewpoint) -> bool {
        let still = self.still_at(viewpoint);
        match &mut self.modal {
            Modal::Input(input)
                if matches!(input.kind, InputKind::Add { .. }) && input.field.text().is_empty() =>
            {
                input.field.set_text(added.field.text());
                true
            }
            Modal::None if still => {
                let mut input = added.clone();
                input.field.set_text(added.field.text());
                self.modal = Modal::Input(input);
                true
            }
            _ => false,
        }
    }

    /// Where the user is now.
    pub fn viewpoint(&self) -> Viewpoint {
        Viewpoint {
            view: self.list.view(),
            focus: self.focus,
            selected: self.list.selected_id(),
            detail: self.detail.task().map(|task| (task, self.detail.subtask())),
        }
    }

    /// Whether the user has stayed there. An empty list has no selection to lose.
    pub fn still_at(&self, viewpoint: &Viewpoint) -> bool {
        let now = self.viewpoint();
        (viewpoint.selected.is_none() || viewpoint.selected == now.selected)
            && (now.view, now.focus, now.detail)
                == (viewpoint.view, viewpoint.focus, viewpoint.detail)
    }

    /// Selects a task just written. A search only lists it once it has run again.
    fn select_written(&mut self, id: TaskId) {
        self.select_task(id);
        self.sync_detail();
        let selected = self.selected_task().is_some_and(|t| t.id == id);
        let unseen = self.search_active() && !selected;
        self.search.select_once_found(unseen.then_some(id));
    }

    /// Shows a task just added: under the open task when the keys are there, otherwise
    /// in the list.
    pub fn select_added(&mut self, id: TaskId) {
        if self.focus == Focus::Detail {
            self.highlight_subtask(Some(id));
        } else {
            self.select_written(id);
        }
    }

    /// The name to show for a project (the inbox is translated).
    pub fn project_name(&self, id: ProjectId) -> Cow<'_, str> {
        self.data.project_name(id)
    }

    /// The name of the project a new task of `input` goes to, shown in the add input; the
    /// inbox when it names none. `None` for the other inputs.
    pub fn add_target_name(&self, input: &Input) -> Option<Cow<'_, str>> {
        match input.kind {
            InputKind::Add { project, .. } => Some(self.project_name(project.or(self.inbox())?)),
            _ => None,
        }
    }

    pub fn inbox(&self) -> Option<ProjectId> {
        self.data.inbox()
    }

    /// Views in sidebar order: the three smart views, the inbox, then projects in the
    /// server's order (most used first).
    pub fn views(&self) -> Vec<View> {
        self.data.views()
    }

    /// Keeps one path per project: the first by name, so the header doesn't jump between
    /// the paths of a project that has several on this machine.
    pub fn set_paths(&mut self, paths: Vec<ProjectPath>) {
        self.data.set_paths(paths);
    }

    /// Where the project of a view is on this machine, for the header.
    pub fn view_path(&self, view: View) -> Option<&str> {
        self.data.view_path(view)
    }

    /// Whether a view is a project that is a git repo, for the header.
    pub fn view_is_git(&self, view: View) -> bool {
        self.data.view_kind(view) == Some(ProjectKind::Git)
    }

    /// Whether a view is the inbox, for its icon.
    pub fn view_is_inbox(&self, view: View) -> bool {
        self.data.view_kind(view) == Some(ProjectKind::Inbox)
    }

    pub fn view_title(&self, view: View) -> String {
        match view {
            View::Today => fl!("tui-view-today"),
            View::Upcoming => fl!("tui-view-upcoming"),
            View::All => fl!("tui-view-all"),
            View::Project(id) => self.project_name(id).into_owned(),
        }
    }

    /// Open tasks a view shows, for the sidebar counts.
    pub fn view_count(&self, view: View) -> usize {
        self.list.view_count(view, &self.data)
    }

    /// Overdue tasks of a project view, as the server counted them for the sidebar.
    pub fn overdue_count(&self, view: View) -> u64 {
        self.data.overdue_count(view)
    }

    pub fn yesterday(&self) -> NaiveDate {
        self.list.yesterday()
    }

    /// Moves to the next way of showing completed tasks, skipping those that would not
    /// change the list. Returns whether it moved to another one.
    pub fn cycle_done(&mut self) -> bool {
        let Some((next, rows)) = self.list.cycle_done(&self.data) else {
            return false;
        };
        if next == CompletedFilter::All {
            self.data.first_older_page();
        }
        self.rows_changed(rows);
        self.set_status(fl!("tui-done-shown", what = next.label()), false);
        true
    }

    /// Whether a view mixes projects (so each task shows its project).
    pub fn is_global(&self) -> bool {
        self.list.is_global()
    }

    /// The list as shown: section headers, then their tasks with subtasks indented
    /// under the parent. A debug build checks that they match the data.
    pub fn rows(&self) -> &[Row] {
        self.list.check_rows(&self.data);
        self.list.rows()
    }

    pub fn selected_task(&self) -> Option<&Task> {
        match self.list.selected_row() {
            Some(Row::Task { id, .. }) => self.task(*id),
            _ => None,
        }
    }

    /// Where the view shown is in `views`: the first one if it is not there.
    fn view_index(&self, views: &[View]) -> usize {
        views
            .iter()
            .position(|v| *v == self.list.view())
            .unwrap_or(0)
    }

    pub(super) fn switch_view(&mut self, step: isize) -> bool {
        let views = self.views();
        let current = self.view_index(&views);
        // `step` modulo the number of views, as a shift forward.
        let len = views.len();
        let shift = step.unsigned_abs() % len;
        let next = (current + if step < 0 { len - shift } else { shift }) % len;
        self.set_view(views[next])
    }

    /// Moves through the views like a list, stopping at both ends.
    pub(super) fn step_view(&mut self, step: isize) -> bool {
        let views = self.views();
        let current = self.view_index(&views);
        let last = views.len().saturating_sub(1);
        let next = current.saturating_add_signed(step).min(last);
        views.get(next).is_some_and(|view| self.set_view(*view))
    }

    /// The project of the view, if it is one that can be deleted.
    pub(super) fn deletable_project(&self) -> Option<ProjectId> {
        match self.list.view() {
            View::Project(id) if Some(id) != self.inbox() => Some(id),
            _ => None,
        }
    }

    /// Forgets a project just deleted, going to the next view, or the previous one if it
    /// was the last. Before the reload, as older completed tasks are loaded for the view.
    pub fn leave_project(&mut self, id: ProjectId) {
        if self.session.home_project() == Some(id) {
            self.session.set_home(None);
        }
        if self.list.view() != View::Project(id) {
            return;
        }
        let views = self.views();
        let at = self.view_index(&views);
        let neighbour = views.get(at + 1).or(views.get(at.saturating_sub(1)));
        self.set_view(neighbour.copied().unwrap_or(View::Today));
    }

    /// Opens a view as every key and click for one does, for `--all` and the views no
    /// single key opens.
    pub fn open_view(&mut self, view: View) {
        self.set_view(view);
    }

    /// Shows a view from its first task. Returns whether it is another view.
    pub(super) fn set_view(&mut self, view: View) -> bool {
        // The task moved in it goes out of sight; `close_detail` saves it now.
        self.close_detail();
        self.search_soon();
        let (changed, rows) = self.list.set_view(view, &self.data);
        self.rows_changed(rows);
        changed
    }

    /// The user moved to another place (see `tui::follow`): its project is opened by
    /// [`Self::open_followed`].
    pub fn follow(&mut self, identity: ProjectIdentity) {
        self.session.follow(identity);
    }

    /// Opens the project of the place followed, if it is one of the projects loaded. It
    /// waits for the data and for whatever is being typed or asked; a place that is no
    /// project leaves the view as it is. The project followed also becomes the home
    /// project: the ▸ marker, `0`, and the project new tasks go to from the global views.
    /// Returns whether there is something to redraw (the view or the home changed), and
    /// what the view change needs.
    pub fn open_followed(&mut self) -> (bool, Option<Effect>) {
        if !self.session.is_ready() || self.modal != Modal::None {
            return (false, None);
        }
        let Some(identity) = self.session.take_followed() else {
            return (false, None);
        };
        let Some(id) = self.data.project_of(&identity) else {
            return (false, None);
        };
        let home_moved = self.session.home_project() != Some(id);
        self.session.set_home(Some(id));
        let changed = self.set_view(View::Project(id));
        (changed || home_moved, self.view_changed(changed))
    }

    /// What a view change needs: older completed tasks are loaded for the view (one
    /// project, or all of them).
    pub(super) fn view_changed(&self, changed: bool) -> Option<Effect> {
        (changed && self.list.done() == CompletedFilter::All).then_some(Effect::Reload)
    }

    pub(super) fn toggle_section(&mut self, key: SectionKey) {
        let rows = self.list.toggle_section(key, &self.data);
        self.rows_changed(rows);
    }

    /// Project for a new task: the current project in a project view, else the home
    /// project (the starting directory's, or under `--follow` the one followed last)
    /// whatever row is selected; `None` means the inbox.
    pub(super) fn target_project(&self) -> Option<ProjectId> {
        match self.list.view() {
            View::Project(id) => Some(id),
            _ => self.session.home_project(),
        }
    }

    /// Whether the key must wait for the writes before it, see
    /// [`super::worker::InputQueue`]. Only the keys that end an input or a popup can write there,
    /// and a search is only read. A key that does nothing never waits.
    pub fn key_may_write(&self, key: KeyEvent) -> bool {
        match &self.modal {
            Modal::None => keymap::action(key).is_some_and(Action::may_write),
            Modal::Help(_) => false,
            Modal::Input(input) => input.may_write(key),
            Modal::Pick(_) => key.code == KeyCode::Enter,
            Modal::Confirm(_) => confirm::is_yes(key),
        }
    }

    /// Whether the key ends the session as things are now.
    pub fn key_quits(&self, key: KeyEvent) -> bool {
        is_interrupt(key)
            || (self.modal == Modal::None && keymap::action(key) == Some(Action::Quit))
    }

    /// Asks `question` (see [`super::delete_question`]); a yes sends its effect.
    pub fn ask(&mut self, question: Confirm<Effect>) {
        self.modal = Modal::Confirm(question);
    }

    /// The text dragged over in the detail, while it shows `task`. It means nothing at
    /// another width than its own, which only drawing knows.
    pub fn detail_selection(&self, task: TaskId) -> Option<&Selection> {
        self.detail.selection_of(task)
    }

    /// Text waiting to be put on the clipboard.
    pub fn take_clipboard(&mut self) -> Option<String> {
        self.detail.take_clipboard()
    }

    /// Asks for the next page of older completed tasks, unless one is on its way. Returns
    /// whether it did.
    pub(super) fn ask_older_page(&mut self) -> bool {
        self.data.ask_older_page()
    }

    /// A reload ended, well or not: the next key near the end may ask for a page.
    pub fn older_page_ended(&mut self) {
        self.data.older_page_ended();
    }

    /// Whether the selection is close enough to the end of the list to load the next
    /// page of completed tasks, if there is one.
    pub(super) fn near_the_end(&self) -> bool {
        !self.search_active() && self.list.near_the_end(&self.data)
    }

    /// What `b` does: shows or hides the sidebar's column, or, too narrow for it, shows
    /// the sidebar over the whole width or goes back from it to the list.
    pub(super) fn toggle_sidebar(&mut self) {
        if !self.chrome.sidebar_fits() {
            self.focus = match self.focus {
                Focus::Sidebar => Focus::List,
                _ => Focus::Sidebar,
            };
            return;
        }
        let shown = !self.chrome.sidebar();
        self.chrome.set_sidebar(shown);
        if !shown && self.focus == Focus::Sidebar {
            self.focus = Focus::List;
        }
    }
}
