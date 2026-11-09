//! TUI state and key handling. No terminal or network here: keys turn into state
//! changes and [`Effect`]s, which the worker carries out against the server.
//!
//! [`App`] is a composition of slices, one per child module, each owning its fields and
//! the invariants between them: [`Data`] (what the server sent), [`ListView`] (what the
//! list shows, and its rows), [`SearchState`], `Reorders` (the `J`/`K` moves not saved
//! yet), `Detail` (the open task), `Changes` (what other clients changed), [`Chrome`]
//! (theme, server, sidebar, footer message, clocks) and [`Session`]. Every field is private;
//! the view, the worker and the tests read a slice through its getter (`app.list().view()`)
//! and change state only through `App`'s methods, as the slices' setters are `pub(super)`.
//!
//! The rows of the list are kept, not built at every key. A change to what they are built
//! from returns a `#[must_use]` token: a `RowsStale` from [`Data`], which only
//! `App::data_changed` takes, rebuilding them; a `RowsChanged` from [`ListView`], which only
//! `App::rows_changed` takes, keeping the open task on the selection. A debug build checks
//! the rows against a fresh build whenever the view or a test reads them ([`App::rows`]).

use std::borrow::Cow;
use std::time::{Duration, Instant};

use chrono::NaiveDate;
use nudo_core::api::Anchor;
use nudo_core::model::{
    MAX_PROJECT_NAME_CHARS, MAX_TITLE_CHARS, ProjectKind, ProjectPath, ProjectSummary, Task,
    TaskCount,
};
use nudo_core::project::ProjectIdentity;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Position;
use uuid::Uuid;

use super::at_date::split_due;
use super::components::Outcome;
use super::components::confirm::{self, Confirm};
use super::components::help::Help;
use super::components::picker::{Picker, Purpose};
use super::components::text_input::{Count, TextInput};
use super::delete_question;
use super::effect::{Effect, Search};
use super::frame_map::{FrameMap, Nav, Scroll};
use super::keymap::{self, Action};
use super::live::{ChangeKind, TaskChange};
use super::select::{DetailText, Point, Selection};
use super::theme::Theme;
use super::undo::Undo;

mod changes;
mod chrome;
mod data;
mod detail;
mod list;
mod reorders;
mod search;
mod session;
/// Stand-ins for the state set outside key handling, for the tests to reach it.
#[cfg(test)]
mod testing;

use changes::Changes;
pub use chrome::{Chrome, Live, Status};
pub use data::Data;
use data::RowsStale;
use detail::Detail;
pub use list::{ListView, Row, SectionKey};
use list::{RowId, RowsChanged};
#[cfg(test)]
pub use reorders::REORDER_DEBOUNCE;
use reorders::Reorders;
#[cfg(test)]
pub use search::SEARCH_DEBOUNCE;
pub use search::SearchState;
pub use session::{LoadState, Session};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    /// Overdue and due today, every project.
    Today,
    /// Due after today, every project, grouped by date.
    Upcoming,
    /// Every project.
    All,
    Project(Uuid),
}

/// `c` steps through them in declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletedFilter {
    /// Today's (at the end of the Today section) and yesterday's (in their own section).
    Recent,
    /// Also the older ones, in a Completed section loaded a page at a time.
    All,
    Hidden,
    /// Only today's.
    Today,
}

impl CompletedFilter {
    pub(super) fn next(self) -> Self {
        match self {
            CompletedFilter::Recent => CompletedFilter::All,
            CompletedFilter::All => CompletedFilter::Hidden,
            CompletedFilter::Hidden => CompletedFilter::Today,
            CompletedFilter::Today => CompletedFilter::Recent,
        }
    }

    pub fn label(self) -> String {
        match self {
            CompletedFilter::Recent => fl!("tui-done-recent"),
            CompletedFilter::All => fl!("tui-done-all"),
            CompletedFilter::Hidden => fl!("tui-done-none"),
            CompletedFilter::Today => fl!("tui-done-today"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputKind {
    Add {
        project: Option<Uuid>,
        parent: Option<Uuid>,
        due_today: bool,
    },
    Title(Uuid),
    Due(Uuid),
    /// The notes of a task: the only input that spans several lines.
    Notes(Uuid),
    /// The name of a project.
    ProjectName(Uuid),
    Search,
}

/// An input open in the footer: what it is for, and its text.
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub kind: InputKind,
    pub field: TextInput,
}

impl Input {
    /// A task title (add or title edit) has `MAX_TITLE_CHARS`, a project name
    /// `MAX_PROJECT_NAME_CHARS`; the add input leaves a trailing `@date` out of its count.
    /// Only the notes span several lines.
    fn new(kind: InputKind, text: &str) -> Self {
        let field = TextInput::new(text);
        let field = match kind {
            InputKind::Add { .. } => field.limited(MAX_TITLE_CHARS, Count::BeforeAtDate),
            InputKind::Title(_) => field.limited(MAX_TITLE_CHARS, Count::All),
            InputKind::ProjectName(_) => field.limited(MAX_PROJECT_NAME_CHARS, Count::All),
            InputKind::Notes(_) => field.multiline(),
            InputKind::Due(_) | InputKind::Search => field,
        };
        Input { kind, field }
    }

    /// The prompt and, for some inputs, an explanation that goes in parentheses after it.
    pub fn prompt(&self) -> (String, Option<String>) {
        match self.kind {
            InputKind::Add {
                parent: Some(_), ..
            } => (
                fl!("tui-prompt-add-subtask"),
                Some(fl!("tui-prompt-add-subtask-hint")),
            ),
            InputKind::Add { .. } => (fl!("tui-prompt-add"), Some(fl!("tui-prompt-add-hint"))),
            InputKind::Title(_) => (fl!("tui-prompt-title"), None),
            InputKind::Due(_) => (fl!("tui-prompt-due"), Some(fl!("tui-prompt-due-hint"))),
            InputKind::Notes(_) => (fl!("tui-prompt-notes"), Some(fl!("tui-prompt-notes-hint"))),
            InputKind::ProjectName(_) => (fl!("tui-prompt-project-name"), None),
            InputKind::Search => (fl!("tui-prompt-search"), None),
        }
    }

    /// Whether Enter only closes the input: an empty add, title or project name sends nothing.
    fn enter_is_noop(&self) -> bool {
        matches!(
            self.kind,
            InputKind::Add { .. } | InputKind::Title(_) | InputKind::ProjectName(_)
        ) && self.field.text().trim().is_empty()
    }

    /// Whether `key` may write: an Enter that sends something. A search is only read, and
    /// a new line in the notes is typing.
    fn may_write(&self, key: KeyEvent) -> bool {
        key.code == KeyCode::Enter
            && self.kind != InputKind::Search
            && !self.field.is_new_line(key)
            && !self.enter_is_noop()
    }
}

/// What is open over the panels and takes the keys first: at most one prompt, question or
/// popup at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum Modal {
    /// Nothing: the keys go to the panels.
    None,
    Input(Input),
    /// A yes/no question, such as one of [`delete_question`]'s, and the effect a yes sends.
    Confirm(Confirm<Effect>),
    /// The keys, scrolled while they do not fit.
    Help(Help),
    /// Choosing a project by typing part of its name.
    Pick(Picker),
}

/// `ctrl+c`, which ends the session whatever is open.
pub fn is_interrupt(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}

/// Where the user is, to tell afterwards whether they moved on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewpoint {
    view: View,
    focus: Focus,
    /// `None` only when the list has no rows.
    selected: Option<RowId>,
    /// The open task and its highlighted subtask.
    detail: Option<(Uuid, Option<Uuid>)>,
}

/// The panel the keys act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    List,
    Detail,
}

