//! Where the draft of a new task goes in the list: the position the task
//! will take once it is saved, worked out from the rows, never kept.

use std::borrow::Cow;

use nudo_core::model::{ProjectId, TaskId};

use super::{Data, ListView, Row, SectionKey, Subtasks};
use crate::tui::app::{AddPlace, App, Input, InputKind, Modal, View};

/// The draft row of a new task: where it goes in the list and what it holds.
pub struct DraftRow<'a> {
    /// The index in the rows before which it is drawn.
    pub slot: usize,
    /// How deep it is: 0 for a task, its sibling's depth for a sibling of a subtask.
    pub depth: u8,
    /// The new-task input, whose text and buttons the row shows.
    pub input: &'a Input,
    /// The name of the project the task goes to; none below depth 0, where a row shows none.
    pub project: Option<Cow<'a, str>>,
    /// The task whose row this one replaces, when the input edits it; `None`
    /// when it is a new task, which is inserted among the rows.
    pub editing: Option<TaskId>,
}

impl App {
    /// The draft row of the new task being typed in the list, or of the task being edited
    /// in place, if there is one: with the
    /// input open, or under the labels popup. A task goes where it will appear, a sibling of
    /// a subtask under its parent. Its place is worked out from the rows at every call, so a
    /// reload that moves them moves it.
    pub(in crate::tui) fn list_draft(&self) -> Option<DraftRow<'_>> {
        let (Modal::Input(input) | Modal::AddLabels { input, .. }) = &self.modal else {
            return None;
        };
        if let InputKind::Edit { id, .. } = &input.kind {
            let (slot, depth) = self.list.row_of(*id)?;
            return Some(DraftRow {
                slot,
                depth,
                input,
                project: self.add_target_name(input).filter(|_| depth == 0),
                editing: Some(*id),
            });
        }
        let InputKind::Add {
            project,
            parent,
            due_today,
            place: AddPlace::List,
            ..
        } = &input.kind
        else {
            return None;
        };
        let target = project.or(self.inbox());
        let (slot, depth) = match parent {
            Some(parent) => self
                .list
                .sibling_draft_slot(&self.data, *parent, target, *due_today),
            None => (self.list.draft_slot(&self.data, target, *due_today), 0),
        };
        Some(DraftRow {
            slot,
            depth,
            input,
            project: self.add_target_name(input).filter(|_| depth == 0),
            editing: None,
        })
    }
}

impl ListView {
    /// The index and depth of the row of a task, if the view lists it.
    fn row_of(&self, id: TaskId) -> Option<(usize, u8)> {
        self.rows
            .iter()
            .enumerate()
            .find_map(|(at, row)| match row {
                Row::Task { id: t, depth, .. } if *t == id => Some((at, *depth)),
                _ => None,
            })
    }

    /// The index in the rows before which the draft of a new top-level task of `project`
    /// goes: where the task will appear. A task with no date (or due today, if `due_today`)
    /// goes where `Grouped::sort` and the server's order put it; if its section is folded,
    /// under its header; if it has no section yet, where the section would go, and the
    /// header only comes when the task is saved. A view that will not show the task (the
    /// upcoming one, the factory, a search or a label filter) has it at the end of the open
    /// ones.
    pub(in crate::tui) fn draft_slot(
        &self,
        data: &Data,
        project: Option<ProjectId>,
        due_today: bool,
    ) -> usize {
        if !self.shows_new_tasks(data) {
            return self.end_of_open();
        }
        let section = if due_today {
            SectionKey::Today
        } else {
            SectionKey::NoDate
        };
        let rows = &self.rows;
        let is_header = |row: &Row, key: Option<SectionKey>| matches!(row, Row::Section { key: k, .. } if key.is_none_or(|key| key == *k));
        let Some(header) = rows.iter().position(|r| is_header(r, Some(section))) else {
            return match self.lone {
                Some(key) if key == section => {
                    self.in_section(data, 0..rows.len(), section, project)
                }
                Some(key) if key > section => 0,
                Some(_) => rows.len(),
                None => rows
                    .iter()
                    .position(|r| matches!(r, Row::Section { key, .. } if *key > section))
                    .unwrap_or(rows.len()),
            };
        };
        if matches!(
            rows[header],
            Row::Section {
                collapsed: true,
                ..
            }
        ) {
            return header + 1;
        }
        let end = rows[header + 1..]
            .iter()
            .position(|r| is_header(r, None))
            .map_or(rows.len(), |n| header + 1 + n);
        self.in_section(data, header + 1..end, section, project)
    }

