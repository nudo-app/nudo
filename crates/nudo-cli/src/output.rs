//! Human-readable rendering of tasks and backups. `--json` bypasses all of this.
//!
//! User text (titles, notes, snippets, project names) is escaped with
//! [`nudo_core::text`] before it is printed, field by field: rows stored before the store
//! refused control characters must not reach the terminal as escape sequences.

use std::collections::HashMap;
use std::io::IsTerminal;
use std::path::Path;

use chrono::{DateTime, Days, Local, NaiveDate, TimeZone, Utc};
use nudo_core::backup::{BackupStatus, Snapshot};
use nudo_core::model::{SearchHit, Task};
use nudo_core::text::{escape_line, escape_notes};
use uuid::Uuid;

use crate::cloud::CloudFolder;
use crate::commands::standup::Standup;
use crate::width::{display_width, pad_to_width};

pub struct Style {
    color: bool,
}

impl Style {
    pub fn detect() -> Self {
        Style {
            color: std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none(),
        }
    }

    /// No colors, for tests that compare text.
    #[cfg(test)]
    pub fn plain() -> Self {
        Style { color: false }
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
                let width = 4 * depth + 2 + display_width(&task.short_id()) + 1;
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
    escape_line(text)
        .split("**")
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
    task_line_under(task, None, today, depth, style)
}

/// [`task_line`], with the title of the task's `parent`, dimmed, before its own.
fn task_line_under(
    task: &Task,
    parent: Option<&str>,
    today: NaiveDate,
    depth: usize,
    style: &Style,
) -> String {
    let indent = "    ".repeat(depth);
    let title = escape_line(&task.title);
    let (check, mut title) = if task.is_completed() {
        (style.green("✓"), style.dim(&title))
    } else {
        ("○".to_string(), title.into_owned())
    };
    if let Some(parent) = parent {
        let parent = escape_line(parent);
        title = format!("{}{title}", style.dim(&format!("{parent} › ")));
    }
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

/// `nudo standup`: the Yesterday, Today and Tomorrow sections, each with its date and its
/// tasks. With `projects`, every task starts with its project's name in brackets.
pub fn standup(
    s: &Standup,
    today: NaiveDate,
    projects: Option<&HashMap<Uuid, String>>,
    style: &Style,
) -> String {
    let line = |task: &Task, overdue: bool| {
        let mut prefix = String::new();
        if let Some(names) = projects {
            let name = names.get(&task.project_id).map_or("?", String::as_str);
            prefix.push_str(&format!("[{name}] "));
        }
        if overdue {
            prefix.push_str(&style.red(&fl!("cli-standup-overdue-marker")));
            prefix.push(' ');
        }
        let parent = task
            .parent_id
            .and_then(|p| s.titles.get(&p))
            .map(String::as_str);
        format!("{prefix}{}", task_line_under(task, parent, today, 0, style))
    };
    let section = |title: String, date: NaiveDate, lists: &[(&[Task], bool)]| {
        let mut out = vec![format!(
            "{} {}",
            style.bold(&title),
            style.dim(&date.to_string())
        )];
        for (tasks, overdue) in lists {
            out.extend(tasks.iter().map(|t| line(t, *overdue)));
        }
        if out.len() == 1 {
            out.push(style.dim(&fl!("cli-no-tasks")));
        }
        out.join("\n")
    };
    [
        section(
            fl!("cli-standup-yesterday"),
            s.yesterday.date,
            &[(&s.yesterday.completed, false)],
        ),
        section(
            fl!("cli-standup-today"),
            s.today.date,
            &[
                (&s.today.completed, false),
                (&s.today.overdue, true),
                (&s.today.due, false),
            ],
        ),
        section(
            fl!("cli-standup-tomorrow"),
            s.tomorrow.date,
            &[(&s.tomorrow.due, false)],
        ),
    ]
    .join("\n\n")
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
    let labels = [
        fl!("cli-detail-id"),
        fl!("cli-detail-project"),
        fl!("cli-detail-due"),
        fl!("cli-detail-done"),
    ];
    let field = |label: &String, value: &dyn std::fmt::Display| {
        style.dim(&column(label, &labels, 2, &value.to_string()))
    };
    out.push(field(&labels[0], &task.id));
    out.push(field(&labels[1], &escape_line(project)));
    if let Some(due) = task.due_date {
        out.push(field(&labels[2], &due));
    }
    if let Some(done) = task.completed_at {
        out.push(field(&labels[3], &done_label(done, &Local)));
    }
    if !task.notes_md.trim().is_empty() {
        out.push(String::new());
        out.push(escape_notes(task.notes_md.trim_end()).into_owned());
    }
    if !subtasks.is_empty() {
        out.push(String::new());
        out.extend(subtasks.iter().map(|t| task_line(t, today, 0, style)));
    }
    out.join("\n")
}

/// `label` followed by `value`, aligned with the other `labels`: padded to the longest
/// one plus `gap` spaces.
fn column(label: &str, labels: &[String], gap: usize, value: &str) -> String {
    let width = labels.iter().map(|l| display_width(l)).max().unwrap_or(0) + gap;
    format!("{}{value}", pad_to_width(label, width))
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
        style.red(&fl!("cli-due-overdue", date = due.to_string()))
    } else if due == today {
        style.yellow(&fl!("cli-due-today"))
    } else if Some(due) == tomorrow {
        fl!("cli-due-tomorrow")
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
        return fl!("cli-backup-disabled");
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
        out.push(fl!(
            "cli-backup-saved",
            path = show(&snapshot.path),
            size = human_size(snapshot.size)
        ));
    }
    let labels = [
        fl!("cli-backup-folder"),
        fl!("cli-backup-kept"),
        fl!("cli-backup-latest"),
    ];
    out.push(column(&labels[0], &labels, 3, &show(dir)));
    let kept = fl!(
        "cli-backup-kept-value",
        count = status.count,
        keep = status.keep,
        days = status.days
    );
    out.push(column(&labels[1], &labels, 3, &kept));
    if let Some(latest) = &status.latest {
        let when = latest
            .taken_at
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M")
            .to_string();
        out.push(column(&labels[2], &labels, 3, &when));
    }
    if let Some(error) = &status.last_error {
        out.push(style.bold(&fl!("cli-backup-last-error", error = error.as_str())));
    }
    if let Some(at) = status.search_index_rebuilt_at {
        let when = at
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M")
            .to_string();
        out.push(style.bold(&fl!("cli-backup-index-rebuilt", when = when)));
    }

    if synced == Some(false) {
        out.push(String::new());
        if folders.is_empty() {
            out.push(fl!("cli-backup-only-here-no-folders"));
            out.push("  nudo config set backup.dir <folder>".into());
        } else {
            out.push(fl!("cli-backup-only-here-folders"));
            let width = folders
                .iter()
                .map(|f| display_width(&show(&f.path)))
                .max()
                .unwrap_or(0);
            for f in folders {
                out.push(format!(
                    "  {}  {}",
                    pad_to_width(&show(&f.path), width),
                    style.dim(&f.label)
                ));
            }
            out.push(fl!("cli-backup-use-one"));
        }
    }
    out.join("\n")
}

fn human_size(bytes: u64) -> String {
    match bytes {
        b if b < 1024 => fl!("cli-size-bytes", size = b.to_string()),
        b if b < 1024 * 1024 => fl!("cli-size-kb", size = (b / 1024).to_string()),
        b => fl!(
            "cli-size-mb",
            size = format!("{:.1}", b as f64 / (1024.0 * 1024.0))
        ),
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
    fn backup_report_pluralizes_the_days() {
        let kept = |days| {
            let status = BackupStatus {
                days,
                last_error: None,
                ..status()
            };
            backup_report(None, &status, &[], None, false, &plain())
        };
        assert!(kept(0).contains("one a day for 0 days)"), "{}", kept(0));
        assert!(kept(1).contains("one a day for 1 day)"), "{}", kept(1));
        assert!(kept(2).contains("one a day for 2 days)"), "{}", kept(2));
    }

    #[test]
    fn task_detail_aligns_its_fields() {
        let task = Task {
            id: Uuid::nil(),
            project_id: Uuid::nil(),
            parent_id: None,
            title: "t".into(),
            notes_md: String::new(),
            due_date: NaiveDate::from_ymd_opt(2026, 10, 7),
            completed_at: None,
            position: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        };
        let today = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
        let detail = task_detail(&task, "foo", &[], today, &plain());
        assert!(
            detail.contains("\nid       00000000-0000-0000-0000-000000000000\n"),
            "{detail}"
        );
        assert!(
            detail.contains("\nproject  foo\ndue      2026-10-07"),
            "{detail}"
        );
    }

    fn standup_task(title: &str, project: Uuid) -> Task {
        Task {
            id: Uuid::now_v7(),
            project_id: project,
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: None,
            completed_at: None,
            position: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        }
    }

    #[test]
    fn standup_shows_every_section_with_markers_and_parents() {
        use crate::commands::standup::{Today, Tomorrow, Yesterday};

        let project = Uuid::now_v7();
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

        let text = standup(&s, today, Some(&names), &plain());
        let expected = format!(
            "Yesterday 2026-11-07\n\
             [api] ✓ {} shipped\n\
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

        let untagged = standup(&s, today, None, &plain());
        assert!(!untagged.contains("[api]"), "{untagged}");
        assert!(
            untagged.contains(&format!("\n[overdue] ○ {} late", late.short_id())),
            "{untagged}"
        );
    }

    /// A title that sets the window title, clears the screen and paints fake red text.
    const HOSTILE_TITLE: &str = "x\u{1b}]0;pwned\u{7}y\u{1b}[2Jz\u{1b}[31mfake";
    const ESCAPED_TITLE: &str = "x\\u{1b}]0;pwned\\u{7}y\\u{1b}[2Jz\\u{1b}[31mfake";

    #[test]
    fn titles_parents_and_projects_print_with_their_control_characters_escaped() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 8).unwrap();
        let task = Task {
            notes_md: "first\n\tindented \u{1b}[2J\u{9b}31m".into(),
            ..standup_task(HOSTILE_TITLE, Uuid::nil())
        };

        let line = task_line_under(&task, Some("par\u{1b}[8ment"), today, 0, &plain());
        assert!(
            line.ends_with(&format!("par\\u{{1b}}[8ment › {ESCAPED_TITLE} ≡")),
            "{line}"
        );
        // With colors, the only escape sequences are the ones the style adds.
        let colored = task_line(&task, today, 0, &Style { color: true });
        assert!(colored.contains(ESCAPED_TITLE), "{colored:?}");
        assert!(!colored.contains("\u{1b}]") && !colored.contains('\u{7}'));

        let detail = task_detail(&task, "pro\u{1b}[2Jject", &[], today, &plain());
        assert!(detail.contains("\nproject  pro\\u{1b}[2Jject"), "{detail}");
        // Line breaks and tabs stay in the notes; the rest is escaped.
        assert!(
            detail.ends_with("\n\nfirst\n\tindented \\u{1b}[2J\\u{9b}31m"),
            "{detail}"
        );

        for text in [&line, &detail] {
            assert!(!text.contains(['\u{1b}', '\u{7}', '\u{9b}']), "{text:?}");
        }
    }

    #[test]
    fn snippets_print_with_their_control_characters_escaped() {
        assert_eq!(
            snippet("before **ma\u{1b}[2Jtch** after\u{7}", &plain()),
            "before ma\\u{1b}[2Jtch after\\u{7}"
        );
        let bold = snippet("**ma\u{1b}tch**", &Style { color: true });
        assert_eq!(bold, "\u{1b}[1mma\\u{1b}tch\u{1b}[0m");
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

    /// The display column where `needle` starts in `line`.
    fn column_of(line: &str, needle: &str) -> usize {
        display_width(&line[..line.find(needle).unwrap()])
    }

    #[test]
    fn cloud_folder_labels_line_up_by_display_width() {
        let folders = ["/云/盘", "/home/me/Dropbox", "/备份/同步"].map(|path| CloudFolder {
            path: path.into(),
            label: "LABEL".into(),
        });
        let report = backup_report(None, &status(), &folders, Some(false), false, &plain());
        let rows: Vec<&str> = report.lines().filter(|l| l.contains("LABEL")).collect();
        assert_eq!(rows.len(), 3, "{report}");
        let column = column_of(rows[0], "LABEL");
        for row in rows {
            assert_eq!(column_of(row, "LABEL"), column, "{report}");
        }
    }

    #[test]
    fn backup_report_values_line_up_after_wide_dirs() {
        let status = BackupStatus {
            dir: Some("/备份".into()),
            ..status()
        };
        let report = backup_report(None, &status, &[], None, false, &plain());
        let folder = report.lines().find(|l| l.starts_with("Folder")).unwrap();
        let kept = report.lines().find(|l| l.starts_with("Kept")).unwrap();
        assert_eq!(column_of(folder, "/备份"), column_of(kept, "3 (the"));
    }

    #[test]
    fn column_pads_by_display_width() {
        let labels = ["项目".to_string(), "id".to_string()];
        assert_eq!(column(&labels[0], &labels, 2, "x"), "项目  x");
        assert_eq!(column(&labels[1], &labels, 2, "x"), "id    x");
    }

    #[test]
    fn backup_report_without_a_folder_says_backups_are_disabled() {
        let report = backup_report(None, &BackupStatus::disabled(), &[], None, false, &plain());
        assert!(report.starts_with("Backups are disabled."), "{report}");
    }
}