/// What `space` and the other keys for a task act on right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Nothing,
    Section { collapsed: bool },
    Task { completed: bool },
}

/// What the footer hints depend on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "four independent facts the footer hints depend on, not a state machine"
)]
pub struct HintContext {
    pub focus: Focus,
    pub target: Target,
    /// A search is narrowing the list.
    pub filtered: bool,
    pub task_open: bool,
    /// The view is a project that can be deleted.
    pub project_deletable: bool,
    /// The open task is a subtask whose parent the view lists.
    pub to_parent: bool,
}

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
    pub fn new(home_project: Option<Uuid>, today: NaiveDate, server_label: String) -> Self {
        App {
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
    fn open_task_deleted(&mut self, stale: RowsStale, parent: Option<Uuid>, was_selected: bool) {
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
    fn is_gone(&self, id: Uuid) -> bool {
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
    pub fn set_home(&mut self, id: Uuid) {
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

    /// Remembers a change for `u`, forgetting the oldest beyond [`super::undo::LIMIT`].
    pub fn push_undo(&mut self, entry: Undo) {
        self.session.push_undo(entry);
    }

    /// Puts back an entry that failed to revert, under the newer ones, `depth` entries
    /// from the bottom (less if older ones were forgotten meanwhile).
    pub fn restore_undo(&mut self, entry: Undo, depth: usize) {
        self.session.restore_undo(entry, depth);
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

    /// Keeps a change announced by the server until the reload of generation `shown_by`,
    /// the first sure to show its effect, or a later one has landed.
    pub fn queue_change(&mut self, change: TaskChange, shown_by: u64) {
        self.changes.queue(change, shown_by);
    }

    /// Once the reload of `generation` has landed: makes the rows of tasks changed
    /// elsewhere stand out, and tells in the footer about the changes the list does not
    /// show. Only the changes that reload shows; the others wait for a later one. The live
    /// stream leaves out what this TUI wrote itself.
    pub fn apply_changes(&mut self, generation: u64, now: Instant) {
        let shown = self.changes.take_shown(generation);
        // A footer message with an error in it is not worth replacing.
        let footer = !self.chrome.status().is_some_and(|s| s.error);
        // The counts go on only while the footer still shows them.
        self.changes
            .count_on_if_shown(self.chrome.status().map(|s| s.since));
        let mut counted = false;
        for change in shown {
            if change.kind != ChangeKind::Deleted && self.list.shows(change.id) {
                self.changes.highlight(change.id, now);
            } else if footer {
                self.changes.count(&change);
                counted = true;
            }
        }
        if counted {
            let text = self
                .changes
                .counts_text(|id| self.data.project_name(id).into_owned());
            self.set_status(text, false);
            self.changes
                .counts_shown(self.chrome.status().map(|s| s.since));
        }
    }

    pub fn is_highlighted(&self, id: Uuid) -> bool {
        self.changes.is_highlighted(id)
    }

    /// Time left until the next highlight fades, so that the screen is repainted then.
    pub fn next_expiry(&self, now: Instant) -> Option<Duration> {
        self.changes.next_expiry(now)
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

    /// Whether something is being searched for. Spaces search for nothing.
    pub fn search_active(&self) -> bool {
        self.search.active()
    }

    /// Sets what is searched for. An empty search clears at once, with no request; any
    /// other goes to the server when typing stops, and the list stays until it answers.
    fn set_filter(&mut self, filter: String) {
        if !self.search.set_filter(filter, Instant::now()) {
            let stale = self.data.clear_search();
            self.data_changed(stale);
        }
    }

    /// The search box changed.
    fn search_typed(&mut self, filter: String) {
        self.set_filter(filter);
        if !self.search_active() {
            self.list.select_first_task();
        }
    }

    /// Runs the active search again, as soon as the wait for typing to stop allows.
    fn search_soon(&mut self) {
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
                if let Some(id) = shown {
                    self.select_written(id);
                } else if !same {
                    self.list.select_first_task();
                    self.sync_detail();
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

    /// The open task, when a search shows and its subtasks have not come: a result need
    /// not be loaded, and neither need its subtasks.
    pub fn subtasks_wanted(&self) -> Option<Uuid> {
        self.data.results()?;
        let id = self.open_task()?.id;
        (!self.data.subtasks_fresh(id)).then_some(id)
    }

    /// Takes in the subtasks of a task opened from the results.
    pub fn subtasks_ended(&mut self, id: Uuid, result: crate::error::Result<Vec<Task>>) {
        if self.data.results().is_none() {
            return;
        }
        match result {
            Ok(subtasks) => {
                self.data.subtasks_came(id, Some(subtasks));
                self.reorders.reapply_to_found(&mut self.data);
            }
            Err(e) => {
                // Asked once per reload, whatever the answer.
                self.data.subtasks_came(id, None);
                self.set_status(e.localized(), true);
            }
        }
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
    pub fn select_task(&mut self, id: Uuid) {
        self.list.select_task(id);
    }

    /// Whether the list shows a selected row.
    pub fn has_selection(&self) -> bool {
        self.list.has_selection()
    }

    /// A loaded task, or else one a search found.
    pub fn task(&self, id: Uuid) -> Option<&Task> {
        self.data.task(id)
    }

    /// Subtasks of a task, done or not, in the order the detail lists them: the open
    /// ones first, then the completed ones, the most recent first.
    pub fn subtasks(&self, id: Uuid) -> Vec<&Task> {
        self.data.subtasks(id)
    }

    /// The task shown in the detail panel.
    pub fn open_task(&self) -> Option<&Task> {
        self.task(self.detail.task()?)
    }

    pub fn detail_open(&self) -> bool {
        self.open_task().is_some()
    }

    /// First visible line of the open task.
    pub fn detail_scroll(&self) -> Option<usize> {
        self.detail.scroll()
    }

    /// Scrolls the open task to `line`; the next frame caps it at the last screenful.
    fn set_detail_scroll(&mut self, line: usize) {
        self.detail.set_scroll(line);
    }

    /// How far the list and the sidebar are scrolled, as the last frame left them.
    pub fn scroll(&self) -> Scroll {
        self.scroll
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

    /// Where the last frame drew each panel.
    #[cfg(test)]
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
    pub fn parent_in_view(&self) -> Option<Uuid> {
        let parent = self.open_task()?.parent_id?;
        self.list.shows(parent).then_some(parent)
    }

    /// The state of the keys, for the footer to offer only those that do something.
    pub fn hint_context(&self) -> HintContext {
        let task = |t: &Task| Target::Task {
            completed: t.is_completed(),
        };
        let target = if self.focus == Focus::Detail {
            self.detail_subtask()
                .or(self.open_task())
                .map_or(Target::Nothing, task)
        } else {
            match self.list.selected_row() {
                Some(Row::Section { collapsed, .. }) => Target::Section {
                    collapsed: *collapsed,
                },
                _ => self.selected_task().map_or(Target::Nothing, task),
            }
        };
        HintContext {
            focus: self.focus,
            target,
            filtered: self.search_active(),
            task_open: self.detail_open(),
            project_deletable: self.deletable_project().is_some(),
            to_parent: self.parent_in_view().is_some(),
        }
    }

    /// Opens the selected task from its top, with no subtask highlighted.
    fn open_detail(&mut self) {
        let selected = self.selected_task().map(|t| t.id);
        self.detail.open(selected);
    }

    /// Moves to the open task, opening the selected one if there is none.
    fn focus_detail(&mut self) {
        if self.detail.task().is_none() {
            self.open_detail();
        }
        if self.detail.task().is_some() {
            self.focus = Focus::Detail;
        }
    }

    fn close_detail(&mut self) {
        // The subtask moved in it goes out of sight.
        self.flush_reorders(Instant::now());
        self.detail.open(None);
        if self.focus == Focus::Detail {
            self.focus = Focus::List;
        }
    }

    fn highlight_subtask(&mut self, id: Option<Uuid>) {
        self.detail.highlight(id);
    }

    /// Keeps the detail on the selected task. On a section header there is no selected
    /// task, so it stays on the last one rather than reflowing the list at every header;
    /// it closes when that task is gone too.
    fn sync_detail(&mut self) {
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
    fn select_written(&mut self, id: Uuid) {
        self.select_task(id);
        self.sync_detail();
        let selected = self.selected_task().is_some_and(|t| t.id == id);
        let unseen = self.search_active() && !selected;
        self.search.select_once_found(unseen.then_some(id));
    }

    /// Shows a task just added: under the open task when the keys are there, otherwise
    /// in the list.
    pub fn select_added(&mut self, id: Uuid) {
        if self.focus == Focus::Detail {
            self.highlight_subtask(Some(id));
        } else {
            self.select_written(id);
        }
    }

    /// The name to show for a project (the inbox is translated).
    pub fn project_name(&self, id: Uuid) -> Cow<'_, str> {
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

    pub fn inbox(&self) -> Option<Uuid> {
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

    fn switch_view(&mut self, step: isize) -> bool {
        let views = self.views();
        let current = views
            .iter()
            .position(|v| *v == self.list.view())
            .unwrap_or(0) as isize;
        let next = (current + step).rem_euclid(views.len() as isize) as usize;
        self.set_view(views[next])
    }

    /// Moves through the views like a list, stopping at both ends.
    fn step_view(&mut self, step: isize) -> bool {
        let views = self.views();
        let current = views
            .iter()
            .position(|v| *v == self.list.view())
            .unwrap_or(0) as isize;
        let last = views.len() as isize - 1;
        let next = (current + step).clamp(0, last.max(0)) as usize;
        views.get(next).is_some_and(|view| self.set_view(*view))
    }

    /// The project of the view, if it is one that can be deleted.
    fn deletable_project(&self) -> Option<Uuid> {
        match self.list.view() {
            View::Project(id) if Some(id) != self.inbox() => Some(id),
            _ => None,
        }
    }

    /// Opens the input to rename the project of the view, or says why it can't be.
    fn rename_project_key(&mut self) {
        match self.deletable_project() {
            Some(id) => {
                let name = self.project_name(id).into_owned();
                self.modal = Modal::Input(Input::new(InputKind::ProjectName(id), &name));
            }
            None if matches!(self.list.view(), View::Project(_)) => {
                self.set_status(fl!("tui-error-inbox-rename"), true);
            }
            None => {}
        }
    }

    /// Asks to delete the project of the view, or says why it can't be.
    fn delete_project_key(&mut self) -> Option<Effect> {
        let project = self.deletable_project();
        if project.is_none() && matches!(self.list.view(), View::Project(_)) {
            self.set_status(fl!("tui-error-inbox-delete"), true);
        }
        project.map(|id| Effect::AskDeleteProject {
            id,
            name: self.project_name(id).into_owned(),
        })
    }

    /// Forgets a project just deleted, going to the next view, or the previous one if it
    /// was the last. Before the reload, as older completed tasks are loaded for the view.
    pub fn leave_project(&mut self, id: Uuid) {
        if self.session.home_project() == Some(id) {
            self.session.set_home(None);
        }
        if self.list.view() != View::Project(id) {
            return;
        }
        let views = self.views();
        let at = views
            .iter()
            .position(|v| *v == self.list.view())
            .unwrap_or(0);
        let neighbour = views.get(at + 1).or(views.get(at.saturating_sub(1)));
        self.set_view(neighbour.copied().unwrap_or(View::Today));
    }

    /// Opens a view as every key and click for one does, for `--all` and the views no
    /// single key opens.
    pub fn open_view(&mut self, view: View) {
        self.set_view(view);
    }

    /// Shows a view from its first task. Returns whether it is another view.
    fn set_view(&mut self, view: View) -> bool {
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
    fn view_changed(&self, changed: bool) -> Option<Effect> {
        (changed && self.list.done() == CompletedFilter::All).then_some(Effect::Reload)
    }

    fn toggle_section(&mut self, key: SectionKey) {
        let rows = self.list.toggle_section(key, &self.data);
        self.rows_changed(rows);
    }

    /// Project for a new task: the current project in a project view, else the home
    /// project (the starting directory's, or under `--follow` the one followed last)
    /// whatever row is selected; `None` means the inbox.
    fn target_project(&self) -> Option<Uuid> {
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

    pub fn handle_key(&mut self, key: KeyEvent) -> Option<Effect> {
        self.detail.set_selection(None);
        let effect = self.dispatch_key(key);
        self.sync_detail();
        effect
    }

    fn dispatch_key(&mut self, key: KeyEvent) -> Option<Effect> {
        if is_interrupt(key) {
            self.session.quit();
            return None;
        }
        match &mut self.modal {
            Modal::None => self.normal_key(key),
            Modal::Help(help) => {
                if help.handle_key(key) != Outcome::Consumed {
                    self.modal = Modal::None;
                }
                None
            }
            Modal::Confirm(confirm) => match confirm.handle_key(key) {
                Outcome::Submit(effect) => {
                    self.modal = Modal::None;
                    Some(effect)
                }
                Outcome::Cancel => {
                    self.modal = Modal::None;
                    None
                }
                Outcome::Consumed | Outcome::Ignored => None,
            },
            Modal::Input(_) => self.input_key(key),
            Modal::Pick(_) => self.pick_key(key),
        }
    }

    /// Asks `question` (see [`delete_question`]); a yes sends its effect.
    pub fn ask(&mut self, question: Confirm<Effect>) {
        self.modal = Modal::Confirm(question);
    }

    /// Opens the popup that chooses where a task goes, with the projects in sidebar
    /// order, or says why it cannot move.
    fn start_move(&mut self, task: Task) {
        if task.parent_id.is_some() {
            self.set_status(fl!("tui-error-subtask-move"), true);
            return;
        }
        let targets = self.picker_targets(|id| id != task.project_id);
        if targets.is_empty() {
            self.set_status(fl!("tui-error-no-other-project"), true);
            return;
        }
        let purpose = Purpose::Move {
            id: task.id,
            title: task.title,
        };
        self.modal = Modal::Pick(Picker::new(purpose, targets));
    }

    /// Opens the popup that jumps to a project: all of them, inbox first.
    fn start_goto(&mut self) {
        let targets = self.picker_targets(|_| true);
        self.modal = Modal::Pick(Picker::new(Purpose::Goto, targets));
    }

    /// The projects that `keep` keeps, in sidebar order, with the names to show in the
    /// picker.
    fn picker_targets(&self, keep: impl Fn(Uuid) -> bool) -> Vec<(Uuid, String)> {
        self.views()
            .into_iter()
            .filter_map(|view| match view {
                View::Project(id) if keep(id) => Some((id, self.project_name(id).into_owned())),
                _ => None,
            })
            .collect()
    }

    /// Hands the key to the picker, then moves the task to the project chosen or opens
    /// it, as the picker is for.
    fn pick_key(&mut self, key: KeyEvent) -> Option<Effect> {
        let Modal::Pick(picker) = &mut self.modal else {
            return None;
        };
        match picker.handle_key(key) {
            Outcome::Submit(target) => {
                let purpose = picker.purpose().clone();
                self.modal = Modal::None;
                match purpose {
                    Purpose::Move { id, .. } => Some(Effect::move_to(self, id, target)),
                    Purpose::Goto => {
                        let changed = self.set_view(View::Project(target));
                        self.view_changed(changed)
                    }
                }
            }
            Outcome::Cancel => {
                self.modal = Modal::None;
                None
            }
            Outcome::Consumed | Outcome::Ignored => None,
        }
    }

    /// A click or the wheel, against the panels of the last frame. Only with nothing
    /// open over the panels. `now` is when the event arrived, to tell a double click.
    pub fn handle_mouse(&mut self, event: MouseEvent, now: Instant) -> Option<Effect> {
        if self.modal != Modal::None {
            return None;
        }
        let effect = self.dispatch_mouse(event, now);
        self.sync_detail();
        effect
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one body for every click, drag and wheel on every panel; per-panel update handlers in #415"
    )]
    fn dispatch_mouse(&mut self, event: MouseEvent, now: Instant) -> Option<Effect> {
        let at = Position::new(event.column, event.row);
        let map = self.frame_map.clone();
        let in_sidebar = map.sidebar.as_ref().is_some_and(|s| s.area.contains(at));
        let in_list = map.list.as_ref().is_some_and(|l| l.area.contains(at));
        let in_detail = map.detail.is_some_and(|d| d.contains(at));
        match event.kind {
            MouseEventKind::ScrollDown | MouseEventKind::ScrollUp => {
                let down = event.kind == MouseEventKind::ScrollDown;
                if in_sidebar {
                    // It scrolls, leaving the view as it is.
                    let offset = self.scroll.sidebar;
                    self.scroll.sidebar = if down {
                        offset + 1
                    } else {
                        offset.saturating_sub(1)
                    };
                    return None;
                }
                // The arrow keys of the panel under the pointer, which keeps the focus.
                let panel = if in_list {
                    Focus::List
                } else if in_detail {
                    Focus::Detail
                } else {
                    return None;
                };
                let code = if down { KeyCode::Down } else { KeyCode::Up };
                let focus = std::mem::replace(&mut self.focus, panel);
                let effect = self.dispatch_key(KeyEvent::from(code));
                if self.focus == panel {
                    self.focus = focus;
                }
                effect
            }
            MouseEventKind::Down(MouseButton::Left) => {
                self.detail.set_selection(None);
                // Only a click on a row of the list keeps it, below.
                let last_click = self.list.take_click();
                self.chrome.clear_status();
                self.search.select_once_found(None);
                if let Some((_, nav)) = map.nav.filter(|(area, _)| area.contains(at)) {
                    match nav {
                        Nav::Sidebar => self.toggle_sidebar(),
                        Nav::List => self.focus = Focus::List,
                    }
                    return None;
                }
                if let Some(sidebar) = map.sidebar.filter(|_| in_sidebar) {
                    self.focus = Focus::Sidebar;
                    let view = sidebar.line_at(at)?;
                    // Over the whole width, choosing a view goes back to its tasks; the
                    // current one too, so that a click always leads out.
                    if !self.chrome.sidebar_fits() {
                        self.focus = Focus::List;
                    }
                    if view == self.list.view() {
                        return None;
                    }
                    let changed = self.set_view(view);
                    return self.view_changed(changed);
                }
                if let Some(list) = map.list.filter(|_| in_list) {
                    self.focus = Focus::List;
                    let i = list.line_at(at).filter(|i| *i < self.list.rows().len())?;
                    self.list.select_row(i);
                    let double = self.list.is_double(i, now, last_click);
                    match self.list.rows()[i] {
                        // A double click on a header folds or unfolds its section, as
                        // `space` does; a third click starts over.
                        Row::Section { key, .. } => {
                            if double {
                                self.toggle_section(key);
                                return None;
                            }
                        }
                        Row::Task { .. } => {
                            if map.beside {
                                self.open_detail();
                            } else if double {
                                // Without room for both, the detail takes the list's
                                // place, so one click only selects and a double click
                                // opens. A third click starts over.
                                self.focus_detail();
                                return None;
                            }
                        }
                    }
                    self.list.clicked(i, now);
                    return None;
                }
                if in_detail && self.detail.task().is_some() {
                    self.focus = Focus::Detail;
                    // Where a drag would start selecting text.
                    if let Some((text, point)) = map
                        .detail_text
                        .as_ref()
                        .filter(|text| text.inner.contains(at))
                        .and_then(|text| Some((text, self.detail_point(text, at)?)))
                    {
                        self.detail.set_selection(Some(Selection {
                            task: text.task,
                            width: text.inner.width,
                            anchor: point,
                            head: point,
                            dragged: false,
                            held: true,
                        }));
                    }
                }
                None
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                let text = map.detail_text.as_ref()?;
                let selection = self
                    .detail
                    .selection()
                    .filter(|s| s.held && s.task == text.task)?;
                let head = self.detail_point(text, at)?;
                self.detail.set_selection(Some(Selection {
                    head,
                    dragged: true,
                    ..selection
                }));
                None
            }
            MouseEventKind::Up(MouseButton::Left) => {
                let selection = self.detail.selection().filter(|s| s.held);
                self.detail.set_selection(None);
                let selection = selection?;
                let text = map
                    .detail_text
                    .as_ref()
                    .filter(|t| t.task == selection.task)?;
                if !selection.dragged {
                    return None;
                }
                let (start, end) = selection.range();
                let copied = text.copy(start, end);
                if copied.is_empty() {
                    return None;
                }
                self.detail.set_selection(Some(Selection {
                    held: false,
                    ..selection
                }));
                self.detail.copy(copied);
                self.set_status(fl!("tui-copied"), false);
                None
            }
            _ => None,
        }
    }

    /// The cell of the detail's text under the pointer. Past the top or the bottom of
    /// the detail it scrolls a row that way, and stands for the start or the end of the
    /// row that comes into view, so that dragging out of the detail keeps selecting.
    fn detail_point(&mut self, text: &DetailText, at: Position) -> Option<Point> {
        let mut scroll = self.detail_scroll()?;
        let inner = text.inner;
        if inner.is_empty() {
            return None;
        }
        let bottom = inner.bottom() - 1;
        let (y, col) = if at.y < inner.y {
            scroll = scroll.saturating_sub(1);
            (inner.y, 0)
        } else if at.y > bottom {
            scroll = (scroll + 1).min(text.last);
            (bottom, usize::MAX)
        } else {
            let x = at.x.clamp(inner.x, inner.right() - 1);
            (at.y, usize::from(x - inner.x))
        };
        self.set_detail_scroll(scroll);
        let row = (scroll + usize::from(y - inner.y)).min(text.rows.len().saturating_sub(1));
        Some(Point { row, col })
    }

    /// The text dragged over in the detail, while it shows `task`. It means nothing at
    /// another width than its own, which only drawing knows.
    pub fn detail_selection(&self, task: Uuid) -> Option<&Selection> {
        self.detail.selection_of(task)
    }

    /// Text waiting to be put on the clipboard.
    pub fn take_clipboard(&mut self) -> Option<String> {
        self.detail.take_clipboard()
    }

    /// Pasted text only means something in an input.
    pub fn handle_paste(&mut self, text: &str) {
        let Modal::Input(input) = &mut self.modal else {
            return;
        };
        let before = input.field.text().to_string();
        input.field.paste(text);
        if input.kind == InputKind::Search && input.field.text() != before {
            let filter = input.field.text().to_string();
            self.search_typed(filter);
        }
    }

    /// Hands the key to the input. The input is taken out of `modal` meanwhile, and put
    /// back while it stays open.
    fn input_key(&mut self, key: KeyEvent) -> Option<Effect> {
        let Modal::Input(mut input) = std::mem::replace(&mut self.modal, Modal::None) else {
            return None;
        };
        // While searching, the arrows (and a mouse wheel) move through the results.
        if input.kind == InputKind::Search
            && let Some(delta) = search_step(key.code)
        {
            self.list.move_selection(delta);
            self.modal = Modal::Input(input);
            return None;
        }
        let before = input.field.text().to_string();
        match input.field.handle_key(key) {
            Outcome::Cancel => {
                if input.kind == InputKind::Search {
                    self.set_filter(String::new());
                }
                None
            }
            Outcome::Submit(text) => self.submit_input(input, text),
            Outcome::Consumed | Outcome::Ignored => {
                if input.kind == InputKind::Search && input.field.text() != before {
                    self.search_typed(input.field.text().to_string());
                }
                self.modal = Modal::Input(input);
                None
            }
        }
    }

    /// What Enter does with the text of `input`, trimmed. The add input stays open, and
    /// the others close.
    fn submit_input(&mut self, input: Input, text: String) -> Option<Effect> {
        match input.kind {
            InputKind::Search => None,
            InputKind::Add { .. } | InputKind::Title(_) | InputKind::ProjectName(_)
                if text.is_empty() =>
            {
                None
            }
            InputKind::Add {
                project,
                parent,
                due_today,
            } => {
                // Kept open here: it closes (or, for a subtask, empties) once the
                // effect goes out (`take_added`), and a failure brings the text
                // back (`restore_added`).
                let effect = match split_due(&text, self.list.today()) {
                    Ok((title, _)) if title.is_empty() => {
                        self.set_status(fl!("tui-error-title-empty"), true);
                        None
                    }
                    // A date typed after `@` wins over the view's today.
                    Ok((title, due)) => Some(Effect::Add {
                        project: project.or(self.inbox()),
                        parent,
                        title,
                        due: due.or(due_today.then_some(self.list.today())),
                    }),
                    Err(e) => {
                        self.set_status(crate::error::Error::from(e).localized(), true);
                        None
                    }
                };
                self.modal = Modal::Input(input);
                effect
            }
            InputKind::Title(id) => Some(Effect::SetTitle(id, text)),
            // Empty clears the date.
            InputKind::Due(id) if text.is_empty() => Some(Effect::set_due(self, id, None)),
            InputKind::Due(id) => match nudo_core::due::parse_due(&text, self.list.today()) {
                Ok(due) => Some(Effect::set_due(self, id, Some(due))),
                Err(e) => {
                    self.set_status(crate::error::Error::from(e).localized(), true);
                    None
                }
            },
            InputKind::Notes(id) => match self.task(id) {
                None => {
                    self.set_status(fl!("tui-error-task-not-found"), true);
                    None
                }
                Some(task) if task.notes_md == text => None,
                Some(_) => Some(Effect::SetNotes(id, text)),
            },
            InputKind::ProjectName(id) => Some(Effect::RenameProject(id, text)),
        }
    }

    fn normal_key(&mut self, key: KeyEvent) -> Option<Effect> {
        let action = keymap::action(key);
        match self.normal_key_effect(action) {
            None if action.is_some_and(Action::moves) => self.load_more_near_the_end(),
            effect => effect,
        }
    }

    /// Asks for the next page of completed tasks when the selection gets close to the
    /// end of the list and the server has more.
    fn load_more_near_the_end(&mut self) -> Option<Effect> {
        (self.near_the_end() && self.data.ask_older_page()).then_some(Effect::Reload)
    }

    /// A reload ended, well or not: the next key near the end may ask for a page.
    pub fn older_page_ended(&mut self) {
        self.data.older_page_ended();
    }

    /// Whether the selection is close enough to the end of the list to load the next
    /// page of completed tasks, if there is one.
    fn near_the_end(&self) -> bool {
        !self.search_active() && self.list.near_the_end(&self.data)
    }

    fn normal_key_effect(&mut self, action: Option<Action>) -> Option<Effect> {
        self.chrome.clear_status();
        self.search.select_once_found(None);
        let action = action?;
        // Rows are cached: a mouse wheel sends keys by the hundred.
        let row = self.list.selected_row().cloned();
        let task = match &row {
            Some(Row::Task { id, .. }) => self.task(*id).cloned(),
            _ => None,
        };

        match self.focus {
            Focus::Sidebar => self.sidebar_key(action, row, task),
            Focus::Detail => match self.open_task().cloned() {
                Some(open) => self.open_task_key(action, open),
                None => self.list_key(action, row, task),
            },
            Focus::List => self.list_key(action, row, task),
        }
    }

    /// A key in the sidebar: the arrows go through the views, and edit and delete act on
    /// the project. Other keys for a task do nothing, as the selected one is not what the user
    /// is looking at here.
    fn sidebar_key(
        &mut self,
        action: Action,
        row: Option<Row>,
        task: Option<Task>,
    ) -> Option<Effect> {
        match action {
            Action::MoveDown | Action::MoveUp => {
                let step = if action == Action::MoveDown { 1 } else { -1 };
                let changed = self.step_view(step);
                self.view_changed(changed)
            }
            Action::FocusRight | Action::Back => {
                self.focus = Focus::List;
                None
            }
            Action::FocusLeft
            | Action::PageDown
            | Action::PageUp
            | Action::Top
            | Action::Bottom => None,
            Action::Delete => self.delete_project_key(),
            Action::EditTitle => {
                self.rename_project_key();
                None
            }
            _ if action.on_subtask() => None,
            _ => self.list_key(action, row, task),
        }
    }

    /// A key in the open task: the arrows go through its subtasks, then scroll it (a
    /// mouse wheel arrives as arrow keys).
    fn open_task_key(&mut self, action: Action, open: Task) -> Option<Effect> {
        let line = self.detail.scroll()?;
        let cursor = self.detail.subtask();
        let subtasks: Vec<Uuid> = self.subtasks(open.id).iter().map(|t| t.id).collect();
        let at = cursor.and_then(|c| subtasks.iter().position(|s| *s == c));
        match action {
            Action::MoveDown => match at {
                None if !subtasks.is_empty() => self.highlight_subtask(Some(subtasks[0])),
                Some(i) if i + 1 < subtasks.len() => self.highlight_subtask(Some(subtasks[i + 1])),
                _ => self.set_detail_scroll(line.saturating_add(1)),
            },
            Action::MoveUp => match at {
                _ if line > 0 => self.set_detail_scroll(line - 1),
                Some(0) => self.highlight_subtask(None),
                Some(i) => self.highlight_subtask(Some(subtasks[i - 1])),
                None => {}
            },
            Action::PageDown => self.set_detail_scroll(line.saturating_add(10)),
            Action::PageUp => self.set_detail_scroll(line.saturating_sub(10)),
            Action::Top => {
                self.set_detail_scroll(0);
                self.highlight_subtask(None);
            }
            Action::Bottom => self.set_detail_scroll(usize::MAX / 2),
            Action::FocusLeft => match self.parent_in_view() {
                Some(parent) => {
                    self.select_task(parent);
                    self.open_detail();
                    self.highlight_subtask(Some(open.id));
                }
                None => self.focus = Focus::List,
            },
            Action::FocusRight => self.open_highlighted_subtask(),
            _ => return self.detail_key(action, open),
        }
        None
    }

    /// A key in the open task: with a subtask highlighted, it acts on the subtask.
    fn detail_key(&mut self, action: Action, open: Task) -> Option<Effect> {
        let Some(sub) = self.detail_subtask().cloned() else {
            return self.list_key(action, None, Some(open));
        };
        let target = if action.on_subtask() { sub } else { open };
        self.list_key(action, None, Some(target))
    }

    fn open_highlighted_subtask(&mut self) {
        let Some(id) = self.detail_subtask().map(|t| t.id) else {
            return;
        };
        self.select_task(id);
        if self.selected_task().is_none_or(|t| t.id != id) {
            self.set_status(fl!("tui-error-subtask-not-in-view"), true);
        } else {
            self.open_detail();
        }
    }

    /// `J`/`K`: puts the task next to its neighbour in the direction, if the list shows its
    /// order. The server places it among all its siblings, so hidden ones stay where they were.
    fn reorder_key(&mut self, task: &Task, down: bool) -> Option<Effect> {
        if task.is_completed() {
            self.set_status(fl!("tui-error-completed-no-order"), true);
            return None;
        }
        // The results go by ranking. Only the subtasks listed in the open task show
        // their order, so only they can move.
        let in_detail =
            self.focus == Focus::Detail && self.detail_subtask().is_some_and(|t| t.id == task.id);
        if self.searched() && !in_detail {
            self.set_status(fl!("tui-error-order-in-search"), true);
            return None;
        }
        // Whether the list shows this task's siblings against their position.
        let mut reversed = false;
        let neighbour = match task.parent_id {
            // The order of subtasks always comes from their position under the parent.
            Some(parent) => {
                let open: Vec<Uuid> = self
                    .subtasks(parent)
                    .into_iter()
                    .filter(|t| !t.is_completed())
                    .map(|t| t.id)
                    .collect();
                let at = open.iter().position(|id| *id == task.id)?;
                neighbour_in(&open, at, down)
            }
            None => {
                if !matches!(self.list.view(), View::Project(_)) {
                    self.set_status(fl!("tui-error-order-in-project"), true);
                    return None;
                }
                let siblings = self.list.siblings(task.id)?;
                let section = siblings.section;
                if matches!(section, Some(SectionKey::Overdue | SectionKey::Upcoming)) {
                    self.set_status(fl!("tui-error-order-by-due"), true);
                    return None;
                }
                reversed = section == Some(SectionKey::NoDate);
                neighbour_in(&siblings.ids, siblings.at, down)
            }
        };
        let neighbour = neighbour?;
        let anchor = if down != reversed {
            Anchor::After(neighbour)
        } else {
            Anchor::Before(neighbour)
        };
        self.reorder_locally(task.id, anchor, Instant::now());
        None
    }

    /// Moves the task on screen at once; the server is told once the presses stop, see
    /// [`Self::reorder_due`].
    fn reorder_locally(&mut self, id: Uuid, anchor: Anchor, now: Instant) {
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

    /// How long until a move made with `J`/`K` is due; see [`super::worker::Worker::reorder_wait`].
    pub fn reorder_wait(&self, now: Instant) -> Option<Duration> {
        self.reorders.wait(now)
    }

    /// The task of the move just taken by [`Self::reorder_due`], and where it was before.
    pub fn take_reorder_sent(&mut self) -> Option<(Uuid, Option<Anchor>)> {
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
    pub fn revert_reorder(&mut self, id: Uuid, saved: Option<Anchor>) {
        if let Some(stale) = self.reorders.revert(id, saved, &mut self.data) {
            self.data_changed(stale);
        }
    }

    /// Shows a task just moved: the highlighted subtask when the open task has the keys,
    /// otherwise its row.
    pub fn select_moved(&mut self, id: Uuid) {
        let parent = self.task(id).and_then(|t| t.parent_id);
        if self.focus == Focus::Detail && parent.is_some() && parent == self.detail.task() {
            self.highlight_subtask(Some(id));
        } else {
            self.select_written(id);
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one match over every list key; per-focus update handlers in #415"
    )]
    fn list_key(&mut self, action: Action, row: Option<Row>, task: Option<Task>) -> Option<Effect> {
        match action {
            Action::Quit => self.session.quit(),
            Action::Back => {
                if self.detail.task().is_some() {
                    self.close_detail();
                } else {
                    self.set_filter(String::new());
                }
            }
            Action::MoveDown => self.list.move_selection(1),
            Action::MoveUp => self.list.move_selection(-1),
            Action::PageDown => self.list.move_selection(10),
            Action::PageUp => self.list.move_selection(-10),
            Action::Top => self.list.select_row(0),
            Action::Bottom => self.list.move_selection(isize::MAX / 2),
            Action::NextView
            | Action::PrevView
            | Action::ViewToday
            | Action::ViewUpcoming
            | Action::ViewAll
            | Action::ViewInbox
            | Action::ViewHome => {
                let changed = match action {
                    Action::NextView => self.switch_view(1),
                    Action::PrevView => self.switch_view(-1),
                    Action::ViewToday => self.set_view(View::Today),
                    Action::ViewUpcoming => self.set_view(View::Upcoming),
                    Action::ViewAll => self.set_view(View::All),
                    Action::ViewInbox => self
                        .inbox()
                        .is_some_and(|inbox| self.set_view(View::Project(inbox))),
                    _ => self
                        .session
                        .home_project()
                        .is_some_and(|home| self.set_view(View::Project(home))),
                };
                return self.view_changed(changed);
            }
            Action::ToggleDone => match (row, task) {
                (Some(Row::Section { key: section, .. }), _) => self.toggle_section(section),
                (_, Some(task)) => {
                    return Some(Effect::set_done(self, task.id, !task.is_completed()));
                }
                _ => {}
            },
            // In the open task, a subtask; one level only, so a subtask gets a sibling.
            Action::Add => {
                let kind = match task.filter(|_| self.focus == Focus::Detail) {
                    Some(task) => InputKind::Add {
                        project: Some(task.project_id),
                        parent: Some(task.parent_id.unwrap_or(task.id)),
                        due_today: false,
                    },
                    None => InputKind::Add {
                        project: self.target_project(),
                        parent: None,
                        due_today: self.list.view() == View::Today,
                    },
                };
                self.modal = Modal::Input(Input::new(kind, ""));
            }
            Action::EditTitle => {
                if let Some(task) = task {
                    self.modal = Modal::Input(Input::new(InputKind::Title(task.id), &task.title));
                }
            }
            Action::EditDue => {
                if let Some(task) = task {
                    let current = task.due_date.map(|d| d.to_string()).unwrap_or_default();
                    self.modal = Modal::Input(Input::new(InputKind::Due(task.id), &current));
                }
            }
            // Notes that already span lines were written in an editor, and an inline
            // input would be a poor place to change them.
            Action::DueToday => {
                if let Some(task) = task.filter(|t| t.due_date != Some(self.list.today())) {
                    return Some(Effect::set_due(self, task.id, Some(self.list.today())));
                }
            }
            Action::PostponeDue => {
                if let Some(task) = task {
                    // From the later of the due date and today, so an overdue task
                    // goes to tomorrow rather than to another past date.
                    let base = task
                        .due_date
                        .map_or(self.list.today(), |d| d.max(self.list.today()));
                    if let Some(date) = base.succ_opt() {
                        return Some(Effect::set_due(self, task.id, Some(date)));
                    }
                }
            }
            Action::EditNotes => {
                if let Some(task) = task {
                    if task.notes_md.contains(['\n', '\r']) {
                        return Some(Effect::EditNotesInEditor(task.id));
                    }
                    self.modal =
                        Modal::Input(Input::new(InputKind::Notes(task.id), &task.notes_md));
                }
            }
            Action::EditNotesExternal => {
                if let Some(task) = task {
                    return Some(Effect::EditNotesInEditor(task.id));
                }
            }
            Action::Move => {
                if let Some(task) = task {
                    self.start_move(task);
                }
            }
            Action::Goto => self.start_goto(),
            // Always asked first; once deleted, `u` still brings the task back.
            Action::Delete => {
                if let Some(task) = task {
                    // A subtask has none of its own: there is nothing to count.
                    if task.parent_id.is_some() {
                        self.ask(delete_question::task(task.id, task.title, 0, 0));
                    } else {
                        return Some(Effect::AskDeleteTask {
                            id: task.id,
                            title: task.title,
                        });
                    }
                }
            }
            Action::ReorderDown | Action::ReorderUp => {
                if let Some(task) = task {
                    return self.reorder_key(&task, action == Action::ReorderDown);
                }
            }
            Action::Undo => match self.session.pop_undo() {
                None => self.set_status(fl!("tui-nothing-to-undo"), false),
                Some(entry) => {
                    return Some(Effect::Undo {
                        entry,
                        last: self.session.undo().is_empty(),
                    });
                }
            },
            // Only "all" needs the server: the other ways filter the loaded tasks.
            Action::CycleDone => {
                if self.cycle_done() && self.list.done() == CompletedFilter::All {
                    return Some(Effect::Reload);
                }
            }
            Action::Search => {
                let filter = self.search.filter();
                self.modal = Modal::Input(Input::new(InputKind::Search, filter));
            }
            Action::Reload => return Some(Effect::Reload),
            Action::ToggleSidebar => self.toggle_sidebar(),
            Action::Help => self.modal = Modal::Help(Help::default()),
            Action::FocusLeft => {
                // Too narrow for its column, it takes the whole width, which leaves the
                // saved choice as it is.
                if self.chrome.sidebar_fits() {
                    self.chrome.set_sidebar(true);
                }
                self.focus = Focus::Sidebar;
            }
            Action::FocusRight => self.focus_detail(),
        }
        None
    }

    /// What `b` does: shows or hides the sidebar's column, or, too narrow for it, shows
    /// the sidebar over the whole width or goes back from it to the list.
    fn toggle_sidebar(&mut self) {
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

/// The item next to `at` in the direction, or none at the edge.
fn neighbour_in(items: &[Uuid], at: usize, down: bool) -> Option<Uuid> {
    let next = if down {
        at.checked_add(1)?
    } else {
        at.checked_sub(1)?
    };
    items.get(next).copied()
}

/// How far a key moves the selection through the results of a search, if it is one of
/// the keys that do.
fn search_step(code: KeyCode) -> Option<isize> {
    match code {
        KeyCode::Up => Some(-1),
        KeyCode::Down => Some(1),
        KeyCode::PageUp => Some(-10),
        KeyCode::PageDown => Some(10),
        _ => None,
    }
}
