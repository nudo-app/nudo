//! The text of `nudo standup`.

use std::collections::HashMap;

use nudo_core::model::{ProjectId, Task};
use nudo_core::text::escape_line;

use super::{Render, task_line_under};
use crate::commands::standup::Standup;

/// `nudo standup`: the Yesterday, Today and Tomorrow sections, each with its date and its
/// tasks, the title in colour. On a Monday the first one is Friday and a Weekend section follows it. With
/// `projects`, every task starts with its project's name in brackets.
pub fn standup(
    s: &Standup,
    projects: Option<&HashMap<ProjectId, String>>,
    render: &Render,
) -> String {
    let style = render.style;
    let line = |task: &Task, overdue: bool| {
        let mut prefix = String::new();
        if let Some(names) = projects {
            let name = names.get(&task.project_id).map_or("?", String::as_str);
            prefix.push_str(&style.accent(&format!("[{}]", escape_line(name))));
            prefix.push(' ');
        }
        if overdue {
            prefix.push_str(&style.danger(&fl!("cli-standup-overdue-marker")));
            prefix.push(' ');
        }
        let parent = task
            .parent_id
            .and_then(|p| s.titles.get(&p))
            .map(String::as_str);
        format!("{prefix}{}", task_line_under(task, parent, 0, render))
    };
    let section = |title: String, date: String, done: bool, lists: &[(&[Task], bool)]| {
        // Looking back is green, looking ahead takes the accent.
        let title = if done {
            style.success(&title)
        } else {
            style.accent(&title)
        };
        let mut out = vec![format!("{} {}", style.bold(&title), style.dim(&date))];
        for (tasks, overdue) in lists {
            out.extend(tasks.iter().map(|t| line(t, *overdue)));
        }
        if out.len() == 1 {
            out.push(style.dim(&fl!("cli-no-tasks")));
        }
        out.join("\n")
    };
    let first = if s.weekend.is_some() {
        fl!("cli-standup-friday")
    } else {
        fl!("cli-standup-yesterday")
    };
    let mut sections = vec![section(
        first,
        s.yesterday.date.to_string(),
        true,
        &[(&s.yesterday.completed, false)],
    )];
    if let Some(weekend) = &s.weekend {
        sections.push(section(
            fl!("cli-standup-weekend"),
            format!("{} – {}", weekend.from, weekend.to),
            true,
            &[(&weekend.completed, false)],
        ));
    }
    sections.push(section(
        fl!("cli-standup-today"),
        s.today.date.to_string(),
        false,
        &[
            (&s.today.completed, false),
            (&s.today.overdue, true),
            (&s.today.due, false),
        ],
    ));
    sections.push(section(
        fl!("cli-standup-tomorrow"),
        s.tomorrow.date.to_string(),
        false,
        &[(&s.tomorrow.due, false)],
    ));
    sections.join("\n\n")
}

#[cfg(test)]
mod tests {
    use chrono::{Days, NaiveDate, Utc};

    use super::super::tests::{color_render, plain_render, standup_task};
    use super::*;
    use crate::commands::standup::{Today, Tomorrow, Weekend, Yesterday};

    #[test]
    fn standup_shows_every_section_with_markers_and_parents() {
        let project = ProjectId::now_v7();
        let today = NaiveDate::from_ymd_opt(2026, 11, 8).unwrap();
        let parent = standup_task("release", project);
        let sub = Task {
            parent_id: Some(parent.id),
            due_date: Some(today),
            ..standup_task("write changelog", project)
        };
        let late = Task {
            due_date: NaiveDate::from_ymd_opt(2026, 11, 1),
            ..standup_task("late", project)
        };
        let done = Task {
            completed_at: Some(Utc::now()),
            ..standup_task("shipped", project)
        };
        let s = Standup {
            yesterday: Yesterday {
                date: today - Days::new(1),
                completed: vec![done.clone()],
            },
            weekend: None,
            today: Today {
                date: today,
                completed: vec![],
                overdue: vec![late.clone()],
                due: vec![sub.clone()],
            },
            tomorrow: Tomorrow {
                date: today + Days::new(1),
                due: vec![],
            },
            titles: HashMap::from([(parent.id, parent.title.clone())]),
        };
        let names = HashMap::from([(project, "api".to_string())]);

        let text = standup(&s, Some(&names), &plain_render(today));
        let expected = format!(
            "Yesterday 2026-11-07\n\
             [api] ◉ {} shipped\n\
             \n\
             Today 2026-11-08\n\
             [api] [overdue] ○ {} late | overdue 2026-11-01\n\
             [api] ○ {} release › write changelog | today\n\
             \n\
             Tomorrow 2026-11-09\n\
             No tasks.",
            done.short_id(),
            late.short_id(),
            sub.short_id()
        );
        assert_eq!(text, expected);

        let untagged = standup(&s, None, &plain_render(today));
        assert!(!untagged.contains("[api]"), "{untagged}");
        assert!(
            untagged.contains(&format!("\n[overdue] ○ {} late", late.short_id())),
            "{untagged}"
        );
    }

    #[test]
    fn a_monday_shows_friday_and_the_weekend_before_today() {
        let project = ProjectId::now_v7();
        let monday = NaiveDate::from_ymd_opt(2026, 11, 16).unwrap();
        let friday = standup_task("ship it", project);
        let sunday = standup_task("tidy up", project);
        let s = Standup {
            yesterday: Yesterday {
                date: monday - Days::new(3),
                completed: vec![friday.clone()],
            },
            weekend: Some(Weekend {
                from: monday - Days::new(2),
                to: monday - Days::new(1),
                completed: vec![sunday.clone()],
            }),
            today: Today {
                date: monday,
                completed: vec![],
                overdue: vec![],
                due: vec![],
            },
            tomorrow: Tomorrow {
                date: monday + Days::new(1),
                due: vec![],
            },
            titles: HashMap::new(),
        };

        let expected = format!(
            "Friday 2026-11-13\n\
             ○ {} ship it\n\
             \n\
             Weekend 2026-11-14 – 2026-11-15\n\
             ○ {} tidy up\n\
             \n\
             Today 2026-11-16\n\
             No tasks.\n\
             \n\
             Tomorrow 2026-11-17\n\
             No tasks.",
            friday.short_id(),
            sunday.short_id()
        );
        assert_eq!(standup(&s, None, &plain_render(monday)), expected);
    }

    #[test]
    fn the_sections_the_project_and_the_overdue_marker_are_coloured() {
        let project = ProjectId::now_v7();
        let today = NaiveDate::from_ymd_opt(2026, 11, 8).unwrap();
        let mut late = standup_task("late", project);
        late.id = nudo_core::model::TaskId::from_uuid(uuid::Uuid::nil());
        late.due_date = NaiveDate::from_ymd_opt(2026, 11, 1);
        let mut done = standup_task("shipped", project);
        done.id = nudo_core::model::TaskId::from_uuid(uuid::Uuid::from_u128(1));
        done.completed_at = Some(Utc::now());
        let s = Standup {
            yesterday: Yesterday {
                date: today - Days::new(1),
                completed: vec![done],
            },
            weekend: None,
            today: Today {
                date: today,
                completed: vec![],
                overdue: vec![late],
                due: vec![],
            },
            tomorrow: Tomorrow {
                date: today + Days::new(1),
                due: vec![],
            },
            titles: HashMap::new(),
        };
        let names = HashMap::from([(project, "api".to_string())]);

        insta::assert_snapshot!(standup(&s, Some(&names), &color_render(today)));
    }
}
