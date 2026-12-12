//! What commands print on stdout. Each command builds one typed value, and [`emit`]
//! prints it as JSON with `--json` or as the text one of the functions here renders for
//! a person (data on stdout; errors go to stderr, from `main`).
//!
//! User text (titles, notes, snippets, project names) is escaped with
//! [`nudo_core::text`] before it is printed, field by field: rows stored before the store
//! refused control characters must not reach the terminal as escape sequences.

use std::collections::HashMap;
use std::io::{self, IsTerminal, Write};
use std::path::Path;

use chrono::{DateTime, Local, NaiveDate, TimeZone, Utc};
use nudo_core::config::{Source, tilde};
use nudo_core::model::{
    Comment, InitOutcome, Label, LabelSummary, Project, ProjectId, ProjectKind, SearchHit, Task,
    TaskId,
};
use nudo_core::project::ProjectIdentity;
use nudo_core::text::escape_line;
use serde::Serialize;

use crate::commands::backup::BackupReport;
use crate::commands::config::ConfigFile;
use crate::commands::projects::{ProjectRow, is_gone};
use crate::config_file;
use crate::error::{Error, Result};
use crate::i18n::project_name;
use crate::width::{display_width, pad_to_width};

mod due;
mod group;
mod standup;

pub use crate::output_detail::task_detail;
use crate::output_stage::StageNames;
use due::due_label;
pub(crate) use due::with_time;
use group::group_lines;
pub use standup::standup;

/// How a value is printed with `--json`. Scripts and agents may compare the bytes, so
/// each command keeps the layout its output has always had; unifying them would be a
/// visible change of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum JsonLayout {
    /// Pretty, with fields in the order their type declares them.
    Pretty,
    /// Pretty, with the keys of every object sorted, those of nested values too.
    PrettySorted,
    /// On one line, with the keys of every object sorted.
    CompactSorted,
}

/// A value a command prints with `--json`.
pub(crate) trait JsonOutput: Serialize {
    const LAYOUT: JsonLayout = JsonLayout::Pretty;
}

impl JsonOutput for Task {}
impl JsonOutput for Project {}
impl JsonOutput for InitOutcome {}
impl<T: Serialize> JsonOutput for Vec<T> {}

/// `value` as `--json` prints it, in its [`JsonLayout`], without the final line break.
pub(crate) fn render_json<T: JsonOutput + ?Sized>(value: &T) -> String {
    let sorted = || {
        let mut value = serde_json::to_value(value).expect("command output serializes");
        // A no-op unless serde_json keeps keys in insertion order (`preserve_order`).
        value.sort_all_objects();
        value
    };
    let json = match T::LAYOUT {
        JsonLayout::Pretty => serde_json::to_string_pretty(value),
        JsonLayout::PrettySorted => serde_json::to_string_pretty(&sorted()),
        JsonLayout::CompactSorted => Ok(sorted().to_string()),
    };
    json.expect("command output serializes")
}

/// Prints a command's result on stdout: `value` as JSON with `json`, otherwise the text
/// `human` renders for a person. The one place that does, so both always agree.
pub(crate) fn emit<T: JsonOutput + ?Sized>(
    json: bool,
    value: &T,
    human: impl FnOnce() -> String,
) -> Result<()> {
    emit_to(&mut io::stdout().lock(), json, value, human)
}

/// [`emit`] into `w`. A reader that is gone (`nudo ls | head -0`) is not an error: there
/// is no one left to tell, so the command ends as it would have.
pub(crate) fn emit_to<T: JsonOutput + ?Sized>(
    w: &mut impl Write,
    json: bool,
    value: &T,
    human: impl FnOnce() -> String,
) -> Result<()> {
    let out = if json { render_json(value) } else { human() };
    match writeln!(w, "{out}").and_then(|()| w.flush()) {
        Err(e) if e.kind() != io::ErrorKind::BrokenPipe => Err(Error::Io(fl!(
            "cli-err-write-output",
            reason = e.to_string()
        ))),
        _ => Ok(()),
    }
}

pub struct Style {
    color: bool,
}

impl Style {
    pub fn detect() -> Self {
        Self {
            color: std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none(),
        }
    }

