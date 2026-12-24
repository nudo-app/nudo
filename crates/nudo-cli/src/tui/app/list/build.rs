//! Building the rows of the list: which section each task goes to, the sections' titles and
//! the rows of a view or of a search's results, in the order they are shown.

use std::cmp::Reverse;
use std::collections::HashMap;

use chrono::{Datelike, Days};
use nudo_core::model::{StageId, Task, TaskId};

use super::grouped::Grouped;
use super::{ListView, Row, SectionKey, Subtasks};
use crate::tui::app::View;
use crate::tui::app::data::{Data, Results};
use crate::tui::shared::dates;

/// The visual depth of the deepest rows: what is under them is only counted, on their marker.
const DEEPEST: u8 = 2;

/// The rows of the list, and what they were built with.
#[derive(Default)]
pub(super) struct Built {
    pub(super) rows: Vec<Row>,
    /// The section of all of them when it is the only one.
    pub(super) lone: Option<SectionKey>,
    /// The tasks too deep for a row, each with the row whose marker counts it.
    pub(super) below: HashMap<TaskId, TaskId>,
}

/// Where the tree walk of [`ListView::push_tree`] puts a task.
#[derive(Clone, Copy)]
enum Place {
    /// A row at this depth.
    Row(u8),
    /// Under a folded task or a folded section: only counted in the section.
    Folded,
    /// Too deep: counted on the marker of the row at this index.
    Below(usize, TaskId),
}

impl ListView {
    pub(super) fn section_of(&self, task: &Task) -> SectionKey {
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

    pub(super) fn section_title(&self, key: SectionKey) -> String {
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
    pub(in crate::tui::app) fn shown_results<'a>(&self, data: &'a Data) -> Option<&'a Results> {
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

    pub(super) fn build_rows(&self, data: &Data) -> Built {
        if let Some(results) = self.shown_results(data) {
            return Built {
                rows: self.result_rows(results, data),
                ..Built::default()
            };
        }
        let mut grouped = self.group(data);
        grouped.sort();
        // The factory's headers always show, even with a single section.
        let lone = match grouped.sections.keys().collect::<Vec<_>>()[..] {
            [key] if !self.factory() => Some(*key),
            _ => None,
        };
        Built {
            lone,
            ..self.flatten(&grouped, data)
        }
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
        self.seed_done(&mut grouped);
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
    /// task by the tree under it.
    fn flatten(&self, grouped: &Grouped, data: &Data) -> Built {
        let mut keys: Vec<_> = grouped.sections.keys().copied().collect();
        keys.sort();
        // A lone section needs no header to tell it from the others, nor can it be folded
        // without one. The factory's sections always have theirs.
        let lone = keys.len() == 1 && !self.factory();
        let mut built = Built::default();
        for key in keys {
            let tasks = &grouped.sections[&key];
            let collapsed = !lone && self.collapsed.contains(&(self.view, key));
            let header = (!lone).then_some(built.rows.len());
            if !lone {
                built.rows.push(self.section_row(key, 0, collapsed, data));
            }
            let place = if collapsed {
                Place::Folded
            } else {
                Place::Row(0)
            };
            let mut total = 0;
            for task in tasks {
                total += self.push_tree(grouped, (task, place), &mut built);
            }
            if let Some(Row::Section { count, .. }) = header.map(|i| &mut built.rows[i]) {
                *count = total;
            }
        }
        built
    }

    /// Adds `root` and the tasks under it, in tree order, and returns how many they are.
    /// It keeps its own stack, as the tree can be as deep as the data says.
    fn push_tree(&self, grouped: &Grouped, root: (&Task, Place), built: &mut Built) -> usize {
        let mut stack = vec![root];
        let mut total = 0;
        while let Some((task, place)) = stack.pop() {
            total += 1;
            let children = grouped.children.get(&task.id);
            let under = match place {
                Place::Row(depth) => {
                    let at = built.rows.len();
                    let folds = depth < DEEPEST && children.is_some();
                    let folded = folds && self.folded.contains(&task.id);
                    built.rows.push(Row::Task {
                        id: task.id,
                        depth,
                        subtasks: match (folds, folded) {
                            (false, _) => Subtasks::None,
                            (true, false) => Subtasks::Shown,
                            (true, true) => Subtasks::Folded,
                        },
                    });
                    match (folded, depth < DEEPEST) {
                        (true, _) => Place::Folded,
                        (false, true) => Place::Row(depth + 1),
                        (false, false) => Place::Below(at, task.id),
                    }
                }
                Place::Folded => Place::Folded,
                Place::Below(row, id) => {
                    built.below.insert(task.id, id);
                    self.count_below(task, &mut built.rows[row]);
                    place
                }
            };
            let children = children.into_iter().flatten().rev();
            stack.extend(children.map(|child| (*child, under)));
        }
        total
    }

    /// Counts a task too deep for a row on the marker of `row`, if it is open.
    fn count_below(&self, task: &Task, row: &mut Row) {
        let Row::Task { subtasks, .. } = row else {
            return;
        };
        if task.is_completed() {
            return;
        }
        let (open, overdue, waiting) = match *subtasks {
            Subtasks::Below {
                open,
                overdue,
                waiting,
            } => (open, overdue, waiting),
            _ => (0, false, false),
        };
        *subtasks = Subtasks::Below {
            open: open + 1,
            overdue: overdue || task.due_date.is_some_and(|due| due < self.today),
            waiting: waiting || task.stage == Some(StageId::NEEDS_INPUT),
        };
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
