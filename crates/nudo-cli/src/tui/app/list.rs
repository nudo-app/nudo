//! What the list shows: the view, which completed tasks, the labels it is filtered by, the
//! folded sections and parent tasks, and the day that sorts tasks into them; the rows built from those and the [`Data`]; and the
//! selection among the rows.
//!
//! The rows are kept rather than built at every key, as a mouse wheel sends keys by the
//! hundred, and the selection needs the rows before a change to stay on the same one.
//! Every field they are built from is private here, and every method that changes one
//! rebuilds them before it returns. A change to the data comes with a [`RowsStale`], which
//! only [`ListView::rebuild`] takes. Each of them returns a [`RowsChanged`], which only
//! `App::rows_changed` takes, to keep the open task on the selection. A debug build checks,
//! whenever the view or a test reads the rows (`App::rows`), that they match a fresh build.

use std::cmp::Reverse;
use std::collections::HashSet;
use std::time::{Duration, Instant};

use chrono::{Datelike, Days, Local, NaiveDate};
use nudo_core::model::{ProjectId, StageDef, StageId, Task, TaskId};

use super::data::{Data, Results, RowsStale};
use super::label_filter::LabelFilter;
use super::select::Point;
use super::{CompletedFilter, View};
use crate::tui::shared::dates;
use grouped::Grouped;

mod factory;
mod folds;
mod grouped;
mod siblings;

/// The next page loads when the selection gets this close to the end of the list.
const LOAD_AHEAD: usize = 10;
/// Two clicks on the same row or subtask this close together are a double click;
/// terminals do not report the system's setting.
const DOUBLE_CLICK: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SectionKey {
    Overdue,
    Today,
    Upcoming,
    Date(NaiveDate),
    NoDate,
    /// Completed today.
    CompletedToday,
    /// Completed yesterday.
    Yesterday,
    /// Completed before yesterday.
    Completed,
    /// The completed results of a search. Folded on its own, so that folding Completed
    /// cannot hide what a search found.
    CompletedResults,
    /// The tasks in a stage, in the factory view. The rank orders the sections: the stage's
    /// position in the view's stages, then any other id (alphabetically), then `unknown`; see
    /// [`ListView::stage_key`].
    Stage(u16, StageId),
    /// The tasks finished in the factory today and yesterday, in the factory view: the
    /// last section.
    FactoryDone,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Section {
        key: SectionKey,
        title: String,
        count: usize,
        /// Tasks of the section still on the server (older completed ones).
        more: u64,
        collapsed: bool,
    },
    Task {
        id: TaskId,
        depth: u8,
        /// Whether the task has subtasks in the list, and whether they show.
        subtasks: Subtasks,
    },
}

/// The subtasks a task row has in the list, for the marker left of its check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subtasks {
    /// None in the list: a subtask, a task without any, or a search result.
    None,
    /// Shown under the task (`⏷`).
    Shown,
    /// Folded away (`⏵`).
    Folded,
}

impl Row {
    /// Whether two rows stand for the same task or section, whatever their counts.
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Task { id: a, .. }, Self::Task { id: b, .. }) => a == b,
            (Self::Section { key: a, .. }, Self::Section { key: b, .. }) => a == b,
            _ => false,
        }
    }

    pub(in crate::tui) fn id(&self) -> RowId {
        match self {
            Self::Task { id, .. } => RowId::Task(*id),
            Self::Section { key, .. } => RowId::Section(*key),
        }
    }
}

/// What identifies a row across rebuilds of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowId {
    Task(TaskId),
    Section(SectionKey),
}

/// What a click landed on, to tell a double click: two clicks make one only on the same
/// target, so a row of the list and the same task as a subtask in the detail differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickTarget {
    /// A row of the list.
    Row(RowId),
    /// A subtask in the open task.
    Subtask(TaskId),
    /// A cell of the open task's text, in the text's rows so that scrolling moves
    /// nothing: two clicks on the same one select the word there.
    Text { task: TaskId, at: Point },
}

/// The rows were rebuilt: the selection may be on another task. Only this module makes
/// one, and only `App::rows_changed` takes it, moving the open task to the selection.
#[must_use = "the open task follows the selection: hand it to `App::rows_changed`"]
pub struct RowsChanged(());

pub struct ListView {
    view: View,
    done: CompletedFilter,
    /// The labels a task must have to show, in every view.
    labels: LabelFilter,
    /// The factory view: grouped by stage, in every view.
    factory_wanted: bool,
    /// The stages of the projects the view shows, in the order of the factory view's
    /// sections (see [`ListView::stage_key`]).
    stages: Vec<StageDef>,
    collapsed: HashSet<(View, SectionKey)>,
    /// The tasks whose subtasks are folded, in every view.
    folded: HashSet<TaskId>,
    /// The client's date, which sorts the tasks into sections.
    today: NaiveDate,
    /// Rows as shown, built from the fields above and the data.
    rows: Vec<Row>,
    /// The section of every row when it is the only one, which then has no header.
    lone: Option<SectionKey>,
    selected: usize,
    /// The list shows no selection: the open task was deleted, and nothing took its place
    /// on purpose. `selected` still tracks the row, so the next move starts from there.
    unselected: bool,
    /// The last click on a row of the list, a subtask or the open task's text, and when,
    /// to tell a double click.
    last_click: Option<(Instant, ClickTarget)>,
}

impl ListView {
    pub(super) fn new(view: View, today: NaiveDate) -> Self {
        Self {
            view,
            done: CompletedFilter::DEFAULT,
            labels: LabelFilter::default(),
            factory_wanted: false,
            stages: Vec::new(),
            collapsed: HashSet::new(),
            folded: HashSet::new(),
            today,
            rows: Vec::new(),
            lone: None,
            selected: 0,
            unselected: false,
            last_click: None,
        }
    }