    /// Whether the view will show a task as it is saved: not the upcoming one, the factory,
    /// a search or a label filter.
    fn shows_new_tasks(&self, data: &Data) -> bool {
        self.view != View::Upcoming
            && !self.factory()
            && self.shown_results(data).is_none()
            && self.labels.is_empty()
    }

    /// The index in the rows before which the draft of a new subtask of `parent` goes, and
    /// its depth: under its parent, after the tree of the last open subtask and before the
    /// completed ones, as the server's order and `Grouped` put it; right below a folded parent. If the
    /// view will not show the task, or the parent is not among its rows (so the subtask is
    /// drawn apart from it), the draft goes where a top-level task of `project` would, at
    /// depth 0.
    pub(in crate::tui) fn sibling_draft_slot(
        &self,
        data: &Data,
        parent: TaskId,
        project: Option<ProjectId>,
        due_today: bool,
    ) -> (usize, u8) {
        let rows = &self.rows;
        let found = rows.iter().enumerate().find_map(|(at, r)| match r {
            Row::Task {
                id,
                depth: depth @ 0..=1,
                subtasks,
            } if *id == parent => Some((at, depth + 1, *subtasks)),
            _ => None,
        });
        let Some((at, child, subtasks)) = found.filter(|_| self.shows_new_tasks(data)) else {
            return (self.draft_slot(data, project, due_today), 0);
        };
        if subtasks == Subtasks::Folded {
            return (at + 1, child);
        }
        let below = rows[at + 1..].iter().map_while(|row| match row {
            Row::Task { id, depth, .. } => {
                let done = data.task(*id).is_some_and(|t| t.completed_at.is_some());
                Some((*depth, done))
            }
            Row::Section { .. } => None,
        });
        (at + 1 + siblings_end(below, child), child)
    }

    /// The index in `range`, the rows of `section`, where a new task of `project` goes
    /// among its top-level tasks: first of its project in No date, whose projects come in
    /// reverse order, and after the last of it in Today, which keeps the server's.
    fn in_section(
        &self,
        data: &Data,
        range: std::ops::Range<usize>,
        section: SectionKey,
        project: Option<ProjectId>,
    ) -> usize {
        let Some(project) = project else {
            return if section == SectionKey::NoDate {
                range.start
            } else {
                range.end
            };
        };
        let before = |task_project: ProjectId| match section {
            SectionKey::NoDate => task_project <= project,
            _ => task_project > project,
        };
        range
            .clone()
            .find(|&i| match &self.rows[i] {
                Row::Task { id, depth: 0, .. } => {
                    data.task(*id).is_some_and(|t| before(t.project_id))
                }
                _ => false,
            })
            .unwrap_or(range.end)
    }

    /// The end of the open part of the list: before the first section of completed tasks.
    fn end_of_open(&self) -> usize {
        let done = |key: SectionKey| {
            matches!(
                key,
                SectionKey::CompletedToday
                    | SectionKey::Yesterday
                    | SectionKey::Completed
                    | SectionKey::CompletedResults
                    | SectionKey::FactoryDone
            )
        };
        if let Some(key) = self.lone {
            return if done(key) { 0 } else { self.rows.len() };
        }
        (self.rows.iter())
            .position(|r| matches!(r, Row::Section { key, .. } if done(*key)))
            .unwrap_or(self.rows.len())
    }
}

