//! TUI state, and the operations that change it. No terminal or network here: `app/`
//! imports only `shared/` and `components/` (ADR 0035). The handlers of `super::update`
//! turn each message into calls to these operations and the [`Effect`]s the worker carries
//! out against the server; the constructors of an `Effect` that read the app are in
//! `effects`.
//!
//! [`App`] is a composition of slices, one per child module, each owning its fields and
//! the invariants between them: [`Data`] (what the server sent), [`ListView`] (what the
//! list shows, and its rows), [`SearchState`], `Reorders` (the `J`/`K` moves not saved
//! yet), [`Detail`] (the open task), `Changes` (what other clients changed), [`Chrome`]
//! (theme, server, sidebar, footer message, clocks) and [`Session`]. Every field is private;
//! the view, the worker, the update handlers and the tests read a slice through its getter
//! (`app.list().view()`) and change state only through `App`'s methods, as the slices'
//! setters are `pub(super)`. The operations that drive a single slice sit next to it, in an
//! `impl App` block of that slice's module: search, changes, undo (in `session`),
//! reorders, and taking in the frame just drawn (in `frame_map`). The types around `App`
//! have modules of their own: [`View`] and [`CompletedFilter`] in `views`, [`Modal`] and
//! its [`Input`] in `modal`, [`Focus`], [`Target`], [`Viewpoint`] and [`HintContext`] in
//! `focus`, and those the slices hold in `frame_map`, `select` and `task_index`.
//!
//! The rows of the list are kept, not built at every key. A change to what they are built
//! from returns a `#[must_use]` token: a `RowsStale` from [`Data`], which only
//! `App::data_changed` takes, rebuilding them; a `RowsChanged` from [`ListView`], which only
//! `App::rows_changed` takes, keeping the open task on the selection. A debug build checks
//! the rows against a fresh build whenever the view or a test reads them ([`App::rows`]).

use std::time::Instant;

use chrono::NaiveDate;
use nudo_core::api::ProjectInvitation;
use nudo_core::model::{ProjectId, ProjectSummary, Task, TaskCount, TaskId};
use ratatui::crossterm::event::KeyEvent;

use super::components::confirm::Confirm;
use crate::tui::shared::effect::Effect;
use crate::tui::shared::keymap::{self, Action};
use crate::tui::shared::theme::Theme;
use crate::tui::shared::update::Update;
use crate::tui::shared::versions::ServerInfo;

mod add_input;
mod board;
mod changes;
mod chrome;
mod columns;
mod dashboard;
mod data;
mod detail;
mod detail_path;
pub(in crate::tui) mod drafts;
mod effects;
mod factory;
mod focus;
mod folds;
pub(in crate::tui) mod frame_map;
mod invitations;
mod label_filter;
mod links;
mod list;
mod local_paths;
mod marked;
mod maximize;
mod modal;
mod news;
mod outbox;
mod pointer;
mod reorders;
mod scrolling;
mod search;
pub(in crate::tui) mod select;
mod session;
mod sidebar_search;
mod task_index;
/// Stand-ins for the state set outside key handling, for the tests to reach it.
#[cfg(test)]
mod testing;
mod tree;
mod update_notice;
mod views;