    pub fn view(&self) -> View {
        self.view
    }

    /// Which completed tasks the list shows.
    pub fn done(&self) -> CompletedFilter {
        self.done
    }

    pub(super) fn today(&self) -> NaiveDate {
        self.today
    }

    /// The labels the list is filtered by.
    pub(super) fn labels(&self) -> &LabelFilter {
        &self.labels
    }

    /// Filters the list by other labels.
    pub(super) fn set_labels(&mut self, labels: LabelFilter, data: &Data) -> RowsChanged {
        self.labels = labels;
        self.refresh(data)
    }

    pub(super) fn yesterday(&self) -> NaiveDate {
        self.today.pred_opt().unwrap_or(self.today)
    }

    /// The selected row, also while the list shows no selection (see
    /// [`Self::has_selection`]).
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The list as shown: section headers, then their tasks with subtasks indented
    /// under the parent. Unchecked: `App::rows` checks them in a debug build.
    pub(super) fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The sections folded, each in its view.
    #[cfg(test)]
    pub fn collapsed(&self) -> &HashSet<(View, SectionKey)> {
        &self.collapsed
    }

    /// The tasks whose subtasks are folded.
    pub fn folded(&self) -> &HashSet<TaskId> {
        &self.folded
    }

    /// In a debug build, panics if the rows are not what a fresh build gives: something
    /// changed what they are built from without rebuilding them.
    pub(super) fn check_rows(&self, data: &Data) {
        debug_assert!(
            self.rows == self.build_rows(data).0,
            "the rows of the list are stale: whatever changed what they are built from must \
             rebuild them (see the docs of app/list.rs)"
        );
    }

    /// Rebuilds the rows after a change to the data. A view whose project is gone moves
    /// to Today: only a reload can take a project away.
    pub(super) fn rebuild(&mut self, _stale: RowsStale, data: &Data) -> RowsChanged {
        if let View::Project(id) = self.view
            && !data.has_project(id)
        {
            self.view = View::Today;
        }
        self.refresh(data)
    }

    /// Rebuilds the rows, whose section titles are stored already translated, after the
    /// language changed.
    pub(super) fn retranslate(&mut self, data: &Data) -> RowsChanged {
        self.refresh(data)
    }

    /// Shows a view from its first task. Returns whether it is another view.
    pub(super) fn set_view(&mut self, view: View, data: &Data) -> (bool, RowsChanged) {
        let changed = self.view != view;
        self.view = view;
        let rows = self.refresh(data);
        self.select_first_task();
        (changed, rows)
    }

    /// Folds or unfolds a section of the view.
    pub(super) fn toggle_section(&mut self, key: SectionKey, data: &Data) -> RowsChanged {
        let entry = (self.view, key);
        if !self.collapsed.remove(&entry) {
            self.collapsed.insert(entry);
        }
        self.refresh(data)
    }

    /// Folds or unfolds the subtasks of a task. A subtask selected under it hands the
    /// selection to the task first, so that it does not move to whatever row follows.
    pub(super) fn toggle_subtasks(&mut self, id: TaskId, data: &Data) -> RowsChanged {
        let child = |t: &TaskId| data.task(*t).is_some_and(|t| t.parent_id == Some(id));
        let under = |r: &Row| matches!(r, Row::Task { id: t, depth: 1.., .. } if child(t));
        if self.rows.get(self.selected).is_some_and(under)
            && let Some(i) = self.position_of(id)
        {
            self.select_row(i);
        }
        if !self.folded.remove(&id) {
            self.folded.insert(id);
        }
        self.refresh(data)
    }

    /// Unfolds the subtasks of a task, if they are folded. Returns the rebuilt rows when it
    /// unfolded them.
    pub(super) fn unfold_subtasks(&mut self, id: TaskId, data: &Data) -> Option<RowsChanged> {
        self.folded.remove(&id).then(|| self.refresh(data))
    }

    /// Moves to another day, which moves tasks between sections.
    pub(super) fn set_today(&mut self, today: NaiveDate, data: &Data) -> RowsChanged {
        self.today = today;
        self.refresh(data)
    }

    /// Moves to the next way of showing completed tasks, even one that leaves the list as
    /// it is: an empty one says as much as a full one. Returns the one it moved to.
    pub(super) fn cycle_done(&mut self, data: &Data) -> (CompletedFilter, RowsChanged) {
        let next = self.done.next();
        self.done = next;
        (next, self.refresh(data))
    }

    /// Shows completed tasks as `done`.
    pub(super) fn set_done(&mut self, done: CompletedFilter, data: &Data) -> RowsChanged {
        self.done = done;
        self.refresh(data)
    }

    /// Unfolds the section of the view that a task would be listed in, if it is folded.
    /// Returns the rebuilt rows when it unfolded one.
    pub(super) fn unfold_section_of(&mut self, task: &Task, data: &Data) -> Option<RowsChanged> {
        let key = match self.shown_results(data) {
            Some(_) if task.is_completed() => SectionKey::CompletedResults,
            // The open tasks of a search are in no section.
            Some(_) => return None,
            None => self.section_of(task),
        };
        self.collapsed
            .remove(&(self.view, key))
            .then(|| self.refresh(data))
    }

