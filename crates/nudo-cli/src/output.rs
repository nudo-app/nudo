//! Human-readable rendering of tasks and backups. `--json` bypasses all of this.

use std::collections::HashMap;
use std::io::IsTerminal;
use std::path::Path;

use chrono::{DateTime, Days, Local, NaiveDate, TimeZone, Utc};
use nudo_core::backup::{BackupStatus, Snapshot};
use nudo_core::model::{SearchHit, Task};
use uuid::Uuid;

use crate::cloud::CloudFolder;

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
    task_list_with(tasks, today, projects, style, |_| None)
}

/// Like [`task_list`], with the matching excerpt of the notes under each task that has one.
pub fn search_results(
    hits: &[SearchHit],
    today: NaiveDate,
    projects: Option<&HashMap<Uuid, String>>,
    style: &Style,
) -> String {
    let tasks: Vec<Task> = hits.iter().map(|h| h.task.clone()).collect();
    let snippets: HashMap<Uuid, &str> = hits
        .iter()
        .filter_map(|h| Some((h.task.id, h.snippet.as_deref()?)))
        .collect();
    task_list_with(&tasks, today, projects, style, |task| {
        snippets.get(&task.id).map(|s| snippet(s, style))
    })
}

/// [`task_list`], with the line `below` gives for a task, if any, shown under it and
/// aligned with its title.
fn task_list_with(
    tasks: &[Task],
    today: NaiveDate,
    projects: Option<&HashMap<Uuid, String>>,
    style: &Style,
    below: impl Fn(&Task) -> Option<String>,
) -> String {
    if tasks.is_empty() {
        return style.dim(&fl!("cli-no-tasks"));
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
        let mut push = |task: &Task, depth: usize| {
            out.push(task_line(task, today, depth, style));
            if let Some(line) = below(task) {
                // Past the indent, the check mark and the short id.
                let width = 4 * depth + 2 + task.short_id().chars().count() + 1;
                out.push(format!("{}{line}", " ".repeat(width)));
            }
        };
        for task in top {
            push(task, 0);
            for child in group.iter().filter(|t| t.parent_id == Some(task.id)) {
                push(child, 1);
            }
        }
    }
    out.join("\n")
}