    /// No colors, for tests that compare text.
    #[cfg(test)]
    pub fn plain() -> Self {
        Self { color: false }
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

    /// The mark of a completed task: the default theme's dark `success`, in the 256-colour
    /// palette. The CLI knows neither the terminal's background nor the chosen theme, so it
    /// always takes the dark one. Unpainted if the theme's colour has no RGB value.
    pub(crate) fn done(&self, text: &str) -> String {
        let success = crate::theme::default_styles(false).palette.success;
        match crate::theme::color_rgb(success) {
            Some(rgb) => self.paint(&format!("38;5;{}", crate::theme::nearest_256(rgb)), text),
            None => text.to_string(),
        }
    }

    fn yellow(&self, text: &str) -> String {
        self.paint("33", text)
    }

    /// A label's name as a pill in its color, with the text color that contrasts with it;
    /// in brackets without colors. Both take the name's width plus two.
    fn label(&self, label: &Label) -> String {
        let name = escape_line(&label.name);
        if !self.color {
            return format!("[{name}]");
        }
        let [r, g, b] = label.color.channels();
        let [fr, fg, fb] = nudo_core::color::text_color(label.color).channels();
        self.paint(
            &format!("38;2;{fr};{fg};{fb};48;2;{r};{g};{b}"),
            &format!(" {name} "),
        )
    }
}

/// One line per task, subtasks indented under their parent. With `projects`, tasks are
/// grouped under a header per project (global view).
pub fn task_list(
    tasks: &[Task],
    today: NaiveDate,
    projects: Option<&HashMap<ProjectId, String>>,
    style: &Style,
    stages: &StageNames,
) -> String {
    task_list_with(tasks, today, projects, style, stages, |_| None)
}

/// Like [`task_list`], with the matching excerpt of the notes under each task that has one.
pub fn search_results(
    hits: &[SearchHit],
    today: NaiveDate,
    projects: Option<&HashMap<ProjectId, String>>,
    style: &Style,
    stages: &StageNames,
) -> String {
    let tasks: Vec<Task> = hits.iter().map(|h| h.task.clone()).collect();
    let snippets: HashMap<TaskId, &str> = hits
        .iter()
        .filter_map(|h| Some((h.task.id, h.snippet.as_deref()?)))
        .collect();
    task_list_with(&tasks, today, projects, style, stages, |task| {
        snippets.get(&task.id).map(|s| snippet(s, style))
    })
}

/// [`task_list`], with the line `below` gives for a task, if any, shown under it and
/// aligned with its title.
fn task_list_with(
    tasks: &[Task],
    today: NaiveDate,
    projects: Option<&HashMap<ProjectId, String>>,
    style: &Style,
    stages: &StageNames,
    below: impl Fn(&Task) -> Option<String>,
) -> String {
    if tasks.is_empty() {
        return style.dim(&fl!("cli-no-tasks"));
    }
    let mut out = Vec::new();
    for (project_id, group) in &group_by_project(tasks) {
        if let Some(names) = projects {
            if !out.is_empty() {
                out.push(String::new());
            }
            let name = names.get(project_id).map_or("?", String::as_str);
            out.push(project_header(name, group.len(), style));
        }
        group_lines(group, &mut |task, depth| {
            out.push(task_line(task, today, depth, style, stages));
            out.extend(below(task).map(|line| aligned_below(task, depth, &line)));
        });
    }
    out.join("\n")
}

/// `tasks` in groups of the same project, in the order each project first comes.
fn group_by_project(tasks: &[Task]) -> Vec<(ProjectId, Vec<&Task>)> {
    let mut groups: Vec<(ProjectId, Vec<&Task>)> = Vec::new();
    for task in tasks {
        match groups.iter_mut().find(|(id, _)| *id == task.project_id) {
            Some((_, group)) => group.push(task),
            None => groups.push((task.project_id, vec![task])),
        }
    }
    groups
}

/// The name of a project in bold, with how many tasks it has in a listing.
fn project_header(name: &str, len: usize, style: &Style) -> String {
    format!("{} {}", style.bold(name), style.dim(&len.to_string()))
}

/// `line` under the line of `task`, aligned with its title: past the indent, the check
/// mark and the short id.
fn aligned_below(task: &Task, depth: usize, line: &str) -> String {
    let width = 4 * depth + 2 + display_width(&task.short_id()) + 1;
    format!("{}{line}", " ".repeat(width))
}

/// `list` under `header` in bold, if there is one: the project a listing is limited to.
pub fn under_header(header: Option<&str>, list: String, style: &Style) -> String {
    match header {
        Some(header) => format!("{}\n{list}", style.bold(header)),
        None => list,
    }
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

pub fn task_line(
    task: &Task,
    today: NaiveDate,
    depth: usize,
    style: &Style,
    stages: &StageNames,
) -> String {
    task_line_under(task, None, today, depth, style, stages)
}

/// [`task_line`], with the title of the task's `parent`, dimmed, before its own.
fn task_line_under(
    task: &Task,
    parent: Option<&str>,
    today: NaiveDate,
    depth: usize,
    style: &Style,
    stages: &StageNames,
) -> String {
    let indent = "    ".repeat(depth);
    let title = escape_line(&task.title);
    let (check, mut title) = if task.is_completed() {
        (style.done("◉"), style.dim(&title))
    } else {
        ("○".to_string(), title.into_owned())
    };
    if let Some(parent) = parent {
        let parent = escape_line(parent);
        title = format!("{}{title}", style.dim(&format!("{parent} › ")));
    }
    title.push_str(&stages.mark(task, style));
    for label in &task.labels {
        title = format!("{title} {}", style.label(label));
    }
    title.push_str(&crate::output_deps::blocked_mark(task, style));
    // Unstyled when empty: dimming nothing would still print escape codes.
    let marks = match crate::marks::marks(task) {
        marks if marks.is_empty() => String::new(),
        marks => style.dim(&marks),
    };
    let due = task
        .due_date
        .filter(|_| !task.is_completed())
        // A visible separator, so a date is never mistaken for part of the title.
        .map(|d| {
            format!(
                " {} {}",
                style.dim("|"),
                due_label(d, task.due_time, today, style)
            )
        })
        .unwrap_or_default();
    format!(
        "{indent}{check} {} {title}{marks}{due}",
        style.dim(&task.short_id())
    )
}

/// `nudo comment add`: the comment written on `task`.
pub fn comment_added(comment: &Comment, task: &Task, style: &Style) -> String {
    fl!(
        "cli-commented",
        id = style.dim(&comment.short_id()),
        task = style.dim(&task.short_id()),
        title = escape_line(&task.title).into_owned()
    )
}

/// `nudo comment rm`: one line per comment deleted, named as the user named it.
pub fn comments_deleted(deleted: &[String], style: &Style) -> String {
    let lines: Vec<String> = deleted
        .iter()
        .map(|id| fl!("cli-comment-deleted", id = style.dim(&escape_line(id))))
        .collect();
    lines.join("\n")
}

/// `label` followed by `value`, aligned with the other `labels`: padded to the longest
/// one plus `gap` spaces.
pub(crate) fn column(label: &str, labels: &[String], gap: usize, value: &str) -> String {
    let width = labels.iter().map(|l| display_width(l)).max().unwrap_or(0) + gap;
    format!("{}{value}", pad_to_width(label, width))
}

/// Completion time as shown to the user, in the given time zone.
pub(crate) fn done_label<Tz: TimeZone>(done: DateTime<Utc>, tz: &Tz) -> String
where
    Tz::Offset: std::fmt::Display,
{
    done.with_timezone(tz).format("%Y-%m-%d %H:%M").to_string()
}

/// Result of `nudo backup`: the snapshot just taken, if any, and the backup status.
/// `synced == Some(false)` adds advice on keeping the copies off this disk, naming the
/// cloud folders found here. With `local_paths`, paths are shown with `~`.
pub fn backup_report(report: &BackupReport, style: &Style) -> String {
    let status = &report.status;
    let folders = &report.cloud_folders;
    let Some(dir) = &status.dir else {
        return fl!("cli-backup-disabled");
    };
    let show = |p: &Path| {
        if report.local_paths {
            tilde(p)
        } else {
            p.display().to_string()
        }
    };
    let mut out = Vec::new();
    if let Some(snapshot) = &report.snapshot {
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

    if report.synced == Some(false) {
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
        b => {
            let tenths = mb_tenths(b);
            fl!(
                "cli-size-mb",
                size = format!("{}.{}", tenths / 10, tenths % 10)
            )
        }
    }
}

/// `bytes` in tenths of a MB, rounded half to even as `{:.1}` rounds a float: in integers,
/// so exact at any size.
fn mb_tenths(bytes: u64) -> u128 {
    const MB: u128 = 1 << 20;
    let scaled = u128::from(bytes) * 10;
    let (tenths, rest) = (scaled / MB, scaled % MB);
    if rest > MB / 2 || (rest == MB / 2 && tenths % 2 == 1) {
        tenths + 1
    } else {
        tenths
    }
}

/// A task `nudo rm` deleted.
pub fn deleted_line(task: &Task, style: &Style) -> String {
    fl!(
        "cli-deleted",
        id = style.dim(&task.short_id()),
        title = escape_line(&task.title).into_owned()
    )
}

/// A directory as printed for a person, its control characters escaped.
pub fn shown_path(path: &Path) -> String {
    escape_line(&path.display().to_string()).into_owned()
}

/// The lines of `nudo projects`, with the name column padded to the display width of the
/// widest name (names are user content and may hold wide characters). With `show_paths`,
/// each project is followed by its paths on this machine.
pub fn project_table(rows: &[ProjectRow], show_paths: bool, style: &Style) -> String {
    if rows.is_empty() {
        return style.dim(&fl!("cli-no-projects"));
    }
    let width = rows
        .iter()
        .map(|row| display_width(&project_name(&row.summary.project)))
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|row| {
            let p = row.summary;
            let line = format!(
                "{}  {:>3}  {}",
                pad_to_width(&project_name(&p.project), width),
                p.open_tasks,
                style.dim(&escape_line(&p.project.key))
            );
            let mut lines = vec![if row.missing_path {
                format!("{line}  {}", fl!("cli-project-path-missing"))
            } else {
                line
            }];
            if show_paths {
                lines.extend(row.paths.iter().map(|path| path_line(path, style)));
            }
            lines.join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The lines of `nudo labels`: each label with its open tasks and its description, the
/// counts lined up after the widest name.
pub fn label_table(labels: &[LabelSummary], style: &Style) -> String {
    if labels.is_empty() {
        return style.dim(&fl!("cli-no-labels"));
    }
    let width = labels
        .iter()
        .map(|l| display_width(&escape_line(&l.label.name)))
        .max()
        .unwrap_or(0);
    labels
        .iter()
        .map(|l| {
            let pad = width - display_width(&escape_line(&l.label.name));
            let line = format!(
                "{}{}  {:>3}",
                style.label(&l.label),
                " ".repeat(pad),
                l.open_tasks
            );
            if l.label.description.is_empty() {
                line
            } else {
                format!("{line}  {}", style.dim(&escape_line(&l.label.description)))
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A path under its project in `nudo projects --paths`.
fn path_line(path: &str, style: &Style) -> String {
    let line = format!("  {}", style.dim(&escape_line(&tilde(Path::new(path)))));
    if is_gone(path) {
        format!("{line}  {}", fl!("cli-project-path-missing"))
    } else {
        line
    }
}

/// `nudo init`: the project made of the directory `identity` describes, the project
/// around it, and the projects inside it.
pub fn project_initialized(
    outcome: &InitOutcome,
    identity: &ProjectIdentity,
    style: &Style,
) -> String {
    let git = identity.kind == ProjectKind::Git;
    let name = style.bold(&project_name(&outcome.project));
    let mut out = vec![if git {
        fl!("cli-project-git", name = name)
    } else {
        let path = shown_path(&identity.root);
        fl!("cli-project-at", name = name, path = path)
    }];
    if let Some(parent) = &outcome.parent {
        out.push(inside_notice(&project_name(parent), style));
    }
    if !outcome.nested_paths.is_empty() {
        out.push(if git {
            fl!("cli-project-took-over")
        } else {
            fl!("cli-project-keeps-nested")
        });
        let nested = outcome.nested_paths.iter();
        out.extend(nested.map(|p| format!("  {}", escape_line(p))));
    }
    out.join("\n")
}

/// `nudo link`: `project` is now at `root`, as one more path when it was `attached` (it
/// had none on this machine) or in place of a path that is gone. `parent` is the project
/// around `root`, if any.
pub fn project_linked(
    project: &Project,
    root: &Path,
    parent: Option<&str>,
    attached: bool,
    style: &Style,
) -> String {
    let name = style.bold(&project_name(project));
    let path = shown_path(root);
    let mut out = vec![if attached {
        fl!("cli-project-now-also-at", name = name, path = path)
    } else {
        fl!("cli-project-now-at", name = name, path = path)
    }];
    out.extend(parent.map(|parent| inside_notice(parent, style)));
    out.join("\n")
}

/// `nudo rename`: `old` is now called as `new` says.
pub fn project_renamed(old: &Project, new: &Project, style: &Style) -> String {
    fl!(
        "cli-project-renamed",
        old = project_name(old).into_owned(),
        new = style.bold(&project_name(new))
    )
}

/// `nudo projects rm`: `project` is gone.
pub fn project_deleted(project: &Project, style: &Style) -> String {
    fl!(
        "cli-project-deleted",
        name = style.bold(&project_name(project))
    )
}

/// A project sits inside another, `parent`, whose tasks stay there.
fn inside_notice(parent: &str, style: &Style) -> String {
    fl!("cli-project-inside", parent = style.bold(parent))
}

/// `nudo stop`: whether it `stopped` the nudod at `server` or none was running there.
pub fn stopped(stopped: bool, server: &str) -> String {
    if stopped {
        fl!("cli-stopped", server = server)
    } else {
        fl!("cli-not-running", server = server)
    }
}

/// `nudo config`: the config file as it is, or the keys it takes when it is empty.
pub fn config_contents(file: &ConfigFile) -> String {
    let path = file.path.display();
    if file.content.trim().is_empty() {
        let empty = fl!("cli-config-empty", path = path.to_string());
        format!("{empty}\n{}", config_file::key_list())
    } else {
        format!("# {path}\n{}", file.content.trim_end())
    }
}

/// `nudo config get`: the value of `key` and where it comes from.
pub fn config_value(key: &str, value: Option<&str>, source: Source) -> String {
    match (value, source) {
        // Only backup.dir: its default is computed by nudod.
        (None, Source::Default) if config_file::is_server_key(key) => {
            fl!("cli-config-not-set-backup-dir")
        }
        (None, _) => fl!("cli-config-not-set"),
        (Some(value), Source::Env) => {
            let env = nudo_core::config::key(key).map_or("environment", |k| k.env);
            fl!("cli-config-from-env", value = value, env = env)
        }
        (Some(value), Source::Default) => fl!("cli-config-default", value = value),
        (Some(value), Source::File) => value.to_string(),
    }
}

/// `nudo config set` and `unset`: the `key` saved, then the `note` on what it means for
/// the server, if any.
pub fn config_changed(key: &str, note: Option<&str>) -> String {
    let saved = fl!("cli-config-saved", key = key);
    match note {
        Some(note) => format!("{saved}\n{note}"),
        None => saved,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::PathBuf;

    use chrono::FixedOffset;
    use nudo_core::backup::{BackupStatus, Snapshot};
    use nudo_core::model::{CommentId, LabelId, ProjectSummary, Rgb};

    use uuid::Uuid;

    use super::*;
    use crate::cloud::CloudFolder;
    use crate::output_comments::{comment_block, comment_list};

    /// A writer that fails every write with `kind`.
    pub(crate) struct Failing(pub(crate) io::ErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(self.0.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn the_done_mark_is_the_dark_success_of_the_default_theme() {
        assert_eq!(Style { color: true }.done("◉"), "\x1b[38;5;41m◉\x1b[0m");
        assert_eq!(Style::plain().done("◉"), "◉");
    }

    #[test]
    fn emit_writes_the_json_or_the_text_on_a_line() {
        let value = vec![1, 2];
        let mut out = Vec::new();
        emit_to(&mut out, true, &value, || unreachable!()).unwrap();
        emit_to(&mut out, false, &value, || "text".to_string()).unwrap();
        let expected = format!("{}\ntext\n", render_json(&value));
        assert_eq!(String::from_utf8(out).unwrap(), expected);
    }

    #[test]
    fn emit_to_a_closed_pipe_is_not_an_error() {
        let mut gone = Failing(io::ErrorKind::BrokenPipe);
        assert!(emit_to(&mut gone, false, &vec![1], || "x".into()).is_ok());
        let mut full = Failing(io::ErrorKind::StorageFull);
        let err = emit_to(&mut full, false, &vec![1], || "x".into()).unwrap_err();
        assert_eq!(err.code(), "io");
    }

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
        // Halfway between two tenths, it rounds to the even one, as `{:.1}` does.
        assert_eq!(human_size(1024 * 1024 * 5 / 4), "1.2 MB");
        assert_eq!(human_size(1024 * 1024 * 7 / 4), "1.8 MB");
        assert_eq!(human_size(1024 * 1024 * 1024 + 1), "1024.0 MB");
    }

    pub(crate) fn plain() -> Style {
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

    /// [`backup_report`] of a server elsewhere, so paths are shown as they are.
    fn rendered(
        snapshot: Option<&Snapshot>,
        status: &BackupStatus,
        folders: &[CloudFolder],
        synced: Option<bool>,
    ) -> String {
        let report = BackupReport {
            snapshot: snapshot.cloned(),
            status: status.clone(),
            synced,
            cloud_folders: folders.to_vec(),
            local_paths: false,
        };
        backup_report(&report, &plain())
    }

    #[test]
    fn backup_report_shows_a_rebuilt_search_index() {
        let status = BackupStatus {
            search_index_rebuilt_at: Some(Utc::now()),
            ..status()
        };
        let report = rendered(None, &status, &[], None);
        assert!(report.contains("Search index last rebuilt"), "{report}");
        assert!(!rendered(None, &self::status(), &[], None).contains("Search index"));
    }

    #[test]
    fn backup_report_shows_the_snapshot_and_status() {
        let snapshot = Snapshot {
            path: "/backups/nudo-1.db".into(),
            taken_at: Utc::now(),
            size: 2048,
            search_index_rebuilt: false,
        };
        let report = rendered(Some(&snapshot), &status(), &[], None);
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
            rendered(None, &status, &[], None)
        };
        assert!(kept(0).contains("one a day for 0 days)"), "{}", kept(0));
        assert!(kept(1).contains("one a day for 1 day)"), "{}", kept(1));
        assert!(kept(2).contains("one a day for 2 days)"), "{}", kept(2));
    }

    #[test]
    fn task_detail_aligns_its_fields() {
        let task = Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            id: TaskId::from_uuid(Uuid::nil()),
            project_id: ProjectId::from_uuid(Uuid::nil()),
            parent_id: None,
            title: "t".into(),
            notes_md: String::new(),
            due_date: NaiveDate::from_ymd_opt(2026, 10, 7),
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        };
        let today = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
        let detail = task_detail(&task, "foo", &[], today, &plain(), &StageNames::default());
        assert!(
            detail.contains("\nid       00000000-0000-0000-0000-000000000000\n"),
            "{detail}"
        );
        assert!(
            detail.contains("\nproject  foo\ndue      2026-10-07"),
            "{detail}"
        );
    }

    fn comment(n: u128, body: &str) -> Comment {
        Comment {
            id: CommentId::from_uuid(Uuid::from_u128(n)),
            task_id: TaskId::from_uuid(Uuid::nil()),
            body_md: body.into(),
            author: String::new(),
            created_at: Utc.with_ymd_and_hms(2026, 11, 12, 9, 10, 0).unwrap(),
            ..Comment::default()
        }
    }

    #[test]
    fn a_comment_shows_its_id_and_time_then_its_body_indented() {
        let block = comment_block(
            &comment(0x00ab_c123, "an *idea*\n\nover\u{1b}[2J lines\n"),
            &[],
            &Utc,
            &plain(),
        );
        assert_eq!(
            block,
            "abc123  2026-11-12 09:10\n  an *idea*\n\n  over\\u{1b}[2J lines"
        );
        assert_eq!(comment_list(&[], &plain()), "No comments.");
        let two = comment_list(&[comment(1, "a"), comment(2, "b")], &plain());
        assert!(two.contains("\n  a\n\n000002  "), "{two}");
    }

    #[test]
    fn task_detail_ends_with_its_comments() {
        let mut task = standup_task("t", ProjectId::from_uuid(Uuid::nil()));
        let today = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
        assert!(
            !task_detail(&task, "foo", &[], today, &plain(), &StageNames::default())
                .contains("Comments")
        );
        task.comments = vec![comment(1, "first"), comment(2, "second")];
        let detail = task_detail(&task, "foo", &[], today, &plain(), &StageNames::default());
        let (_, comments) = detail.split_once("\n\nComments\n000001  ").unwrap();
        assert!(comments.ends_with("\n  second"), "{detail}");
    }

    #[test]
    fn comment_results_name_the_comment_and_its_task() {
        let task = standup_task("x\u{1b}[2Jy", ProjectId::from_uuid(Uuid::nil()));
        assert_eq!(
            comment_added(&comment(0x00ab_c123, "hi"), &task, &plain()),
            format!("Added comment abc123 to {} x\\u{{1b}}[2Jy", task.short_id())
        );
        let deleted = ["abc123".to_string(), "d\u{7}".to_string()];
        assert_eq!(
            comments_deleted(&deleted, &plain()),
            "Deleted comment abc123\nDeleted comment d\\u{7}"
        );
    }

    fn label(name: &str, color: Rgb, description: &str) -> Label {
        Label {
            id: LabelId::now_v7(),
            project_id: ProjectId::from_uuid(Uuid::nil()),
            name: name.into(),
            color,
            description: description.into(),
        }
    }

    #[test]
    fn task_lines_show_labels_after_the_title() {
        let mut task = standup_task("fix it", ProjectId::from_uuid(Uuid::nil()));
        task.notes_md = "why".into();
        task.labels = vec![
            label("type/bug", Rgb::new(0x53, 0x19, 0xe7), ""),
            label("ui", Rgb::new(0xfb, 0xca, 0x04), ""),
        ];
        let today = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
        let line = task_line(&task, today, 0, &plain(), &StageNames::default());
        assert!(line.ends_with(" fix it [type/bug] [ui] ≡"), "{line}");

        // A pill in the label's color, with the text color that contrasts with it.
        let colored = task_line(
            &task,
            today,
            0,
            &Style { color: true },
            &StageNames::default(),
        );
        assert!(
            colored.contains("\x1b[38;2;255;255;255;48;2;83;25;231m type/bug \x1b[0m"),
            "{colored:?}"
        );
        assert!(
            colored.contains("\x1b[38;2;0;0;0;48;2;251;202;4m ui \x1b[0m"),
            "{colored:?}"
        );
    }

    #[test]
    fn task_lines_mark_notes_and_comments_after_the_title() {
        let today = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
        let mut task = standup_task("fix it", ProjectId::from_uuid(Uuid::nil()));
        let colored = |task: &Task| {
            task_line(
                task,
                today,
                0,
                &Style { color: true },
                &StageNames::default(),
            )
        };
        // No mark adds no escape codes either: the line ends right after the title.
        assert!(task_line(&task, today, 0, &plain(), &StageNames::default()).ends_with(" fix it"));
        assert!(colored(&task).ends_with(" fix it"), "{:?}", colored(&task));

        task.comments = vec![comment(1, "seen")];
        assert!(
            task_line(&task, today, 0, &plain(), &StageNames::default()).ends_with(" fix it ❝")
        );
        assert!(colored(&task).ends_with(" fix it\x1b[2m ❝\x1b[0m"));
        task.notes_md = "why".into();
        assert!(
            task_line(&task, today, 0, &plain(), &StageNames::default()).ends_with(" fix it ≡ ❝")
        );
        task.comments.clear();
        assert!(
            task_line(&task, today, 0, &plain(), &StageNames::default()).ends_with(" fix it ≡")
        );
    }

    #[test]
    fn task_lines_mark_links_after_the_title() {
        use nudo_core::model::{LinkId, LinkKind, LinkState, TaskLink};
        let today = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
        let mut task = standup_task("fix it", ProjectId::from_uuid(Uuid::nil()));
        task.links = vec![TaskLink {
            id: LinkId::from_uuid(Uuid::from_u128(1)),
            source: "github:github.com/xleon/nudo".into(),
            kind: LinkKind::Issue,
            remote_id: "1".into(),
            url: "https://github.com/xleon/nudo/issues/1".into(),
            title: "Remote".into(),
            state: LinkState::Open,
            name: String::new(),
        }];
        assert!(
            task_line(&task, today, 0, &plain(), &StageNames::default()).ends_with(" fix it ⎇")
        );
        task.notes_md = "why".into();
        assert!(
            task_line(&task, today, 0, &plain(), &StageNames::default()).ends_with(" fix it ≡ ⎇")
        );
    }

    #[test]
    fn label_table_lines_up_counts_and_shows_descriptions() {
        assert_eq!(label_table(&[], &plain()), "No labels.");
        let summary = |name: &str, open_tasks, description: &str| LabelSummary {
            label: label(name, Rgb::new(0, 0x75, 0xca), description),
            open_tasks,
        };
        let labels = [
            summary("bug", 3, "Something is broken"),
            summary("优先级", 12, ""),
        ];
        assert_eq!(
            label_table(&labels, &plain()),
            "[bug]       3  Something is broken\n[优先级]   12"
        );
    }

    pub(crate) fn standup_task(title: &str, project: ProjectId) -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            id: TaskId::now_v7(),
            project_id: project,
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.0,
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

    /// A title that sets the window title, clears the screen and paints fake red text.
    const HOSTILE_TITLE: &str = "x\u{1b}]0;pwned\u{7}y\u{1b}[2Jz\u{1b}[31mfake";
    const ESCAPED_TITLE: &str = "x\\u{1b}]0;pwned\\u{7}y\\u{1b}[2Jz\\u{1b}[31mfake";

    #[test]
    fn titles_parents_and_projects_print_with_their_control_characters_escaped() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 8).unwrap();
        let task = Task {
            notes_md: "first\n\tindented \u{1b}[2J\u{9b}31m".into(),
            ..standup_task(HOSTILE_TITLE, ProjectId::from_uuid(Uuid::nil()))
        };

        let line = task_line_under(
            &task,
            Some("par\u{1b}[8ment"),
            today,
            0,
            &plain(),
            &StageNames::default(),
        );
        assert!(
            line.ends_with(&format!("par\\u{{1b}}[8ment › {ESCAPED_TITLE} ≡")),
            "{line}"
        );
        // With colors, the only escape sequences are the ones the style adds.
        let colored = task_line(
            &task,
            today,
            0,
            &Style { color: true },
            &StageNames::default(),
        );
        assert!(colored.contains(ESCAPED_TITLE), "{colored:?}");
        assert!(!colored.contains("\u{1b}]") && !colored.contains('\u{7}'));

        let detail = task_detail(
            &task,
            "pro\u{1b}[2Jject",
            &[],
            today,
            &plain(),
            &StageNames::default(),
        );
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
        let synced = rendered(None, &status(), &folders, Some(true));
        assert!(!synced.contains("only on this disk"), "{synced}");

        let none = rendered(None, &status(), &[], Some(false));
        assert!(
            none.contains("nudo config set backup.dir <folder>"),
            "{none}"
        );

        let some = rendered(None, &status(), &folders, Some(false));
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
        let report = rendered(None, &status(), &folders, Some(false));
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
        let report = rendered(None, &status, &[], None);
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
        let report = rendered(None, &BackupStatus::disabled(), &[], None);
        assert!(report.starts_with("Backups are disabled."), "{report}");
    }

    fn project(name: &str, kind: ProjectKind) -> Project {
        Project {
            id: ProjectId::now_v7(),
            key: "KEY".into(),
            name: name.into(),
            kind,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            archived_at: None,
            stages: Vec::new(),
        }
    }

    fn summary(name: &str) -> ProjectSummary {
        ProjectSummary {
            project: project(name, ProjectKind::Git),
            open_tasks: 7,
            overdue_tasks: 0,
        }
    }

    #[test]
    fn project_names_line_up_by_display_width() {
        let summaries = ["nudo", "收件箱", "项目 a"].map(summary);
        let rows: Vec<ProjectRow> = summaries
            .iter()
            .map(|summary| ProjectRow {
                summary,
                paths: Vec::new(),
                missing_path: false,
            })
            .collect();
        let table = project_table(&rows, false, &plain());
        let columns: Vec<usize> = table
            .lines()
            .map(|line| display_width(&line[..line.find("KEY").unwrap()]))
            .collect();
        assert_eq!(columns.len(), 3, "{table}");
        assert!(columns.iter().all(|c| *c == columns[0]), "{table}");
    }

    #[test]
    fn project_table_marks_missing_paths_and_says_when_there_are_none() {
        assert_eq!(project_table(&[], true, &plain()), "No projects.");
        let summary = summary("notes");
        let rows = [ProjectRow {
            summary: &summary,
            paths: vec!["/nudo-test/gone"],
            missing_path: true,
        }];
        assert_eq!(
            project_table(&rows, false, &plain()),
            "notes    7  KEY  (path missing, see `nudo link`)"
        );
        assert_eq!(
            project_table(&rows, true, &plain()),
            "notes    7  KEY  (path missing, see `nudo link`)\n  \
             /nudo-test/gone  (path missing, see `nudo link`)"
        );
    }

    fn identity(kind: ProjectKind, root: &str) -> ProjectIdentity {
        ProjectIdentity {
            key: root.into(),
            aliases: Vec::new(),
            name: "notes".into(),
            kind,
            root: PathBuf::from(root),
        }
    }

    #[test]
    fn project_initialized_names_the_project_its_parent_and_the_nested_ones() {
        let outcome = InitOutcome {
            project: project("notes", ProjectKind::Dir),
            nested_paths: vec!["/home/me/notes/a\u{1b}[2J".into()],
            parent: Some(project("home", ProjectKind::Dir)),
        };
        assert_eq!(
            project_initialized(
                &outcome,
                &identity(ProjectKind::Dir, "/home/me/notes"),
                &plain()
            ),
            "Project notes at /home/me/notes\n\
             It is inside project home, whose tasks stay there.\n\
             These projects inside it keep their own tasks:\n  \
             /home/me/notes/a\\u{1b}[2J"
        );
        let repo = InitOutcome {
            parent: None,
            ..outcome
        };
        assert_eq!(
            project_initialized(&repo, &identity(ProjectKind::Git, "/src/nudo"), &plain()),
            "notes is a git repo: it is a project already.\n\
             The repo took over these projects; their tasks only show in global views:\n  \
             /home/me/notes/a\\u{1b}[2J"
        );
        let alone = InitOutcome {
            nested_paths: Vec::new(),
            ..repo
        };
        assert_eq!(
            project_initialized(&alone, &identity(ProjectKind::Git, "/src/nudo"), &plain()),
            "notes is a git repo: it is a project already."
        );
    }

    #[test]
    fn project_linked_says_whether_the_path_was_added_or_replaced() {
        let notes = project("notes", ProjectKind::Dir);
        let root = Path::new("/home/me/notes");
        assert_eq!(
            project_linked(&notes, root, None, true, &plain()),
            "Project notes is now also at /home/me/notes"
        );
        assert_eq!(
            project_linked(&notes, root, Some("home"), false, &plain()),
            "Project notes is now at /home/me/notes\n\
             It is inside project home, whose tasks stay there."
        );
    }

    #[test]
    fn small_command_results_read_as_before() {
        let old = project("old\u{7}name", ProjectKind::Dir);
        let new = project("new", ProjectKind::Dir);
        assert_eq!(
            project_renamed(&old, &new, &plain()),
            "Renamed old\\u{7}name to new"
        );
        let task = standup_task("x\u{1b}[2Jy", ProjectId::from_uuid(Uuid::nil()));
        assert_eq!(
            deleted_line(&task, &plain()),
            format!("Deleted {} x\\u{{1b}}[2Jy", task.short_id())
        );
        let server = "http://127.0.0.1:7878";
        assert_eq!(
            stopped(true, server),
            "Stopped nudod at http://127.0.0.1:7878"
        );
        assert_eq!(
            stopped(false, server),
            "nudod is not running at http://127.0.0.1:7878"
        );
    }

    #[test]
    fn config_contents_lists_the_keys_only_when_the_file_is_empty() {
        let file = |content: &str| ConfigFile {
            content: content.into(),
            path: "/home/me/.config/nudo/config.toml".into(),
            unknown_keys: Vec::new(),
        };
        assert_eq!(
            config_contents(&file("server = \"x\"\n\n")),
            "# /home/me/.config/nudo/config.toml\nserver = \"x\""
        );
        assert_eq!(
            config_contents(&file(" \n")),
            format!(
                "/home/me/.config/nudo/config.toml is empty or missing. Keys:\n{}",
                config_file::key_list()
            )
        );
    }

    #[test]
    fn config_value_says_where_the_value_comes_from() {
        let cases = [
            (
                "backup.dir",
                None,
                Source::Default,
                "(not set; nudod uses backups/ next to its database)",
            ),
            ("token", None, Source::Default, "(not set)"),
            ("backup.dir", None, Source::File, "(not set)"),
            (
                "server",
                Some("http://x"),
                Source::Env,
                "http://x (from NUDO_SERVER)",
            ),
            ("backup.keep", Some("10"), Source::Default, "10 (default)"),
            ("backup.keep", Some("5"), Source::File, "5"),
        ];
        for (key, value, source, shown) in cases {
            assert_eq!(config_value(key, value, source), shown, "{key}");
        }
        assert_eq!(config_changed("lang", None), "Saved lang.");
        assert_eq!(
            config_changed("backup.dir", Some("Restarted the local nudod to apply it.")),
            "Saved backup.dir.\nRestarted the local nudod to apply it."
        );
    }
}