    /// Rebuilds the rows and puts the selection back on the same task or section
    /// header. When that row is gone the selection stays where it was, within the
    /// list; when the list was empty, it goes to the first task.
    fn refresh(&mut self, data: &Data) -> RowsChanged {
        let selected = self.rows.get(self.selected).cloned();
        self.set_stage_order(data);
        let (rows, lone) = self.build_rows(data);
        let old = std::mem::replace(&mut self.rows, rows);
        self.lone = lone;
        let at = |row: &Row| self.rows.iter().position(|r| r.same(row));
        // Gone, the selection goes to the next task that is still there: with the header
        // of a lone section gone too, the row it held can be another one.
        let found = selected.as_ref().and_then(|row| {
            at(row).or_else(|| {
                old.get(self.selected + 1..)?
                    .iter()
                    .filter(|r| matches!(r, Row::Task { .. }))
                    .find_map(at)
            })
        });
        match (found, selected) {
            (Some(i), _) => self.selected = i,
            (None, None) => self.select_first_task(),
            (None, Some(_)) => {
                self.selected = self.selected.min(self.rows.len().saturating_sub(1));
                self.skip_section_header();
            }
        }
        RowsChanged(())
    }

    /// When the selection rests on a section header (the task it was on left and took
    /// its section along), moves it to the next task, or the previous one if none follows.
    fn skip_section_header(&mut self) {
        if !matches!(self.rows.get(self.selected), Some(Row::Section { .. })) {
            return;
        }
        let is_task = |r: &Row| matches!(r, Row::Task { .. });
        let target = self.rows[self.selected..]
            .iter()
            .position(is_task)
            .map(|i| self.selected + i)
            .or_else(|| self.rows[..self.selected].iter().rposition(is_task));
        if let Some(i) = target {
            self.selected = i;
        }
    }

    /// Puts the selection on the first task rather than on a section header, so the
    /// first key acts on a task.
    pub(super) fn select_first_task(&mut self) {
        self.unselected = false;
        self.selected = self
            .rows
            .iter()
            .position(|r| matches!(r, Row::Task { .. }))
            .unwrap_or(0);
    }

    /// Moves the selection to a task, if the view shows it, unfolding its parent if the
    /// task is folded away under it. Returns the rebuilt rows when it unfolded one.
    pub(super) fn select_task(&mut self, id: TaskId, data: &Data) -> Option<RowsChanged> {
        let mut rows = None;
        if self.position_of(id).is_none()
            && let Some(parent) = data.task(id).and_then(|t| t.parent_id)
            && self.folded.contains(&parent)
            && self.shows(parent)
        {
            self.folded.remove(&parent);
            rows = Some(self.refresh(data));
        }
        if let Some(i) = self.position_of(id) {
            self.select_row(i);
        }
        rows
    }

    /// Puts the selection on a row, showing it again if the list had none.
    pub(super) fn select_row(&mut self, i: usize) {
        self.selected = i;
        self.unselected = false;
    }

    /// Shows no selection, until the next move, which starts from the row selected.
    pub(super) fn unselect(&mut self) {
        self.unselected = true;
    }

    /// Moves the selection by `delta` rows. With none shown, the row that took the place of
    /// the deleted task counts as one step down.
    pub(super) fn move_selection(&mut self, mut delta: isize) {
        if std::mem::take(&mut self.unselected) && delta > 0 {
            delta -= 1;
        }
        let len = self.rows.len();
        if len == 0 {
            self.selected = 0;
            return;
        }
        self.selected = self.selected.saturating_add_signed(delta).min(len - 1);
    }

    /// The row the keys act on: none while the list shows no selection.
    pub fn selected_row(&self) -> Option<&Row> {
        if self.unselected {
            None
        } else {
            self.rows.get(self.selected)
        }
    }

    /// Whether the list shows a selected row.
    pub(super) fn has_selection(&self) -> bool {
        self.selected_row().is_some()
    }

    /// The selected row, whether the list shows it or not; `None` only when there are
    /// no rows.
    pub(super) fn selected_id(&self) -> Option<RowId> {
        self.rows.get(self.selected).map(Row::id)
    }

    /// Where the row of a task is, if the view lists it.
    fn position_of(&self, id: TaskId) -> Option<usize> {
        self.rows
            .iter()
            .position(|r| matches!(r, Row::Task { id: t, .. } if *t == id))
    }

    /// Whether the view lists a task.
    pub(super) fn shows(&self, id: TaskId) -> bool {
        self.position_of(id).is_some()
    }

    /// The last click, which any click takes: only another one on a row of the list, a
    /// subtask or the open task's text puts one back ([`Self::clicked`]).
    pub(super) fn take_click(&mut self) -> Option<(Instant, ClickTarget)> {
        self.last_click.take()
    }

    /// Whether a click at `now` on `target` makes a double click with `last`.
    pub(super) fn is_double(
        target: ClickTarget,
        now: Instant,
        last: Option<(Instant, ClickTarget)>,
    ) -> bool {
        last.is_some_and(|(at, last)| {
            last == target && now.saturating_duration_since(at) < DOUBLE_CLICK
        })
    }

    /// Remembers a click at `now` on `target`, to tell a double click.
    pub(super) fn clicked(&mut self, target: ClickTarget, now: Instant) {
        self.last_click = Some((now, target));
    }

    /// Whether the selection or `reach`, the last row on screen, is close enough to the
    /// end of the list to load the next page of completed tasks, if they show and there
    /// is one.
    pub(super) fn near_the_end(&self, data: &Data, reach: usize) -> bool {
        !self.factory()
            && self.done == CompletedFilter::All
            && self.older_not_loaded(data) > 0
            && self.selected.max(reach) + LOAD_AHEAD >= self.rows.len()
    }

    /// Whether a view mixes projects (so each task shows its project).
    pub(super) fn is_global(&self) -> bool {
        !matches!(self.view, View::Project(_))
    }

    /// Open tasks a view shows, for the sidebar counts.
    pub(super) fn view_count(&self, view: View, data: &Data) -> usize {
        data.tasks()
            .iter()
            .filter(|t| !t.is_completed() && self.in_view(t, view))
            .count()
    }