/// A notes excerpt, dimmed, with its `**bold**` matches in bold.
fn snippet(text: &str, style: &Style) -> String {
    text.split("**")
        .enumerate()
        .filter(|(_, part)| !part.is_empty())
        .map(|(i, part)| {
            if i % 2 == 1 {
                style.bold(part)
            } else {
                style.dim(part)
            }
        })
        .collect()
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

/// Result of `nudo backup`: the snapshot just taken, if any, and the backup status.
/// `synced == Some(false)` adds advice on keeping the copies off this disk, naming the
/// cloud `folders` found here. With `local_paths`, paths are shown with `~`.
pub fn backup_report(
    snapshot: Option<&Snapshot>,
    status: &BackupStatus,
    folders: &[CloudFolder],
    synced: Option<bool>,
    local_paths: bool,
    style: &Style,
) -> String {
    let Some(dir) = &status.dir else {
        return "Backups are disabled. Turn them on with `nudo config set backup.enabled true`."
            .to_string();
    };
    let show = |p: &Path| {
        if local_paths {
            nudo_core::config::tilde(p)
        } else {
            p.display().to_string()
        }
    };
    let mut out = Vec::new();
    if let Some(snapshot) = snapshot {
        out.push(format!(
            "Saved {} ({})",
            show(&snapshot.path),
            human_size(snapshot.size)
        ));
    }
    out.push(format!("Folder   {}", show(dir)));
    out.push(format!(
        "Kept     {} (the {} most recent + one a day for {} days)",
        status.count, status.keep, status.days
    ));
    if let Some(latest) = &status.latest {
        out.push(format!(
            "Latest   {}",
            latest
                .taken_at
                .with_timezone(&Local)
                .format("%Y-%m-%d %H:%M")
        ));
    }
    if let Some(error) = &status.last_error {
        out.push(style.bold(&format!("Last error: {error}")));
    }
    if let Some(at) = status.search_index_rebuilt_at {
        out.push(style.bold(&format!(
            "Search index last rebuilt {}, after a failed check",
            at.with_timezone(&Local).format("%Y-%m-%d %H:%M")
        )));
    }

    if synced == Some(false) {
        out.push(String::new());
        if folders.is_empty() {
            out.push("These copies are only on this disk. To keep them elsewhere, point".into());
            out.push("backup.dir at a folder that is synced or backed up:".into());
            out.push("  nudo config set backup.dir <folder>".into());
        } else {
            out.push(
                "These copies are only on this disk. Folders synced to the cloud here:".into(),
            );
            let width = folders
                .iter()
                .map(|f| show(&f.path).chars().count())
                .max()
                .unwrap_or(0);
            for f in folders {
                out.push(format!(
                    "  {:<width$}  {}",
                    show(&f.path),
                    style.dim(&f.label)
                ));
            }
            out.push("To use one: nudo config set backup.dir \"<folder>/nudo\"".into());
        }
    }
    out.join("\n")
}

fn human_size(bytes: u64) -> String {
    match bytes {
        b if b < 1024 => format!("{b} B"),
        b if b < 1024 * 1024 => format!("{} KB", b / 1024),
        b => format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)),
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

    #[test]
    fn human_size_picks_the_unit() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(1024), "1 KB");
        assert_eq!(human_size(1024 * 1024 * 3 / 2), "1.5 MB");
    }

    fn plain() -> Style {
        Style { color: false }
    }

    fn status() -> BackupStatus {
        BackupStatus {
            enabled: true,
            dir: Some("/backups".into()),
            keep: 10,
            days: 30,
            delay_secs: 60,
            count: 3,
            latest: None,
            pending: false,
            last_error: Some("disk full".into()),
            search_index_rebuilt_at: None,
        }
    }

    #[test]
    fn backup_report_shows_a_rebuilt_search_index() {
        let status = BackupStatus {
            search_index_rebuilt_at: Some(Utc::now()),
            ..status()
        };
        let report = backup_report(None, &status, &[], None, false, &plain());
        assert!(report.contains("Search index last rebuilt"), "{report}");
        assert!(
            !backup_report(None, &self::status(), &[], None, false, &plain())
                .contains("Search index")
        );
    }

    #[test]
    fn backup_report_shows_the_snapshot_and_status() {
        let snapshot = Snapshot {
            path: "/backups/nudo-1.db".into(),
            taken_at: Utc::now(),
            size: 2048,
            search_index_rebuilt: false,
        };
        let report = backup_report(Some(&snapshot), &status(), &[], None, false, &plain());
        assert_eq!(
            report,
            "Saved /backups/nudo-1.db (2 KB)\n\
             Folder   /backups\n\
             Kept     3 (the 10 most recent + one a day for 30 days)\n\
             Last error: disk full"
        );
    }

    #[test]
    fn backup_report_advises_only_when_not_synced() {
        let folders = [CloudFolder {
            path: "/home/me/Dropbox".into(),
            label: "Dropbox".into(),
        }];
        let synced = backup_report(None, &status(), &folders, Some(true), false, &plain());
        assert!(!synced.contains("only on this disk"), "{synced}");

        let none = backup_report(None, &status(), &[], Some(false), false, &plain());
        assert!(
            none.contains("nudo config set backup.dir <folder>"),
            "{none}"
        );

        let some = backup_report(None, &status(), &folders, Some(false), false, &plain());
        assert!(
            some.contains("  /home/me/Dropbox  Dropbox\nTo use one:"),
            "{some}"
        );
    }

    #[test]
    fn backup_report_without_a_folder_says_backups_are_disabled() {
        let report = backup_report(None, &BackupStatus::disabled(), &[], None, false, &plain());
        assert!(report.starts_with("Backups are disabled."), "{report}");
    }
}
