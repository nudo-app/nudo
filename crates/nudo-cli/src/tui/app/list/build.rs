//! Building the rows of the list: which section each task goes to, the sections' titles and
//! the rows of a view or of a search's results, in the order they are shown.

use std::cmp::Reverse;

use chrono::{Datelike, Days};
use nudo_core::model::Task;

use super::grouped::Grouped;
use super::{ListView, Row, SectionKey, Subtasks};
use crate::tui::app::View;
use crate::tui::app::data::{Data, Results};
use crate::tui::shared::dates;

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

    /// The rows, and the section of all of them when it is the only one.
    pub(super) fn build_rows(&self, data: &Data) -> (Vec<Row>, Option<SectionKey>) {
        if let Some(results) = self.shown_results(data) {
            return (self.result_rows(results, data), None);
        }
        let mut grouped = self.group(data);
        grouped.sort();
        // The factory's headers always show, even with a single section.
        let lone = match grouped.sections.keys().collect::<Vec<_>>()[..] {
            [key] if !self.factory() => Some(*key),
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
    /// task by its subtasks.
    fn flatten(&self, grouped: &Grouped, data: &Data) -> Vec<Row> {
        let mut keys: Vec<_> = grouped.sections.keys().copied().collect();
        keys.sort();
        // A lone section needs no header to tell it from the others, nor can it be folded
        // without one. The factory's sections always have theirs (ADR 0164).
        let lone = keys.len() == 1 && !self.factory();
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
