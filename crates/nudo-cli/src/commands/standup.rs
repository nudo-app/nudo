//! `nudo standup`: what was done yesterday, what is on today and what comes tomorrow.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use chrono::{Days, Local, NaiveDate, TimeZone};
use nudo_core::model::{ProjectId, StatusFilter, Task, TaskFilter, TaskId};
use serde::Serialize;

use super::Ctx;
use crate::cli::StandupArgs;
use crate::error::Result;
use crate::output::{self, JsonOutput};

/// The three sections of a standup. Serialized as is for `--json`: CLI output, not an
/// API wire type.
#[derive(Debug, Serialize)]
pub(crate) struct Standup {
    pub(crate) yesterday: Yesterday,
    pub(crate) today: Today,
    pub(crate) tomorrow: Tomorrow,
    /// Title of every task fetched, so a subtask's line can name its parent.
    #[serde(skip)]
    pub(crate) titles: HashMap<TaskId, String>,
}

impl JsonOutput for Standup {}

#[derive(Debug, Serialize)]
pub(crate) struct Yesterday {
    pub(crate) date: NaiveDate,
    /// Completed yesterday, oldest first.
    pub(crate) completed: Vec<Task>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Today {
    pub(crate) date: NaiveDate,
    /// Completed today, oldest first.
    pub(crate) completed: Vec<Task>,
    /// Open and due before today, oldest due date first.
    pub(crate) overdue: Vec<Task>,
    /// Open and due today.
    pub(crate) due: Vec<Task>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Tomorrow {
    pub(crate) date: NaiveDate,
    /// Open and due tomorrow.
    pub(crate) due: Vec<Task>,
}

impl Ctx<'_> {
    /// Every project when no project is named; otherwise only those, by name or id.
    pub(crate) fn standup(&self, args: &StandupArgs) -> Result<()> {
        let mut wanted: Vec<ProjectId> = Vec::new();
        for name in &args.projects {
            let id = self.find_project(name)?.id;
            if !wanted.contains(&id) {
                wanted.push(id);
            }
        }
        let yesterday = self.today - Days::new(1);
        // The client's midnight, as in the TUI's load; `earliest` covers a DST gap.
        let since = yesterday
            .and_hms_opt(0, 0, 0)
            .and_then(|t| t.and_local_timezone(Local).earliest())
            .map(|t| t.to_utc());
        let tasks = self.client.tasks(&TaskFilter {
            status: StatusFilter::All,
            completed_since: since,
            ..Default::default()
        })?;
        let tasks: Vec<Task> = if wanted.is_empty() {
            tasks
        } else {
            tasks
                .into_iter()
                .filter(|t| wanted.contains(&t.project_id))
                .collect()
        };
        let names = self.project_names()?;
        let standup = sections(tasks, self.today, &Local, &names);
        // With one project, its name in front of every task would only repeat the argument.
        let tagged = (wanted.len() != 1).then_some(&names);
        self.emit(&standup, || {
            output::standup(&standup, self.today, tagged, &self.style)
        });
        Ok(())
    }
}

/// Sorts `tasks` into the standup's lists, by the dates they have in time zone `tz`, where
/// it is `today`. Tasks that fit no list (no date, due later, done earlier) are left out.
pub(crate) fn sections<Tz: TimeZone>(
    tasks: Vec<Task>,
    today: NaiveDate,
    tz: &Tz,
    names: &HashMap<ProjectId, String>,
) -> Standup {
    let yesterday = today - Days::new(1);
    let tomorrow = today + Days::new(1);
    let titles = tasks.iter().map(|t| (t.id, t.title.clone())).collect();
    let (mut done_yesterday, mut done_today) = (Vec::new(), Vec::new());
    let (mut overdue, mut due_today, mut due_tomorrow) = (Vec::new(), Vec::new(), Vec::new());
    for task in tasks {
        match (task.completed_at, task.due_date) {
            (Some(at), _) => {
                let day = at.with_timezone(tz).date_naive();
                if day == yesterday {
                    done_yesterday.push(task);
                } else if day == today {
                    done_today.push(task);
                }
            }
            (None, Some(due)) if due < today => overdue.push(task),
            (None, Some(due)) if due == today => due_today.push(task),
            (None, Some(due)) if due == tomorrow => due_tomorrow.push(task),
            _ => {}
        }
    }

    let project = |t: &Task| {
        names
            .get(&t.project_id)
            .map(|n| n.to_lowercase())
            .unwrap_or_default()
    };
    let by_project = |a: &Task, b: &Task| {
        project(a)
            .cmp(&project(b))
            .then(a.project_id.cmp(&b.project_id))
    };
    let by_position = |a: &Task, b: &Task| a.position.total_cmp(&b.position);
    let by_completion =
        |a: &Task, b: &Task| a.completed_at.cmp(&b.completed_at).then(by_position(a, b));
    let by_due = |a: &Task, b: &Task| {
        a.due_date
            .cmp(&b.due_date)
            .then(by_project(a, b))
            .then(by_position(a, b))
    };
    let by_project_position = |a: &Task, b: &Task| by_project(a, b).then(by_position(a, b));

    Standup {
        yesterday: Yesterday {
            date: yesterday,
            completed: ordered(done_yesterday, by_completion),
        },
        today: Today {
            date: today,
            completed: ordered(done_today, by_completion),
            overdue: ordered(overdue, by_due),
            due: ordered(due_today, by_project_position),
        },
        tomorrow: Tomorrow {
            date: tomorrow,
            due: ordered(due_tomorrow, by_project_position),
        },
        titles,
    }
}

/// `tasks` sorted by `cmp`, with every subtask moved right after its parent when the parent
/// is in the list too.
fn ordered(mut tasks: Vec<Task>, cmp: impl Fn(&Task, &Task) -> Ordering) -> Vec<Task> {
    tasks.sort_by(|a, b| cmp(a, b));
    let ids: HashSet<TaskId> = tasks.iter().map(|t| t.id).collect();
    let mut out = Vec::with_capacity(tasks.len());
    for task in tasks
        .iter()
        .filter(|t| t.parent_id.is_none_or(|p| !ids.contains(&p)))
    {
        push_with_children(task, &tasks, &mut out);
    }
    out
}

fn push_with_children(task: &Task, all: &[Task], out: &mut Vec<Task>) {
    out.push(task.clone());
    for child in all.iter().filter(|t| t.parent_id == Some(task.id)) {
        push_with_children(child, all, out);
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, FixedOffset, Utc};

    use super::*;

    fn task(title: &str, project: ProjectId, position: f64) -> Task {
        Task {
            id: TaskId::now_v7(),
            project_id: project,
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: None,
            completed_at: None,
            position,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
            labels: Vec::new(),
        }
    }

    fn date(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn at(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().to_utc()
    }

    fn titles(tasks: &[Task]) -> Vec<&str> {
        tasks.iter().map(|t| t.title.as_str()).collect()
    }

    #[test]
    fn sorts_tasks_by_their_dates_in_the_given_time_zone() {
        let p = ProjectId::now_v7();
        let names = HashMap::from([(p, "p".to_string())]);
        let plus_two = FixedOffset::east_opt(2 * 3600).unwrap();
        let today = date("2026-11-08");
        let done = |title: &str, when: &str| Task {
            completed_at: Some(at(when)),
            ..task(title, p, 1.0)
        };
        let due = |title: &str, day: &str| Task {
            due_date: Some(date(day)),
            ..task(title, p, 1.0)
        };
        let tasks = vec![
            done("too old", "2026-11-06T21:59:59Z"),
            done("late yesterday", "2026-11-07T21:59:59Z"),
            done("early yesterday", "2026-11-06T22:00:00Z"),
            done("today", "2026-11-07T22:00:00Z"),
            Task {
                due_date: Some(today),
                ..done("done and due", "2026-11-08T10:00:00Z")
            },
            due("older", "2026-11-01"),
            due("recent", "2026-11-07"),
            due("due today", "2026-11-08"),
            due("due tomorrow", "2026-11-09"),
            due("later", "2026-11-10"),
            task("no date", p, 1.0),
        ];
        let s = sections(tasks, today, &plus_two, &names);
        assert_eq!(s.yesterday.date, date("2026-11-07"));
        assert_eq!(s.tomorrow.date, date("2026-11-09"));
        assert_eq!(
            titles(&s.yesterday.completed),
            ["early yesterday", "late yesterday"]
        );
        assert_eq!(titles(&s.today.completed), ["today", "done and due"]);
        assert_eq!(titles(&s.today.overdue), ["older", "recent"]);
        assert_eq!(titles(&s.today.due), ["due today"]);
        assert_eq!(titles(&s.tomorrow.due), ["due tomorrow"]);
    }

    #[test]
    fn groups_by_project_and_puts_subtasks_after_their_parent() {
        let (a, b) = (ProjectId::now_v7(), ProjectId::now_v7());
        let names = HashMap::from([(a, "Alpha".to_string()), (b, "beta".to_string())]);
        let today = date("2026-11-08");
        let due = |title: &str, project, position| Task {
            due_date: Some(today),
            ..task(title, project, position)
        };
        let parent = due("parent", a, 2.0);
        let child = Task {
            parent_id: Some(parent.id),
            ..due("child", a, 0.5)
        };
        let tasks = vec![
            due("b first", b, 1.0),
            child,
            due("a first", a, 1.0),
            parent,
        ];
        let s = sections(tasks, today, &Utc, &names);
        assert_eq!(
            titles(&s.today.due),
            ["a first", "parent", "child", "b first"]
        );
        assert_eq!(s.titles.len(), 4);
    }
}
