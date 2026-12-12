//! Where the draft of a new task goes in the list (ADR 0138): the position the task will
//! take once it is saved, worked out from the rows, never kept.

use std::borrow::Cow;

use nudo_core::model::ProjectId;

use super::{Data, ListView, Row, SectionKey};
use crate::tui::app::{App, Input, InputKind, Modal, View};

/// The draft row of a new task: where it goes in the list and what it holds.
pub struct DraftRow<'a> {
    /// The index in the rows before which it is drawn.
    pub slot: usize,
    /// The new-task input, whose text and buttons the row shows.
    pub input: &'a Input,
    /// The name of the project the task goes to.
    pub project: Option<Cow<'a, str>>,
}

impl App {
    /// The draft row of the new top-level task being typed, if there is one: with the
    /// input open, or under the labels popup. Its place is worked out from the rows at every
    /// call, so a reload that moves them moves it.
    pub(in crate::tui) fn add_draft(&self) -> Option<DraftRow<'_>> {
        let (Modal::Input(input) | Modal::AddLabels { input, .. }) = &self.modal else {
            return None;
        };
        let InputKind::Add {
            project,
            parent: None,
            due_today,
            ..
        } = &input.kind
        else {
            return None;
        };
        let target = project.or(self.inbox());
        Some(DraftRow {
            slot: self.list.draft_slot(&self.data, target, *due_today),
            input,
            project: self.add_target_name(input),
        })
    }
}

impl ListView {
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
        let shows = self.view != View::Upcoming
            && !self.factory()
            && self.shown_results(data).is_none()
            && self.labels.is_empty();
        if !shows {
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
}