    /// Section of a completed task under `done`, or `None` when it is hidden. The day
    /// it was completed on is the client's, like "today".
    pub(super) fn done_section(&self, task: &Task, done: CompletedFilter) -> Option<SectionKey> {
        let day = task.completed_at?.with_timezone(&Local).date_naive();
        if day >= self.today {
            (done != CompletedFilter::Hidden).then_some(SectionKey::CompletedToday)
        } else if day == self.yesterday() {
            matches!(done, CompletedFilter::Recent | CompletedFilter::All)
                .then_some(SectionKey::Yesterday)
        } else {
            (done == CompletedFilter::All).then_some(SectionKey::Completed)
        }
    }

    /// Whether every reload brings the task, whatever `c` shows.
    pub(super) fn reloads_bring(&self, task: &Task) -> bool {
        !task.is_completed() || self.done_section(task, CompletedFilter::Recent).is_some()
    }

    /// Whether the view lists a task under `done`. Completed tasks show in every view but
    /// Upcoming, whatever their due date.
    fn shown(&self, task: &Task, done: CompletedFilter) -> bool {
        !self.factory_hides(task) && self.shows_under(task, self.view, self.done_in_factory(done))
    }

    /// Whether `view` lists a task under `done`, whatever the search, the label filter and
    /// the folds hide.
    pub(super) fn shows_under(&self, task: &Task, view: View, done: CompletedFilter) -> bool {
        if !task.is_completed() {
            return self.in_view(task, view);
        }
        self.done_section(task, done).is_some() && Self::done_in(view, task.project_id)
    }

    /// Whether the view lists completed tasks of a project.
    fn done_in_view(&self, project: ProjectId) -> bool {
        Self::done_in(self.view, project)
    }

    /// Whether `view` lists completed tasks of a project.
    fn done_in(view: View, project: ProjectId) -> bool {
        match view {
            View::Upcoming => false,
            View::Project(id) => project == id,
            View::Today | View::All => true,
        }
    }

    /// Older completed tasks the view would list, loaded or not.
    pub(super) fn older_in_view(&self, data: &Data) -> u64 {
        let older = data.older();
        match self.view {
            View::Upcoming => 0,
            View::Project(id) => older.by_project.get(&id).copied().unwrap_or(0),
            View::Today | View::All => older.total,
        }
    }

    /// Older completed tasks of the view still on the server.
    pub(super) fn older_not_loaded(&self, data: &Data) -> u64 {
        let loaded = data
            .tasks()
            .iter()
            .filter(|t| {
                self.done_section(t, CompletedFilter::All) == Some(SectionKey::Completed)
                    && self.done_in_view(t.project_id)
            })
            .count();
        self.older_in_view(data).saturating_sub(loaded as u64)
    }

    fn in_view(&self, task: &Task, view: View) -> bool {
        match view {
            View::Today => task.due_date.is_some_and(|d| d <= self.today),
            View::Upcoming => task.due_date.is_some_and(|d| d > self.today),
            View::All => true,
            View::Project(id) => task.project_id == id,
        }
    }

    /// Whether the search shown lists a task among its results, whatever the label filter
    /// and the folds hide.
    pub(super) fn found_in_view(&self, task: &Task, data: &Data) -> bool {
        let found = |r: &Results| r.hits.iter().any(|hit| hit.id == task.id);
        self.shown_results(data).is_some_and(found) && self.in_results(task)
    }

    /// Whether a search shows the task in the view: an open one must belong to the view,
    /// and a completed one only to its project, whatever its due date, and be one of those
    /// that `c` shows.
    fn in_results(&self, task: &Task) -> bool {
        if self.factory_hides(task) {
            return false;
        }
        // The completed ones are those that `c` shows, as in the list.
        if task.is_completed() && self.done_section(task, self.done).is_none() {
            return false;
        }
        match self.view {
            View::Project(id) if task.is_completed() => task.project_id == id,
            _ if task.is_completed() => true,
            view => self.in_view(task, view),
        }
    }

    fn section_of(&self, task: &Task) -> SectionKey {
        if let Some(key) = self.stage_section(task) {
            return key;
        }
        if task.is_completed() {
            return self
                .done_section(task, self.done)
                .unwrap_or(SectionKey::Completed);
        }
        match task.due_date {
            None => SectionKey::NoDate,
            Some(d) if d < self.today => SectionKey::Overdue,
            Some(d) if d == self.today => SectionKey::Today,
            Some(d) if self.view == View::Upcoming => SectionKey::Date(d),
            Some(_) => SectionKey::Upcoming,
        }
    }

    fn section_title(&self, key: SectionKey) -> String {
        match key {
            SectionKey::Overdue => fl!("tui-section-overdue"),
            SectionKey::Today => fl!("tui-section-today"),
            SectionKey::Upcoming => fl!("tui-section-upcoming"),
            SectionKey::NoDate => fl!("tui-section-no-date"),
            SectionKey::Completed | SectionKey::CompletedResults | SectionKey::FactoryDone => {
                fl!("tui-section-completed")
            }
            SectionKey::CompletedToday => fl!("tui-section-completed-today"),
            SectionKey::Yesterday => fl!("tui-section-yesterday"),
            SectionKey::Stage(_, stage) => self.stage_title(stage),
            SectionKey::Date(d) if Some(d) == self.today.checked_add_days(Days::new(1)) => {
                fl!("tui-section-tomorrow")
            }
            SectionKey::Date(d) if d.year() != self.today.year() => dates::full(d),
            SectionKey::Date(d) => dates::weekday_short(d),
        }
    }

