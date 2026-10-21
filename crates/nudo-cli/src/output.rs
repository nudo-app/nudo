//! Human-readable rendering of tasks. `--json` bypasses all of this.

use std::collections::HashMap;
use std::io::IsTerminal;

use chrono::{DateTime, Days, Local, NaiveDate, TimeZone, Utc};
use nudo_core::model::Task;
use uuid::Uuid;

pub struct Style {
    color: bool,
}

impl Style {
    pub fn detect() -> Self {
        Style {
            color: std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none(),
        }
    }

    fn paint(&self, ansi: &str, text: &str) -> String {
        if self.color {
            format!("\x1b[{ansi}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    pub fn bold(&self, text: &str) -> String {
        self.paint("1", text)
    }

    pub fn dim(&self, text: &str) -> String {
        self.paint("2", text)
    }

    fn red(&self, text: &str) -> String {
        self.paint("31", text)
    }

    fn green(&self, text: &str) -> String {
        self.paint("32", text)
    }

    fn yellow(&self, text: &str) -> String {
        self.paint("33", text)
    }
}

/// One line per task, subtasks indented under their parent. With `projects`, tasks are
/// grouped under a header per project (global view).
pub fn task_list(
    tasks: &[Task],
    today: NaiveDate,
    projects: Option<&HashMap<Uuid, String>>,
    style: &Style,
) -> String {
    if tasks.is_empty() {
        return style.dim("No tasks.");
    }

    let mut groups: Vec<(Uuid, Vec<&Task>)> = Vec::new();
    for task in tasks {
        match groups.iter_mut().find(|(id, _)| *id == task.project_id) {
            Some((_, group)) => group.push(task),
            None => groups.push((task.project_id, vec![task])),
        }
    }

    let mut out = Vec::new();
    for (project_id, group) in &groups {
        if let Some(names) = projects {
            if !out.is_empty() {
                out.push(String::new());
            }
            let name = names.get(project_id).map_or("?", String::as_str);
            out.push(format!(
                "{} {}",
                style.bold(name),
                style.dim(&group.len().to_string())
            ));
        }
        let shown: Vec<Uuid> = group.iter().map(|t| t.id).collect();
        // A subtask whose parent is filtered out is shown at the top level.
        let top = group
            .iter()
            .filter(|t| t.parent_id.is_none_or(|p| !shown.contains(&p)));
        for task in top {
            out.push(task_line(task, today, 0, style));
            for child in group.iter().filter(|t| t.parent_id == Some(task.id)) {
                out.push(task_line(child, today, 1, style));
            }
        }
    }
    out.join("\n")
}

pub fn task_line(task: &Task, today: NaiveDate, depth: usize, style: &Style) -> String {
    let indent = "    ".repeat(depth);
    let (check, title) = if task.is_completed() {
        (style.green("✓"), style.dim(&task.title))
    } else {
        ("○".to_string(), task.title.clone())
    };
    let notes = if task.notes_md.trim().is_empty() {
        String::new()
    } else {
        style.dim(" ≡")
    };
    let due = task
        .due_date
        .filter(|_| !task.is_completed())
        // A visible separator, so a date is never mistaken for part of the title.
        .map(|d| format!(" {} {}", style.dim("|"), due_label(d, today, style)))
        .unwrap_or_default();
    format!(
        "{indent}{check} {} {title}{notes}{due}",
        style.dim(&task.short_id())
    )
}

/// Full view of one task: header, metadata, notes and subtasks.
pub fn task_detail(
    task: &Task,
    project: &str,
    subtasks: &[Task],
    today: NaiveDate,
    style: &Style,
) -> String {
    let mut out = vec![task_line(task, today, 0, style)];
    out.push(style.dim(&format!("id       {}", task.id)));
    out.push(style.dim(&format!("project  {project}")));
    if let Some(due) = task.due_date {
        out.push(style.dim(&format!("due      {due}")));
    }
    if let Some(done) = task.completed_at {
        out.push(style.dim(&format!("done     {}", done_label(done, &Local))));
    }
    if !task.notes_md.trim().is_empty() {
        out.push(String::new());
        out.push(task.notes_md.trim_end().to_string());
    }
    if !subtasks.is_empty() {
        out.push(String::new());
        out.extend(subtasks.iter().map(|t| task_line(t, today, 0, style)));
    }
    out.join("\n")
}

/// Completion time as shown to the user, in the given time zone.
fn done_label<Tz: TimeZone>(done: DateTime<Utc>, tz: &Tz) -> String
where
    Tz::Offset: std::fmt::Display,
{
    done.with_timezone(tz).format("%Y-%m-%d %H:%M").to_string()
}

fn due_label(due: NaiveDate, today: NaiveDate, style: &Style) -> String {
    let tomorrow = today.checked_add_days(Days::new(1));
    if due < today {
        style.red(&format!("overdue {due}"))
    } else if due == today {
        style.yellow("today")
    } else if Some(due) == tomorrow {
        "tomorrow".to_string()
    } else {
        style.dim(&due.to_string())
    }
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    #[test]
    fn done_label_uses_the_given_time_zone() {
        let done = DateTime::parse_from_rfc3339("2026-10-20T23:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let plus_two = FixedOffset::east_opt(2 * 3600).unwrap();
        assert_eq!(done_label(done, &plus_two), "2026-10-21 01:30");
        assert_eq!(done_label(done, &Utc), "2026-10-20 23:30");
    }
}