/// How many of `below`, the rows under a parent as (depth, completed), go before the draft of
/// its new subtask, at depth `child`: what is under it up to its first completed subtask.
pub(in crate::tui) fn siblings_end(below: impl Iterator<Item = (u8, bool)>, child: u8) -> usize {
    below
        .take_while(|&(depth, done)| depth > child || (depth == child && !done))
        .count()
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use nudo_core::model::{ProjectKind, ProjectSummary, Task, TaskCount};

    use super::*;
    use crate::tui::tests::fixture::{local_noon, project, task};

    const TODAY: &str = "2026-10-19";

    /// A list of `view` built from `tasks` of the projects `p` and `q`, `p` the lesser.
    struct Lists {
        p: ProjectId,
        q: ProjectId,
        list: ListView,
        data: Data,
    }

    fn lists(view: Option<View>, tasks: impl FnOnce(ProjectId, ProjectId) -> Vec<Task>) -> Lists {
        let (p, q) = (
            project("p", ProjectKind::Git),
            project("q", ProjectKind::Git),
        );
        let (pid, qid) = (p.project.id, q.project.id);
        assert!(pid < qid);
        let projects: Vec<ProjectSummary> = vec![p, q];
        let today: NaiveDate = TODAY.parse().unwrap();
        let mut list = ListView::new(view.unwrap_or(View::Project(pid)), today);
        let mut data = Data::default();
        let stale = data.replace(projects, tasks(pid, qid), TaskCount::default());
        drop(list.rebuild(stale, &data));
        Lists {
            p: pid,
            q: qid,
            list,
            data,
        }
    }

    impl Lists {
        /// The index of the row of the task or header called `title`.
        fn at(&self, title: &str) -> usize {
            self.list
                .rows()
                .iter()
                .position(|row| match row {
                    Row::Task { id, .. } => self.data.task(*id).unwrap().title == title,
                    Row::Section { key, .. } => format!("{key:?}") == title,
                })
                .unwrap_or_else(|| panic!("no {title} in {:?}", self.list.rows()))
        }

        fn slot(&self, project: ProjectId, due_today: bool) -> usize {
            self.list.draft_slot(&self.data, Some(project), due_today)
        }
    }

    #[test]
    fn the_draft_goes_first_in_no_date_in_a_project() {
        let l = lists(None, |p, _| {
            vec![
                task("late", p, Some("2026-10-15"), None),
                task("old", p, None, None),
                task("newer", p, None, None),
            ]
        });
        // The server puts the new task last, and No date shows the last one first.
        assert_eq!(l.at("newer"), l.at("NoDate") + 1);
        assert_eq!(l.slot(l.p, false), l.at("newer"));
    }

    #[test]
    fn in_every_project_the_draft_goes_first_among_its_project_in_no_date() {
        let l = lists(Some(View::All), |p, q| {
            vec![
                task("p1", p, None, None),
                task("p2", p, None, None),
                task("q1", q, None, None),
                task("q2", q, None, None),
            ]
        });
        // The projects come in reverse order: q's tasks first, each project's last first.
        let rows: Vec<usize> = ["q2", "q1", "p2", "p1"].map(|t| l.at(t)).to_vec();
        assert!(rows.windows(2).all(|w| w[0] < w[1]), "{rows:?}");
        assert_eq!(l.slot(l.q, false), l.at("q2"));
        assert_eq!(l.slot(l.p, false), l.at("p2"));
    }

    #[test]
    fn in_today_the_draft_goes_after_the_last_task_of_its_project() {
        let l = lists(Some(View::Today), |p, q| {
            vec![
                task("p1", p, Some(TODAY), None),
                task("p2", p, Some(TODAY), None),
                task("q1", q, Some(TODAY), None),
            ]
        });
        assert_eq!(l.slot(l.p, true), l.at("q1"));
        assert_eq!(l.slot(l.q, true), l.list.rows().len());
    }

    #[test]
    fn a_subtask_never_splits_the_draft_from_its_parent() {
        let l = lists(Some(View::Today), |p, q| {
            let parent = task("p1", p, Some(TODAY), None);
            let child = task("child", p, Some(TODAY), Some(parent.id));
            vec![parent, child, task("q1", q, Some(TODAY), None)]
        });
        assert_eq!(l.slot(l.p, true), l.at("q1"));
        assert!(l.at("child") < l.slot(l.p, true));
    }

    #[test]
    fn without_no_date_the_draft_goes_before_the_completed_sections() {
        let l = lists(None, |p, _| {
            let mut done = task("done", p, None, None);
            done.completed_at = Some(local_noon(TODAY));
            vec![task("late", p, Some("2026-10-15"), None), done]
        });
        assert_eq!(l.slot(l.p, false), l.at("CompletedToday"));
        // Without Today either, Today goes there too.
        assert_eq!(l.slot(l.p, true), l.at("CompletedToday"));
    }

    #[test]
    fn a_lone_completed_list_puts_the_draft_first() {
        let l = lists(None, |p, _| {
            let mut done = task("done", p, None, None);
            done.completed_at = Some(local_noon(TODAY));
            vec![done]
        });
        assert_eq!(l.list.rows().len(), 1, "no header");
        assert_eq!(l.slot(l.p, false), 0);
    }

    #[test]
    fn a_lone_section_before_the_task_puts_the_draft_after_it() {
        let l = lists(None, |p, _| vec![task("late", p, Some("2026-10-15"), None)]);
        assert_eq!(l.slot(l.p, false), 1);
    }

    #[test]
    fn an_empty_list_puts_the_draft_first() {
        let l = lists(None, |_, _| Vec::new());
        assert_eq!(l.slot(l.p, false), 0);
    }

    #[test]
    fn a_folded_no_date_puts_the_draft_under_its_header() {
        let mut l = lists(None, |p, _| {
            vec![
                task("late", p, Some("2026-10-15"), None),
                task("someday", p, None, None),
            ]
        });
        drop(l.list.toggle_section(SectionKey::NoDate, &l.data));
        assert_eq!(l.slot(l.p, false), l.at("NoDate") + 1);
    }

    #[test]
    fn a_view_that_will_not_show_the_task_drafts_at_the_end_of_the_open_ones() {
        let l = lists(Some(View::Upcoming), |p, _| {
            vec![
                task("soon", p, Some("2026-10-21"), None),
                task("later", p, Some("2026-10-24"), None),
            ]
        });
        assert_eq!(l.slot(l.p, false), l.list.rows().len());
    }

    /// A parent "dad" of project `p` with the `open` and the `done` subtasks, in `view`.
    fn family(view: Option<View>, done: &[&str], open: &[&str]) -> (Lists, TaskId) {
        let mut dad = None;
        let l = lists(view, |p, _| {
            let parent = task("dad", p, Some(TODAY), None);
            dad = Some(parent.id);
            let mut tasks = vec![parent.clone()];
            for title in open {
                tasks.push(task(title, p, Some(TODAY), Some(parent.id)));
            }
            for title in done {
                let mut t = task(title, p, Some(TODAY), Some(parent.id));
                t.completed_at = Some(local_noon(TODAY));
                tasks.push(t);
            }
            tasks
        });
        (l, dad.unwrap())
    }

    impl Lists {
        fn sibling(&self, dad: TaskId, due_today: bool) -> (usize, u8) {
            self.list
                .sibling_draft_slot(&self.data, dad, Some(self.p), due_today)
        }
    }

    #[test]
    fn a_sibling_goes_after_the_last_open_one() {
        let (l, dad) = family(Some(View::Today), &[], &["a", "b"]);
        assert_eq!(l.sibling(dad, true), (l.at("b") + 1, 1));
    }

    #[test]
    fn a_sibling_goes_before_the_completed_ones() {
        let (l, dad) = family(Some(View::Today), &["z"], &["a", "b"]);
        assert_eq!(l.sibling(dad, true), (l.at("z"), 1));
        assert_eq!(l.at("z"), l.at("b") + 1);
    }

    #[test]
    fn a_sibling_goes_first_when_all_are_completed() {
        let (l, dad) = family(Some(View::Today), &["z"], &[]);
        assert_eq!(l.sibling(dad, true), (l.at("dad") + 1, 1));
    }

    #[test]
    fn a_sibling_of_a_folded_parent_goes_right_below_it() {
        let (mut l, dad) = family(Some(View::Today), &[], &["a", "b"]);
        drop(l.list.toggle_subtasks(dad, &l.data));
        assert_eq!(l.sibling(dad, true), (l.at("dad") + 1, 1));
    }

    #[test]
    fn a_sibling_of_a_parent_out_of_the_view_goes_where_a_parent_would() {
        let (l, _) = family(Some(View::Today), &[], &["a"]);
        let stranger = TaskId::now_v7();
        assert_eq!(
            l.sibling(stranger, true),
            (l.list.draft_slot(&l.data, Some(l.p), true), 0)
        );
        // A view that will not show it, either.
        let (l, dad2) = family(Some(View::Upcoming), &[], &["a"]);
        assert_eq!(
            l.sibling(dad2, false),
            (l.list.draft_slot(&l.data, Some(l.p), false), 0)
        );
    }
}
