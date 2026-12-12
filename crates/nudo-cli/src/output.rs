//! What commands print on stdout. Each command builds one typed value, and [`emit`]
//! prints it as JSON with `--json` or as the text one of the functions here renders for
//! a person (data on stdout; errors go to stderr, from `main`).
//!
//! User text (titles, notes, snippets, project names) is escaped with
//! [`nudo_core::text`] before it is printed, field by field: rows stored before the store
//! refused control characters must not reach the terminal as escape sequences.

use std::collections::HashMap;
use std::io::{self, IsTerminal, Write};

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use nudo_core::model::{Comment, InitOutcome, Label, Project, ProjectId, SearchHit, Task, TaskId};
use nudo_core::text::escape_line;
use serde::Serialize;

use crate::error::{Error, Result};
use crate::width::{display_width, pad_to_width};

mod backup;
pub(crate) mod comments;
mod config;
pub(crate) mod deps;
pub(crate) mod detail;
mod due;
mod group;
pub(crate) mod links;
mod projects;
pub(crate) mod stage;
mod standup;

pub use backup::backup_report;
pub use config::{config_changed, config_contents, config_value};
pub use detail::task_detail;
use due::due_label;
pub(crate) use due::with_time;
use group::group_lines;
pub use projects::{
    label_table, project_deleted, project_initialized, project_linked, project_renamed,
    project_table, shown_path,
};
use stage::StageNames;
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
    title.push_str(&crate::output::deps::blocked_mark(task, style));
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

/// A task `nudo rm` deleted.
pub fn deleted_line(task: &Task, style: &Style) -> String {
    fl!(
        "cli-deleted",
        id = style.dim(&task.short_id()),
        title = escape_line(&task.title).into_owned()
    )
}

/// `nudo stop`: whether it `stopped` the nudod at `server` or none was running there.
pub fn stopped(stopped: bool, server: &str) -> String {
    if stopped {
        fl!("cli-stopped", server = server)
    } else {
        fl!("cli-not-running", server = server)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use chrono::FixedOffset;
    use nudo_core::model::{CommentId, LabelId, Rgb};

    use uuid::Uuid;

    use super::*;
    use crate::output::comments::{comment_block, comment_list};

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

    pub(crate) fn plain() -> Style {
        Style { color: false }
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

    pub(crate) fn label(name: &str, color: Rgb, description: &str) -> Label {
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
    fn column_pads_by_display_width() {
        let labels = ["项目".to_string(), "id".to_string()];
        assert_eq!(column(&labels[0], &labels, 2, "x"), "项目  x");
        assert_eq!(column(&labels[1], &labels, 2, "x"), "id    x");
    }

    #[test]
    fn small_command_results_read_as_before() {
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
}