pub use board::BoardScroll;
use changes::Changes;
pub use chrome::{Chrome, Live, Status};
pub use columns::{Columns, DetailAt, SidebarAt};
pub use dashboard::factory as stage_list;
pub use dashboard::{
    Dashboard, DashboardScope, DashboardTab, FactoryStages, Stats, StatsState, heat, heat_cuts,
};
pub use data::Data;
use data::RowsStale;
pub use detail::{CommentAnchor, Detail, DetailItem};
pub use focus::{Focus, HintContext, OpenHint, Target, Viewpoint};
use frame_map::{FrameMap, Scroll};
use list::RowsChanged;
pub(in crate::tui) use list::board_columns;
pub(in crate::tui) use list::siblings_end;
pub use list::{ClickTarget, DraftRow, ListView, Row, RowId, SectionKey, Subtasks};
pub use modal::{AddDraft, AddPlace, Chip, ColorTarget, Input, InputKind, Modal, is_interrupt};
use outbox::Outbox;
#[cfg(test)]
pub use reorders::REORDER_DEBOUNCE;
use reorders::Reorders;
#[cfg(test)]
pub use search::SEARCH_DEBOUNCE;
pub use search::SearchState;
use select::Selection;
pub use session::{LoadState, Session};
pub use sidebar_search::SidebarSearch;
pub(in crate::tui) use tree::{DETAIL_LEVELS, SubRow};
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
    /// The open task.
    detail: Detail,
    /// The text selected with the mouse, in the detail or in the list: one at a time.
    text_selection: Option<Selection>,
    /// What the event loop is to do outside the screen: copy text, open an address.
    outbox: Outbox,
    /// How far the list and the sidebar are scrolled, as the last frame left them.
    scroll: Scroll,
    /// How far the factory view's board is scrolled, apart from `scroll`, which is `Copy`.
    board: BoardScroll,
    /// Where the last frame drew each panel, for the mouse. Only [`App::drawn`] writes it.
    frame_map: FrameMap,
    /// What the button held down keeps in place.
    pointer: pointer::Pointer,
    /// What is open over the panels, and takes the keys first.
    modal: Modal,
    /// The project dashboard over the whole screen, below the modals.
    dashboard: Dashboard,
    /// What other clients changed, until it has shown.
    changes: Changes,
    /// Everything on screen around the tasks: theme, server, sidebar, footer message and
    /// animation clocks.
    chrome: Chrome,
    /// The first load, leaving, undo and the home project.
    session: Session,
    /// Where the links were followed from, for `-` to go back.
    history: links::History,
    /// Which of the paths written in tasks exist here.
    local_paths: local_paths::LocalPaths,
    /// The last version whose release notes were shown: empty on the first run.
    news_seen: String,
    /// What is known of newer versions (ADR 0161).
    update: Update,
    /// The version the binary on disk says it is, when it is not the one running: nudo was
    /// updated while this TUI was open (ADR 0167).
    installed: Option<String>,
    /// The projects others want to share with this user, as the server last told them.
    invitations: Vec<ProjectInvitation>,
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
            text_selection: None,
            outbox: Outbox::default(),
            scroll: Scroll::default(),
            board: BoardScroll::default(),
            frame_map: FrameMap::default(),
            pointer: pointer::Pointer::default(),
            modal: Modal::None,
            dashboard: Dashboard::default(),
            changes: Changes::default(),
            chrome: Chrome::new(server_label),
            session: Session::new(home_project),
            history: links::History::default(),
            local_paths: local_paths::LocalPaths::default(),
            news_seen: String::new(),
            update: Update::new(String::new(), 0, None),
            installed: None,
            invitations: Vec::new(),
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

    /// The open task.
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
        let keeps = self.chrome.maximized() == Some(focus)
            || (focus == Focus::Sidebar && self.any_maximized());
        if !keeps {
            self.unmaximize();
        }
        if focus != self.focus {
            self.list.clear_marked();
        }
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
    /// than opening whatever takes its place; a deleted subtask gives way to the nearest
    /// task it was opened from, or else to the nearest above it that the view lists.
    pub fn set_data(&mut self, projects: Vec<ProjectSummary>, tasks: Vec<Task>, older: TaskCount) {
        let open =
            (self.open_task()).map(|t| (t.id, self.above(t), self.list.below(t.id).is_some()));
        let open_selected = (open.as_ref())
            .is_some_and(|(id, ..)| self.selected_task().is_some_and(|t| t.id == *id));
        let stale = self.data.replace(projects, tasks, older);
        self.local_paths.clear();
        self.rename_picker();
        if let Some(home) = self.session.home_project()
            && !self.data.has_project(home)
        {
            self.session.set_home(None);
        }
        self.close_dashboard_if_gone();
        self.reorders.reapply(&mut self.data, &stale);
        self.search_soon();
        match open.filter(|(id, ..)| self.is_gone(*id)) {
            Some((_, above, deep)) => {
                self.open_task_deleted(stale, &above, (open_selected, deep));
            }
            None => self.data_changed(stale),
        }
        self.prune_panels();
        self.drop_gone_highlight();
        self.resolve_local_paths();
    }

    /// The open task is gone: closes it, then opens the one [`Self::open_above`] finds. A
    /// task opened alone from elsewhere (not by going down, nor `deep`, too deep for a row)
    /// gives way to the selection instead. Otherwise nothing is left selected if the list
    /// was on it.
    fn open_task_deleted(
        &mut self,
        stale: RowsStale,
        above: &[TaskId],
        (was_selected, deep): (bool, bool),
    ) {
        let focus = self.focus;
        let alone = self.detail.alone();
        let elsewhere = alone && !was_selected && !deep && self.detail.at() == 0;
        let path = self.detail.take_path();
        // Closed first, so that the rows have no detail to move to the next task.
        self.close_detail();
        self.data_changed(stale);
        match !elsewhere && self.open_above(path, above) {
            true => self.focus = focus,
            // A task opened alone gives way to the selection.
            false if alone && !was_selected => {
                self.open_detail();
                if self.detail.task().is_some() {
                    self.focus = focus;
                }
            }
            false if was_selected => self.list.unselect(),
            false => {}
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

    /// The project of the starting directory, for [`Self::go_home_or_inbox`]. Under `--follow`,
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

    /// Opens the view to start on, once there is data to name it: the project of the
    /// starting directory, or the inbox when there is none. An explicit `--all` stays. The
    /// inbox is only the view it starts on: the home project stays as it is. Returns what
    /// the view change needs.
    pub fn go_home_or_inbox(&mut self) -> Option<Effect> {
        if self.list.view() == View::All {
            return None;
        }
        let id = self.session.home_project().or_else(|| self.inbox())?;
        let changed = self.set_view(View::Project(id));
        self.view_changed(changed)
    }

    /// Marks that the TUI follows the terminal in focus (`--follow`).
    pub fn set_following(&mut self, following: bool) {
        self.session.set_following(following);
    }

    /// Whether any task is open, in the inbox or in any project.
    pub fn has_open_task(&self) -> bool {
        self.data.tasks().iter().any(|task| !task.is_completed())
    }

    /// Whether the key does anything before the first data has come.
    pub fn key_works_at_start(&self, key: KeyEvent) -> bool {
        self.key_quits(key)
            || (keymap::action(key) == Some(Action::Reply)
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

    /// The `tui.top_margin` setting.
    pub fn set_top_margin(&mut self, top_margin: bool) {
        self.chrome.set_top_margin(top_margin);
    }

    /// Room between the rows of the list (`tui.density`).
    pub fn set_density(&mut self, density: nudo_core::config::Density) {
        self.chrome.set_density(density);
    }

    /// The name new comments are written under: the resolved author (ADR 0040).
    pub fn set_author(&mut self, author: String) {
        self.chrome.set_author(author);
    }

    /// The name new comments are written under, empty for none.
    pub fn author(&self) -> &str {
        self.chrome.author()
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

    /// Whether the tasks show their short id, as the last session left it.
    pub fn set_ids(&mut self, ids: bool) {
        self.chrome.set_ids(ids);
    }

    /// The live connection changed. Going offline forgets the server's version.
    pub fn connection_changed(&mut self, live: Live) {
        self.chrome.connection_changed(live);
    }

    /// The server told its API level and version, which is kept while the live connection is up.
    pub fn server_answered(&mut self, info: Option<ServerInfo>) {
        self.chrome.server_answered(info);
    }

    /// Per-frame bookkeeping: starts the logo when the sidebar comes into view, moves
    /// to a new day and lets the footer message expire. Returns whether to redraw.
    pub fn tick(&mut self, now: Instant, today: NaiveDate, sidebar_visible: bool) -> bool {
        let mut redraw = self.chrome.tick(now, sidebar_visible);
        if today != self.list.today() {
            self.set_today(today);
            redraw = true;
        }
        redraw |= self.blink_tick(now);
        redraw | self.changes.fade(now)
    }

    /// Whether the logo was still being drawn at the last tick.
    pub fn animating(&self) -> bool {
        self.chrome.animating()
    }

    /// The data the rows are built from changed: rebuilds them.
    fn data_changed(&mut self, stale: RowsStale) {
        self.detail.forget_refs();
        let rows = self.list.rebuild(stale, &self.data);
        self.rows_changed(rows);
    }

    /// The rows were rebuilt: keeps the open task on the selection.
    fn rows_changed(&mut self, _rows: RowsChanged) {
        self.sync_detail_and_end_factory_search();
        self.drop_orphan_subtask_draft();
        self.drop_orphan_edit();
    }

    /// Whether the list shows a selected row.
    pub fn has_selection(&self) -> bool {
        self.list.has_selection()
    }

    /// The last click, which any click takes: only another one on a row of the list, a
    /// subtask or the open task's text puts one back ([`Self::remember_click`]).
    pub(super) fn take_click(&mut self) -> Option<(Instant, ClickTarget)> {
        self.list.take_click()
    }

    /// Whether a click at `now` on `target` makes a double click with `last`.
    pub(super) fn is_double_click(
        target: ClickTarget,
        now: Instant,
        last: Option<(Instant, ClickTarget)>,
    ) -> bool {
        ListView::is_double(target, now, last)
    }

    /// Remembers a click at `now` on `target`, to tell a double click.
    pub(super) fn remember_click(&mut self, target: ClickTarget, now: Instant) {
        self.list.clicked(target, now);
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

    /// First visible line of the open task.
    pub fn detail_scroll(&self) -> Option<usize> {
        self.detail.scroll()
    }

    /// First visible line of the detail of `task`.
    pub fn detail_scroll_of(&self, task: TaskId) -> Option<usize> {
        self.detail.scroll_of(task)
    }

    /// Scrolls the detail of `task` to `line`, open one or not.
    pub(super) fn set_detail_scroll_of(&mut self, task: TaskId, line: usize) {
        self.detail.set_scroll_of(task, line);
    }

    /// Scrolls the open task to `line`; the next frame caps it at the last screenful.
    pub(super) fn set_detail_scroll(&mut self, line: usize) {
        self.detail.set_scroll(line);
    }

    /// How far the list and the sidebar are scrolled, as the last frame left them.
    pub fn scroll(&self) -> Scroll {
        self.scroll
    }

    /// The highlighted subtask, if it still belongs to the open task.
    pub fn detail_subtask(&self) -> Option<&Task> {
        let open = self.detail.task()?;
        self.detail
            .subtask()
            .filter(|id| self.detail_row_for(open, *id) == Some(*id))
            .and_then(|id| self.task(id))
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
            self.set_focus(Focus::Detail);
        }
    }

    pub(super) fn close_detail(&mut self) {
        // The subtask moved in it goes out of sight.
        self.flush_reorders(Instant::now());
        self.detail.open(None);
        // The list only takes the whole screen over an open task.
        self.unmaximize();
        if self.focus == Focus::Detail {
            self.focus = Focus::List;
        }
    }

    /// Keeps the detail on the selected task. On a section header there is no selected
    /// task, so it stays on the last one rather than reflowing the list at every header;
    /// it closes when that task is gone too.
    pub(super) fn sync_detail(&mut self) {
        let Some(open) = self.detail.task() else {
            return;
        };
        // A task opened alone that the list now shows (reopened, all completed shown): the
        // list selects it, rather than the detail going back to the selection.
        if self.detail.alone() && self.list.shows(open) {
            self.detail.listed();
            self.select_task(open);
        }
        // One that went too deep for a row stays open while the keys are on it.
        if self.focus == Focus::Detail && self.list.below(open).is_some() {
            self.detail.unlisted();
        }
        match self.selected_task().map(|t| t.id) {
            Some(id) if id != open && !self.kept_alone(open) => {
                // A task already on the way keeps its panel and those before it.
                if self.detail.cut_behind(id) {
                    self.detail.listed();
                } else {
                    self.detail.open(Some(id));
                }
            }
            None if self.task(open).is_none() => self.close_detail(),
            _ => {}
        }
        self.drop_gone_highlight();
        self.drop_stale_pick();
    }

    /// Where the user is now.
    pub fn viewpoint(&self) -> Viewpoint {
        Viewpoint {
            view: self.list.view(),
            focus: self.focus,
            selected: self.list.selected_id(),
            detail: self.detail.task().map(|task| (task, self.detail.item())),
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
            self.choose_item(Some(DetailItem::Subtask(id)));
        } else {
            self.select_written(id);
        }
    }

    pub fn yesterday(&self) -> NaiveDate {
        self.list.yesterday()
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

    /// Project for a new task: the current project in a project view, else the home
    /// project (the starting directory's, or under `--follow` the one followed last)
    /// whatever row is selected; `None` means the inbox.
    pub(super) fn target_project(&self) -> Option<ProjectId> {
        match self.list.view() {
            View::Project(id) => Some(id),
            _ => self.session.home_project(),
        }
    }

    /// Asks `question` (see [`crate::tui::update::delete_question`]); a yes sends its effect.
    pub fn ask(&mut self, question: Confirm<Effect>) {
        self.modal = Modal::Confirm(question);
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

    /// Whether the selection, or the last row the list showed, is close enough to the end
    /// of the list to load the next page of completed tasks, if there is one.
    pub(super) fn near_the_end(&self) -> bool {
        let reach = self.last_row_shown();
        !self.search_active() && self.list.near_the_end(&self.data, reach)
    }
}