    /// The results of the search for the view, once the server has answered.
    pub(super) fn shown_results<'a>(&self, data: &'a Data) -> Option<&'a Results> {
        data.results().filter(|r| r.search.covers_view(self.view))
    }

    /// The results of a search, not nested, as that would break their order: the open
    /// tasks as the server ranked them, then the completed ones, the most recent first.
    /// Each with what the reloads know of it, so that a change shows without waiting for
    /// the search to run again, and without those a reload has shown to be gone.
    fn result_rows(&self, results: &Results, data: &Data) -> Vec<Row> {
        let (open, mut completed): (Vec<&Task>, Vec<&Task>) = results
            .hits
            .iter()
            .filter_map(|hit| match data.loaded(hit.id) {
                Some(task) => Some(task),
                None => {
                    let gone = results.loaded.contains(&hit.id) && self.reloads_bring(hit);
                    (!gone).then_some(hit)
                }
            })
            .filter(|t| self.in_results(t) && self.labels.passes(t, data))
            .partition(|t| !t.is_completed());
        completed.sort_by_key(|t| Reverse(t.completed_at));

        let row = |t: &&Task| Row::Task {
            id: t.id,
            depth: 0,
            subtasks: Subtasks::None,
        };
        let mut rows: Vec<Row> = open.iter().map(row).collect();
        if !completed.is_empty() {
            let key = SectionKey::CompletedResults;
            let collapsed = self.collapsed.contains(&(self.view, key));
            rows.push(Row::Section {
                key,
                title: self.section_title(key),
                count: completed.len(),
                more: 0,
                collapsed,
            });
            if !collapsed {
                rows.extend(completed.iter().map(row));
            }
        }
        rows
    }

    /// The rows, and the section of all of them when it is the only one.
    fn build_rows(&self, data: &Data) -> (Vec<Row>, Option<SectionKey>) {
        if let Some(results) = self.shown_results(data) {
            return (self.result_rows(results, data), None);
        }
        let mut grouped = self.group(data);
        grouped.sort();
        let lone = match grouped.sections.keys().collect::<Vec<_>>()[..] {
            [key] => Some(*key),
            _ => None,
        };
        (self.flatten(&grouped, data), lone)
    }

    /// The tasks the view shows, under their parent if it is shown too and otherwise in
    /// their section.
    fn group<'a>(&self, data: &'a Data) -> Grouped<'a> {
        let shown: Vec<&Task> = data
            .tasks()
            .iter()
            .filter(|t| self.shown(t, self.done) && self.labels.passes(t, data))
            .collect();
        let by_id = Self::by_id(&shown);
        let mut grouped = Grouped::default();
        self.seed_stages(&mut grouped);
        for task in shown {
            let parent = task
                .parent_id
                .filter(|p| by_id.get(p).is_some_and(|p| self.nests_under(task, p)));
            match parent {
                Some(parent) => grouped.children.entry(parent).or_default().push(task),
                None => grouped
                    .sections
                    .entry(self.section_of(task))
                    .or_default()
                    .push(task),
            }
        }
        grouped
    }

    /// The rows of the sections in their declared order (the days of the Upcoming view,
    /// the soonest first), each header followed by its tasks unless it is folded, and each
    /// task by its subtasks.
    fn flatten(&self, grouped: &Grouped, data: &Data) -> Vec<Row> {
        let mut keys: Vec<_> = grouped.sections.keys().copied().collect();
        keys.sort();
        // A lone section needs no header to tell it from the others, nor can it be folded
        // without one.
        let lone = keys.len() == 1;
        let mut rows = Vec::new();
        for key in keys {
            let tasks = &grouped.sections[&key];
            let collapsed = !lone && self.collapsed.contains(&(self.view, key));
            let count = grouped.count(tasks);
            if !lone {
                rows.push(self.section_row(key, count, collapsed, data));
            }
            if collapsed {
                continue;
            }
            for task in tasks {
                let folded = self.folded.contains(&task.id);
                let subtasks = match grouped.children.contains_key(&task.id) {
                    false => Subtasks::None,
                    true if folded => Subtasks::Folded,
                    true => Subtasks::Shown,
                };
                rows.push(Row::Task {
                    id: task.id,
                    depth: 0,
                    subtasks,
                });
                if subtasks == Subtasks::Shown {
                    rows.extend(grouped.subtasks(task.id).map(|child| Row::Task {
                        id: child.id,
                        depth: 1,
                        subtasks: Subtasks::None,
                    }));
                }
            }
        }
        rows
    }

    /// The header of section `key`, with the `count` of its rows.
    fn section_row(&self, key: SectionKey, count: usize, collapsed: bool, data: &Data) -> Row {
        Row::Section {
            key,
            title: self.section_title(key),
            count,
            more: match key {
                SectionKey::Completed => self.older_not_loaded(data),
                _ => 0,
            },
            collapsed,
        }
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::{ProjectKind, ProjectSummary, TaskCount};

    use super::*;
    use crate::tui::tests::fixture::{local_noon, project, task};

    const TODAY: &str = "2026-10-19";

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    /// These tests have no open task to keep on the selection.
    fn no_detail(_: RowsChanged) {}

    /// Project `p` with a task overdue, one due today with a subtask, one next week and
    /// one with no date; project `q` with one due today.
    struct Setup {
        projects: Vec<ProjectSummary>,
        tasks: Vec<Task>,
        p: ProjectId,
        q: ProjectId,
    }

    fn setup() -> Setup {
        let (p, q) = (
            project("p", ProjectKind::Git),
            project("q", ProjectKind::Git),
        );
        let (pid, qid) = (p.project.id, q.project.id);
        let today = task("today", pid, Some(TODAY), None);
        let tasks = vec![
            task("late", pid, Some("2026-10-15"), None),
            task("sub", pid, None, Some(today.id)),
            today,
            task("next", pid, Some("2026-10-24"), None),
            task("someday", pid, None, None),
            task("there", qid, Some(TODAY), None),
        ];
        Setup {
            projects: vec![p, q],
            tasks,
            p: pid,
            q: qid,
        }
    }

    impl Setup {
        fn id(&self, title: &str) -> TaskId {
            self.tasks.iter().find(|t| t.title == title).unwrap().id
        }

        /// The data with these tasks, and the list of `view` built from it.
        fn list(&self, view: View) -> (ListView, Data) {
            let mut list = ListView::new(view, day(TODAY));
            let data = self.reload(&mut list, self.tasks.clone());
            (list, data)
        }

        /// Data with `tasks` instead, and `list` rebuilt from it.
        fn reload(&self, list: &mut ListView, tasks: Vec<Task>) -> Data {
            let mut data = Data::default();
            let stale = data.replace(self.projects.clone(), tasks, TaskCount::default());
            no_detail(list.rebuild(stale, &data));
            data
        }

        /// The tasks but `titles`.
        fn without(&self, titles: &[&str]) -> Vec<Task> {
            let mut tasks = self.tasks.clone();
            tasks.retain(|t| !titles.contains(&t.title.as_str()));
            tasks
        }
    }

    /// The rows as text: `[Key]` for a header, the title indented by depth for a task.
    fn shown(list: &ListView, data: &Data) -> Vec<String> {
        list.rows()
            .iter()
            .map(|row| match row {
                Row::Section {
                    key,
                    collapsed: false,
                    ..
                } => format!("[{key:?}]"),
                Row::Section { key, .. } => format!("[{key:?} folded]"),
                Row::Task {
                    id,
                    depth,
                    subtasks,
                } => format!(
                    "{}{}{}",
                    "  ".repeat((*depth).into()),
                    data.task(*id).unwrap().title,
                    match subtasks {
                        Subtasks::None => "",
                        Subtasks::Shown => " ⏷",
                        Subtasks::Folded => " ⏵",
                    }
                ),
            })
            .collect()
    }

    fn selected(list: &ListView, data: &Data) -> String {
        shown(list, data)[list.selected()].clone()
    }

    #[test]
    fn a_view_is_shown_from_its_first_task() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        let project = [
            "[Overdue]",
            "late",
            "[Today]",
            "today ⏷",
            "  sub",
            "[Upcoming]",
            "next",
            "[NoDate]",
            "someday",
        ];
        assert_eq!(shown(&list, &data), project);
        assert_eq!(selected(&list, &data), "late");
        list.select_task(s.id("someday"), &data);

        let (changed, rows) = list.set_view(View::Today, &data);
        no_detail(rows);
        assert!(changed);
        let today = ["[Overdue]", "late", "[Today]", "today", "there"];
        assert_eq!(shown(&list, &data), today);
        assert_eq!(selected(&list, &data), "late");
        assert!(list.is_global());

        list.move_selection(2);
        let (changed, rows) = list.set_view(View::Today, &data);
        no_detail(rows);
        assert!(!changed, "the same view");
        assert_eq!(selected(&list, &data), "late", "from its first task again");
        list.check_rows(&data);
    }

    #[test]
    fn a_section_folds_in_its_view_only() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        no_detail(list.toggle_section(SectionKey::Overdue, &data));
        assert_eq!(
            shown(&list, &data)[..3],
            ["[Overdue folded]", "[Today]", "today ⏷"]
        );
        assert!(
            list.collapsed()
                .contains(&(View::Project(s.p), SectionKey::Overdue))
        );

        let (_, rows) = list.set_view(View::Today, &data);
        no_detail(rows);
        assert_eq!(shown(&list, &data)[..2], ["[Overdue]", "late"]);

        let (_, rows) = list.set_view(View::Project(s.p), &data);
        no_detail(rows);
        assert_eq!(shown(&list, &data)[0], "[Overdue folded]");
        no_detail(list.toggle_section(SectionKey::Overdue, &data));
        assert_eq!(shown(&list, &data)[..2], ["[Overdue]", "late"]);
        assert!(list.collapsed().is_empty());
    }

    #[test]
    fn a_new_day_moves_tasks_between_sections() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        list.select_task(s.id("next"), &data);
        no_detail(list.set_today(day("2026-10-24"), &data));
        let rows = shown(&list, &data);
        assert_eq!(rows[..4], ["[Overdue]", "late", "today ⏷", "  sub"]);
        assert_eq!(rows[4..6], ["[Today]", "next"]);
        assert_eq!(selected(&list, &data), "next", "the selection goes along");

        no_detail(list.set_today(day("2026-10-25"), &data));
        let rows = shown(&list, &data);
        assert_eq!(rows[..5], ["[Overdue]", "late", "today ⏷", "  sub", "next"]);
        assert_eq!(list.yesterday(), day("2026-10-24"));
    }

    #[test]
    fn a_lone_section_has_no_header_and_shows_its_tasks_even_folded() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        no_detail(list.toggle_section(SectionKey::NoDate, &data));
        let data = s.reload(&mut list, s.without(&["late", "today", "sub", "next"]));
        assert_eq!(shown(&list, &data), ["someday"]);
        let someday = list.siblings(s.id("someday")).unwrap();
        assert_eq!(someday.section, Some(SectionKey::NoDate), "for `J`/`K`");

        // With another section, the headers and the fold come back.
        let data = s.reload(&mut list, s.without(&["today", "sub", "next"]));
        assert_eq!(
            shown(&list, &data),
            ["[Overdue]", "late", "[NoDate folded]"]
        );
    }

    #[test]
    fn a_reload_keeps_the_selection_on_the_same_task_or_header() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        let mut tasks = s.tasks.clone();
        tasks.insert(0, task("new and late", s.p, Some("2026-10-01"), None));

        list.select_task(s.id("next"), &data);
        let data = s.reload(&mut list, tasks.clone());
        assert_eq!(selected(&list, &data), "next");

        let header = shown(&list, &data).iter().position(|r| r == "[NoDate]");
        list.select_row(header.unwrap());
        let data = s.reload(&mut list, s.tasks.clone());
        assert_eq!(selected(&list, &data), "[NoDate]");
    }

    #[test]
    fn a_reload_without_the_selected_task_selects_the_next_task_still_there() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        // `next` followed `sub`, which leaves with `today` and its section.
        list.select_task(s.id("sub"), &data);
        let data = s.reload(&mut list, s.without(&["today", "sub"]));
        assert_eq!(selected(&list, &data), "next");

        // Past the end, the last row.
        let data = s.reload(&mut list, s.without(&["today", "sub", "someday"]));
        assert_eq!(selected(&list, &data), "next");
    }

    #[test]
    fn a_list_that_was_empty_selects_its_first_task() {
        let s = setup();
        let mut list = ListView::new(View::Project(s.p), day(TODAY));
        let empty = s.reload(&mut list, Vec::new());
        assert_eq!(list.rows(), []);
        assert!(!list.has_selection());
        list.check_rows(&empty);
        let data = s.reload(&mut list, s.tasks.clone());
        assert_eq!(selected(&list, &data), "late");
        assert!(list.has_selection());
    }

    #[test]
    fn an_upcoming_header_of_another_year_has_its_year() {
        let s = setup();
        let mut list = ListView::new(View::Upcoming, day(TODAY));
        let mut tasks = s.tasks.clone();
        tasks.push(task("far", s.p, Some("2027-01-05"), None));
        s.reload(&mut list, tasks);
        let titles: Vec<&str> = list
            .rows()
            .iter()
            .filter_map(|row| match row {
                Row::Section { title, .. } => Some(title.as_str()),
                Row::Task { .. } => None,
            })
            .collect();
        assert_eq!(titles.last(), Some(&"Tue 5 Jan 2027"));
        assert_eq!(
            list.section_title(SectionKey::Date(day("2026-10-23"))),
            "Fri 23 Oct"
        );
    }

    #[test]
    fn a_reload_of_the_same_data_changes_nothing() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        list.move_selection(3);
        list.unselect();
        let (rows, at) = (list.rows().to_vec(), list.selected());
        let again = s.reload(&mut list, s.tasks.clone());
        assert_eq!(list.rows(), rows);
        assert_eq!(list.selected(), at);
        assert!(!list.has_selection(), "still none shown");
        assert_eq!(shown(&list, &again), shown(&list, &data));
    }

    #[test]
    fn a_view_whose_project_is_gone_moves_to_today_on_a_reload_only() {
        let s = setup();
        let gone = ProjectId::now_v7();
        let (mut list, data) = s.list(View::Project(s.q));
        // Before the data names it, a project view stays.
        let (_, rows) = list.set_view(View::Project(gone), &data);
        no_detail(rows);
        assert_eq!(list.view(), View::Project(gone));
        let data = s.reload(&mut list, s.tasks.clone());
        assert_eq!(list.view(), View::Today);
        assert_eq!(shown(&list, &data)[1], "late");
    }

    #[test]
    fn cycling_the_completed_filter_goes_through_all_four_from_today() {
        use CompletedFilter::{All, Hidden, Recent, Today};

        let s = setup();
        let mut done = task("done today", s.p, None, None);
        done.completed_at = Some(local_noon(TODAY));
        let mut tasks = s.tasks.clone();
        tasks.push(done);
        let (mut list, _) = s.list(View::Project(s.p));
        let data = s.reload(&mut list, tasks);
        assert_eq!(list.done(), Today);
        assert!(shown(&list, &data).contains(&"done today".to_string()));
        // Every one comes in turn, even those that show the same as the one before.
        let mut seen = Vec::new();
        for _ in 0..4 {
            let (next, rows) = list.cycle_done(&data);
            no_detail(rows);
            seen.push(next);
        }
        assert_eq!(seen, [Recent, All, Hidden, Today]);
        for _ in 0..3 {
            no_detail(list.cycle_done(&data).1);
        }
        assert_eq!(list.done(), Hidden);
        assert!(!shown(&list, &data).contains(&"done today".to_string()));
    }

    #[test]
    fn completed_today_has_its_own_section_after_the_open_ones() {
        let s = setup();
        let (mut list, _) = s.list(View::Project(s.p));
        let mut tasks = s.tasks.clone();
        for t in &mut tasks {
            if t.title == "sub" {
                t.completed_at = Some(local_noon(TODAY));
            }
        }
        let mut done = task("done today", s.p, None, None);
        done.completed_at = Some(local_noon(TODAY));
        tasks.push(done);
        let mut late = task("late sub", s.p, None, Some(s.id("late")));
        late.completed_at = Some(local_noon(TODAY));
        tasks.push(late);
        s.reload(&mut list, tasks);
        let headers: Vec<_> = list
            .rows()
            .iter()
            .filter_map(|row| match row {
                Row::Section { key, count, .. } => Some((*key, *count)),
                Row::Task { .. } => None,
            })
            .collect();
        assert_eq!(
            headers,
            [
                (SectionKey::Overdue, 2),
                (SectionKey::Today, 2),
                (SectionKey::Upcoming, 1),
                (SectionKey::NoDate, 1),
                (SectionKey::CompletedToday, 1),
            ]
        );
    }

    #[test]
    fn siblings_are_the_top_level_tasks_of_the_section() {
        let s = setup();
        let mut tasks = s.tasks.clone();
        tasks.push(task("whenever", s.p, None, None));
        let (mut list, _) = s.list(View::Project(s.p));
        let data = s.reload(&mut list, tasks);
        let whenever = data.tasks().iter().find(|t| t.title == "whenever").unwrap();
        let siblings = list.siblings(whenever.id).unwrap();
        assert_eq!(siblings.section, Some(SectionKey::NoDate));
        // No date shows the newest first.
        assert_eq!(siblings.ids, [whenever.id, s.id("someday")]);
        assert_eq!(siblings.at, 0);

        let today = list.siblings(s.id("today")).unwrap();
        assert_eq!(today.ids, [s.id("today")], "not its subtask");
        assert!(list.siblings(s.id("there")).is_none(), "not in the view");
    }

    #[test]
    fn the_next_page_is_near_only_within_ten_rows_of_the_end() {
        let s = setup();
        let tasks: Vec<Task> = (0..30)
            .map(|n| task(&format!("task {n}"), s.p, None, None))
            .collect();
        let mut data = Data::default();
        let older = TaskCount {
            total: 5,
            by_project: [(s.p, 5)].into(),
        };
        let mut list = ListView::new(View::Project(s.p), day(TODAY));
        no_detail(list.rebuild(data.replace(s.projects.clone(), tasks, older), &data));
        no_detail(list.set_done(CompletedFilter::All, &data));
        assert_eq!(
            list.rows().len(),
            30,
            "the tasks of a lone section, with no header"
        );

        for (row, near) in [(5, false), (19, false), (20, true), (29, true)] {
            list.select_row(row);
            assert_eq!(list.near_the_end(&data, 0), near, "row {row}");
        }
        // With the selection at the top, the last row on screen counts too.
        list.select_row(0);
        assert!(!list.near_the_end(&data, 19));
        assert!(list.near_the_end(&data, 20));
        // Nothing left on the server: nothing to load.
        let stale = data.replace(s.projects.clone(), Vec::new(), TaskCount::default());
        no_detail(list.rebuild(stale, &data));
        assert!(!list.near_the_end(&data, 0));
    }

    #[test]
    fn two_clicks_on_a_row_close_together_are_a_double_click() {
        let s = setup();
        let (mut list, _) = s.list(View::Project(s.p));
        let now = Instant::now();
        let soon = now + Duration::from_millis(100);
        let row = |i: usize| ClickTarget::Row(list.rows[i].id());
        let (first, second) = (row(1), row(2));
        assert!(!ListView::is_double(first, now, list.last_click));
        list.clicked(first, now);
        let last = list.take_click();
        assert!(ListView::is_double(first, soon, last));
        assert!(!ListView::is_double(second, soon, last));
        assert!(!ListView::is_double(first, now + DOUBLE_CLICK, last));
        assert_eq!(list.take_click(), None, "taken");
    }

    #[test]
    fn a_row_and_the_same_task_as_a_subtask_are_not_a_double_click() {
        let s = setup();
        let (list, _) = s.list(View::Project(s.p));
        let Some(&Row::Task { id, .. }) = list.rows.iter().find(|r| matches!(r, Row::Task { .. }))
        else {
            panic!("a task row");
        };
        let now = Instant::now();
        let last = Some((now, ClickTarget::Row(RowId::Task(id))));
        let soon = now + Duration::from_millis(100);
        assert!(!ListView::is_double(ClickTarget::Subtask(id), soon, last));
        let last = Some((now, ClickTarget::Subtask(id)));
        assert!(ListView::is_double(ClickTarget::Subtask(id), soon, last));
    }

    #[test]
    fn folding_a_task_hides_its_subtasks_until_it_unfolds() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        list.select_task(s.id("sub"), &data);
        no_detail(list.toggle_subtasks(s.id("today"), &data));
        assert_eq!(
            shown(&list, &data)[2..5],
            ["[Today]", "today ⏵", "[Upcoming]"]
        );
        assert_eq!(
            selected(&list, &data),
            "today ⏵",
            "the subtask hands it over"
        );
        assert!(list.folded().contains(&s.id("today")));
        list.check_rows(&data);

        no_detail(list.toggle_subtasks(s.id("today"), &data));
        assert_eq!(shown(&list, &data)[3..5], ["today ⏷", "  sub"]);
        assert_eq!(selected(&list, &data), "today ⏷");
        assert!(list.folded().is_empty());
    }

    #[test]
    fn a_fold_stays_across_views_and_reloads() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        no_detail(list.toggle_subtasks(s.id("today"), &data));
        let (_, rows) = list.set_view(View::All, &data);
        no_detail(rows);
        assert!(shown(&list, &data).contains(&"today ⏵".to_string()));
        let data = s.reload(&mut list, s.tasks.clone());
        assert!(shown(&list, &data).contains(&"today ⏵".to_string()));
        assert!(!shown(&list, &data).contains(&"  sub".to_string()));
        let today = shown(&list, &data);
        let header = today.iter().find(|r| r.starts_with("[Today"));
        assert_eq!(header.map(String::as_str), Some("[Today]"));
    }

    #[test]
    fn selecting_a_folded_subtask_unfolds_its_parent() {
        let s = setup();
        let (mut list, data) = s.list(View::Project(s.p));
        no_detail(list.toggle_subtasks(s.id("today"), &data));
        no_detail(list.select_task(s.id("sub"), &data).expect("unfolded"));
        assert_eq!(selected(&list, &data), "  sub");
        assert!(list.folded().is_empty());
        assert!(
            list.select_task(s.id("late"), &data).is_none(),
            "nothing to unfold"
        );
        assert!(
            list.select_task(s.id("there"), &data).is_none(),
            "not in the view"
        );
    }
}
