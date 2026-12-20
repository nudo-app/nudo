//! `nudo standup`: what was done yesterday (Friday and the weekend, on a Monday), what is on
//! today and what comes tomorrow.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use chrono::{Datelike, Days, Local, NaiveDate, TimeZone, Weekday};
use nudo_core::model::{ProjectId, StatusFilter, Task, TaskFilter, TaskId};
use serde::Serialize;

use super::Ctx;
use crate::cli::StandupArgs;
use crate::error::Result;
use crate::output::{self, JsonOutput, Render};

/// The sections of a standup. Serialized as is for `--json`: CLI output, not an
/// API wire type.
#[derive(Debug, Serialize)]
pub(crate) struct Standup {
    /// The previous working day: the day before, except on a Monday, when it is Friday.
    pub(crate) yesterday: Yesterday,
    /// Saturday and Sunday, only on a Monday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) weekend: Option<Weekend>,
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
pub(crate) struct Weekend {
    pub(crate) from: NaiveDate,
    pub(crate) to: NaiveDate,
    /// Completed on Saturday or Sunday, oldest first.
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
        let today = args
            .date
            .as_deref()
            .map(|d| self.parse_due(d))
            .transpose()?
            .unwrap_or(self.today);
        // The client's midnight, as in the TUI's load; `earliest` covers a DST gap.
        let since = nudo_core::due::start_of_day(previous_workday(today), &Local);
        let tasks = self.client.tasks(&TaskFilter {
            status: StatusFilter::All,
            // The filter takes one project; with several, they are filtered below.
            project_id: (wanted.len() == 1).then(|| wanted[0]),
            completed_since: Some(since),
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
        let standup = sections(tasks, today, &Local, &names);
        // With one project, its name in front of every task would only repeat the argument.
        let tagged = (wanted.len() != 1).then_some(&names);
        let stages = self.all_stage_names()?;
        self.emit(&standup, || {
            let render = Render {
                today,
                ..self.render(&stages)
            };
            output::standup(&standup, tagged, &render)
        })
    }
}

/// The day "yesterday" stands for on `today`: the day before, or Friday on a Monday.
pub(crate) fn previous_workday(today: NaiveDate) -> NaiveDate {
    let back = if today.weekday() == Weekday::Mon {
        3
    } else {
        1
    };
    today - Days::new(back)
}

/// Sorts `tasks` into the standup's lists, by the dates they have in time zone `tz`, where
/// it is `today`. Tasks that fit no list (no date, due later, done earlier) are left out.
pub(crate) fn sections<Tz: TimeZone>(
    tasks: Vec<Task>,
    today: NaiveDate,
    tz: &Tz,
    names: &HashMap<ProjectId, String>,
) -> Standup {
    let yesterday = previous_workday(today);
    let tomorrow = today + Days::new(1);
    let titles = tasks.iter().map(|t| (t.id, t.title.clone())).collect();
    let (mut done_yesterday, mut done_weekend) = (Vec::new(), Vec::new());
    let mut done_today = Vec::new();
    let (mut overdue, mut due_today, mut due_tomorrow) = (Vec::new(), Vec::new(), Vec::new());
    for task in tasks {
        match (task.completed_at, task.due_date) {
            (Some(at), _) => match at.with_timezone(tz).date_naive() {
                day if day == yesterday => done_yesterday.push(task),
                day if day == today => done_today.push(task),
                day if yesterday < day && day < today => done_weekend.push(task),
                _ => {}
            },
            (None, Some(due)) if due < today => overdue.push(task),
            (None, Some(due)) if due == today => due_today.push(task),
            (None, Some(due)) if due == tomorrow => due_tomorrow.push(task),
            _ => {}
        }
    }

    let lower: HashMap<ProjectId, String> = names
        .iter()
        .map(|(id, n)| (*id, n.to_lowercase()))
        .collect();
    let project = |t: &Task| lower.get(&t.project_id).map_or("", String::as_str);
    let by_project = |a: &Task, b: &Task| {
        project(a)
            .cmp(project(b))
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
        // Only a Monday has days between the previous working day and today.
        weekend: (yesterday + Days::new(1) < today).then(|| Weekend {
            from: yesterday + Days::new(1),
            to: today - Days::new(1),
            completed: ordered(done_weekend, by_completion),
        }),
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
    let mut children: HashMap<TaskId, Vec<usize>> = HashMap::new();
    for (i, task) in tasks.iter().enumerate() {
        if let Some(parent) = task.parent_id.filter(|p| ids.contains(p)) {
            children.entry(parent).or_default().push(i);
        }
    }
    let mut out = Vec::with_capacity(tasks.len());
    for (i, task) in tasks.iter().enumerate() {
        if task.parent_id.is_none_or(|p| !ids.contains(&p)) {
            push_with_children(i, &tasks, &children, &mut out);
        }
    }
    out
}

fn push_with_children(
    i: usize,
    all: &[Task],
    children: &HashMap<TaskId, Vec<usize>>,
    out: &mut Vec<Task>,
) {
    out.push(all[i].clone());
    for &child in children.get(&all[i].id).into_iter().flatten() {
        push_with_children(child, all, children, out);
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, FixedOffset, Utc};

    use super::*;

    fn task(title: &str, project: ProjectId, position: f64) -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::now_v7(),
            project_id: project,
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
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
    fn previous_workday_is_friday_on_a_monday_and_the_day_before_otherwise() {
        // 2026-11-16 is a Monday.
        let expected = [
            ("2026-11-16", "2026-11-13"),
            ("2026-11-17", "2026-11-16"),
            ("2026-11-18", "2026-11-17"),
            ("2026-11-19", "2026-11-18"),
            ("2026-11-20", "2026-11-19"),
            ("2026-11-21", "2026-11-20"),
            ("2026-11-22", "2026-11-21"),
        ];
        for (today, previous) in expected {
            assert_eq!(previous_workday(date(today)), date(previous), "{today}");
        }
    }

    #[test]
    fn a_monday_splits_the_completed_tasks_into_friday_the_weekend_and_today() {
        let p = ProjectId::now_v7();
        let names = HashMap::from([(p, "p".to_string())]);
        let plus_two = FixedOffset::east_opt(2 * 3600).unwrap();
        let done = |title: &str, when: &str| Task {
            completed_at: Some(at(when)),
            ..task(title, p, 1.0)
        };
        let tasks = vec![
            done("monday", "2026-11-16T08:00:00Z"),
            done("sunday", "2026-11-15T10:00:00Z"),
            done("saturday", "2026-11-14T10:00:00Z"),
            done("friday", "2026-11-13T10:00:00Z"),
            done("thursday", "2026-11-12T10:00:00Z"),
        ];
        let s = sections(tasks, date("2026-11-16"), &plus_two, &names);
        assert_eq!(s.yesterday.date, date("2026-11-13"));
        assert_eq!(titles(&s.yesterday.completed), ["friday"]);
        let weekend = s.weekend.expect("a Monday has a weekend");
        assert_eq!(
            (weekend.from, weekend.to),
            (date("2026-11-14"), date("2026-11-15"))
        );
        assert_eq!(titles(&weekend.completed), ["saturday", "sunday"]);
        assert_eq!(titles(&s.today.completed), ["monday"]);
        assert_eq!(s.tomorrow.date, date("2026-11-17"));
    }

    #[test]
    fn any_other_day_has_no_weekend() {
        let s = sections(Vec::new(), date("2026-11-17"), &Utc, &HashMap::new());
        assert_eq!(s.yesterday.date, date("2026-11-16"));
        assert!(s.weekend.is_none());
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
