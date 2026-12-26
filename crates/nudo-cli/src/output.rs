//! What commands print on stdout. Each command builds one typed value, and [`emit`]
//! prints it as JSON with `--json` or as the text one of the functions here renders for
//! a person (data on stdout; errors go to stderr, from `main`).
//!
//! User text (titles, notes, snippets, project names) is escaped with
//! [`nudo_core::text`] before it is printed, field by field: rows stored before the store
//! refused control characters must not reach the terminal as escape sequences.

use std::collections::HashMap;
use std::io::{self, Write};

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use nudo_core::model::{Comment, InitOutcome, Label, Project, ProjectId, SearchHit, Task, TaskId};
use nudo_core::text::escape_line;
use serde::Serialize;
use unicode_segmentation::UnicodeSegmentation;

use crate::error::{Error, Result};
use crate::width::{display_width, pad_to_width};

mod ansi;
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
mod style;
pub(crate) mod table;
pub(crate) mod theme;

pub use backup::backup_report;
pub use config::{config_changed, config_contents, config_value};
pub use detail::task_detail;
use due::due_label;
pub(crate) use due::with_time;
use group::group_lines;
pub(crate) use group::subtree;
pub(crate) use projects::is_no_folder_key;
pub use projects::{
    label_deleted, label_recolored, label_renamed, label_table, project_deleted,
    project_initialized, project_linked, project_renamed, project_table, shown_path,
};
use stage::StageNames;
pub use standup::standup;
pub use style::Style;
#[allow(
    unused_imports,
    reason = "the symbols are used by the commands that follow in this series"
)]
pub(crate) use style::symbols;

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
impl JsonOutput for Label {}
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

/// What turns tasks into text: the client's `today`, the colors and the stage names. They
/// travel together through every task listing.
pub struct Render<'a> {
    pub today: NaiveDate,
    pub style: &'a Style,
    pub stages: &'a StageNames,
}

/// One line per task, subtasks indented under their parent. With `projects`, tasks are
/// grouped under a header per project (global view).
pub fn task_list(
    tasks: &[Task],
    projects: Option<&HashMap<ProjectId, String>>,
    render: &Render,
) -> String {
    task_list_with(tasks, projects, render, &[], |_| None)
}

/// Like [`task_list`], with the matching excerpt of the notes under each task that has one
/// and the words of `query` highlighted where they start a word of a title.
pub fn search_results(
    query: &str,
    hits: &[SearchHit],
    projects: Option<&HashMap<ProjectId, String>>,
    render: &Render,
) -> String {
    let tasks: Vec<Task> = hits.iter().map(|h| h.task.clone()).collect();
    let snippets: HashMap<TaskId, &str> = hits
        .iter()
        .filter_map(|h| Some((h.task.id, h.snippet.as_deref()?)))
        .collect();
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    task_list_with(&tasks, projects, render, &words, |task| {
        snippets.get(&task.id).map(|s| snippet(s, render.style))
    })
}

/// [`task_list`], with the line `below` gives for a task, if any, shown under it and
/// aligned with its title, and the lowercase `words` highlighted in the titles.
fn task_list_with(
    tasks: &[Task],
    projects: Option<&HashMap<ProjectId, String>>,
    render: &Render,
    words: &[String],
    below: impl Fn(&Task) -> Option<String>,
) -> String {
    if tasks.is_empty() {
        return render.style.dim(&fl!("cli-no-tasks"));
    }
    let mut out = Vec::new();
    for (project_id, group) in &group_by_project(tasks) {
        if let Some(names) = projects {
            if !out.is_empty() {
                out.push(String::new());
            }
            let name = names.get(project_id).map_or("?", String::as_str);
            out.push(project_header(name, group.len(), render.style));
        }
        group_lines(group, &mut |task, depth| {
            out.push(task_line_marked(task, None, depth, render, words));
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

/// The name of a project in bold and the accent colour, with how many tasks it has in a
/// listing.
fn project_header(name: &str, len: usize, style: &Style) -> String {
    format!(
        "{} {}",
        style.bold(&style.accent(name)),
        style.dim(&len.to_string())
    )
}

/// The levels that are indented, 4 columns each; a deeper task says its level instead.
const INDENTED_LEVELS: usize = 6;

/// What goes before the check mark of a task at `depth`, which counts from 0.
fn indent(depth: usize, style: &Style) -> String {
    let spaces = "    ".repeat(depth.min(INDENTED_LEVELS - 1));
    if depth < INDENTED_LEVELS {
        return spaces;
    }
    format!("{spaces}{}", style.dim(&format!("{}› ", depth + 1)))
}

/// `line` under the line of `task`, aligned with its title: past the indent, the check
/// mark and the short id.
fn aligned_below(task: &Task, depth: usize, line: &str) -> String {
    let indent = indent(depth, &Style::unpainted());
    let width = display_width(&indent) + 2 + display_width(&task.short_id()) + 1;
    format!("{}{line}", " ".repeat(width))
}

/// `list` under `header` in bold, if there is one: the project a listing is limited to.
pub fn under_header(header: Option<&str>, list: String, style: &Style) -> String {
    match header {
        Some(header) => format!("{}\n{list}", style.bold(header)),
        None => list,
    }
}

/// A notes excerpt, dimmed, with its `**bold**` matches in bold and the accent colour.
fn snippet(text: &str, style: &Style) -> String {
    escape_line(text)
        .split("**")
        .enumerate()
        .filter(|(_, part)| !part.is_empty())
        .map(|(i, part)| {
            if i % 2 == 1 {
                style.bold(&style.accent(part))
            } else {
                style.dim(part)
            }
        })
        .collect()
}

/// Which of the `graphemes` are part of a match of one of the lowercase `words` at the start
/// of a word. A match covers whole graphemes: one that ends inside a grapheme (`cafe` in
/// `cafe` + U+0301) takes all of it, and a grapheme after a letter never starts a word.
fn matched_graphemes(graphemes: &[&str], words: &[String]) -> Vec<bool> {
    let lower: Vec<String> = graphemes.iter().map(|g| g.to_lowercase()).collect();
    let mut marked = vec![false; graphemes.len()];
    for word in words.iter().filter(|w| !w.is_empty()) {
        for start in (0..graphemes.len()).filter(|&i| starts_word(graphemes, i)) {
            if let Some(end) = match_end(&lower[start..], word) {
                marked[start..start + end].fill(true);
            }
        }
    }
    marked
}

/// Whether the grapheme at `i` starts a word: the first, or one after a non-letter.
fn starts_word(graphemes: &[&str], i: usize) -> bool {
    i == 0
        || !graphemes[i - 1]
            .chars()
            .next()
            .is_some_and(char::is_alphanumeric)
}

/// How many of the lowercase `graphemes` the start of them that spells `word` covers, whole
/// graphemes included; `None` when they do not start with it.
fn match_end(graphemes: &[String], word: &str) -> Option<usize> {
    if !graphemes.concat().starts_with(word) {
        return None;
    }
    let len = word.chars().count();
    let mut covered = 0;
    graphemes
        .iter()
        .position(|g| {
            covered += g.chars().count();
            covered >= len
        })
        .map(|last| last + 1)
}

/// `text` with each of the lowercase `words` in bold and the accent colour where it starts a
/// word, as the search matches (case-insensitive; accents are not folded). Unpainted
/// without colour or `words`.
fn highlight_words(text: &str, words: &[String], style: &Style) -> String {
    if words.is_empty() || !style.is_colour() {
        return text.to_string();
    }
    let graphemes: Vec<&str> = text.graphemes(true).collect();
    let marked = matched_graphemes(&graphemes, words);
    let mut out = String::new();
    let mut i = 0;
    while i < graphemes.len() {
        let j = (i..graphemes.len())
            .find(|&j| marked[j] != marked[i])
            .unwrap_or(graphemes.len());
        let part: String = graphemes[i..j].concat();
        out += &if marked[i] {
            style.bold(&style.accent(&part))
        } else {
            part
        };
        i = j;
    }
    out
}

pub fn task_line(task: &Task, depth: usize, render: &Render) -> String {
    task_line_under(task, None, depth, render)
}

/// [`task_line`], with the title of the task's `parent`, dimmed, before its own.
fn task_line_under(task: &Task, parent: Option<&str>, depth: usize, render: &Render) -> String {
    task_line_marked(task, parent, depth, render, &[])
}

/// [`task_line_under`], with the lowercase `words` highlighted where they start a word of
/// the title.
fn task_line_marked(
    task: &Task,
    parent: Option<&str>,
    depth: usize,
    render: &Render,
    words: &[String],
) -> String {
    let Render {
        today,
        style,
        stages,
    } = *render;
    let indent = indent(depth, style);
    let title = escape_line(&task.title);
    let (check, mut title) = if task.is_completed() {
        (style.done("◉"), style.dim(&title))
    } else {
        ("○".to_string(), highlight_words(&title, words, style))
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
        .map(|id| {
            style.confirm(&fl!(
                "cli-comment-deleted",
                id = style.dim(&escape_line(id))
            ))
        })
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
    use crate::theme;
    use chrono::FixedOffset;
    use nudo_core::model::{CommentId, LabelId, Rgb, StageDef, StageId};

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
        Style::plain()
    }

    /// A [`Render`] of `today` without colors or stage names.
    pub(crate) fn plain_render(today: NaiveDate) -> Render<'static> {
        render_with(today, Style::plain())
    }

    /// [`plain_render`], with colors.
    pub(crate) fn color_render(today: NaiveDate) -> Render<'static> {
        render_with(today, Style::coloured())
    }

    fn render_with(today: NaiveDate, style: Style) -> Render<'static> {
        // Leaked: the few bytes of a test's style, so a `Render` needs no owner.
        Render {
            today,
            style: Box::leak(Box::new(style)),
            stages: Box::leak(Box::new(StageNames::default())),
        }
    }

    #[test]
    fn task_detail_aligns_its_fields() {
        let task = Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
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
        let detail = task_detail(&task, "foo", &[], &plain_render(today));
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
        assert!(!task_detail(&task, "foo", &[], &plain_render(today)).contains("Comments"));
        task.comments = vec![comment(1, "first"), comment(2, "second")];
        let detail = task_detail(&task, "foo", &[], &plain_render(today));
        let (_, comments) = detail.split_once("\n\nComments\n000001  ").unwrap();
        assert!(comments.ends_with("\n  second"), "{detail}");
    }

    fn dark_render(today: NaiveDate) -> Render<'static> {
        render_with(
            today,
            Style::themed(crate::theme::default_styles(false), true),
        )
    }

    fn visible(text: &str) -> String {
        text.replace('\x1b', "\u{241b}")
    }

    #[test]
    fn a_coloured_card_bolds_the_title_and_renders_the_notes() {
        let mut task = standup_task("fix it", ProjectId::from_uuid(Uuid::nil()));
        task.notes_md = "Some **bold** and `code`.\n\n- one\n- two".into();
        task.due_date = NaiveDate::from_ymd_opt(2026, 10, 7);
        task.id = TaskId::from_uuid(Uuid::from_u128(0x00ab_c123));
        let today = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
        let detail = task_detail(&task, "foo", &[], &dark_render(today));
        insta::assert_snapshot!(visible(&detail));
        task.comments = vec![Comment {
            author: "Agent".into(),
            ..comment(1, "an *idea*\n\n> quoted")
        }];
        let detail = task_detail(&task, "foo", &[], &dark_render(today));
        assert!(detail.contains("\x1b[1mComments\x1b[0m\n"), "{detail:?}");
        // Without colour the notes and the comment stay as written.
        let plain = task_detail(&task, "foo", &[], &plain_render(today));
        assert!(plain.contains("Some **bold** and `code`."), "{plain}");
        assert!(plain.contains("\n  an *idea*\n"), "{plain}");
    }

    #[test]
    fn a_coloured_comment_has_its_author_highlighted_and_its_body_rendered() {
        let style = Style::themed(crate::theme::default_styles(false), true);
        let mut c = comment(0x00ab_c123, "an *idea*\u{1b}[2J\n\n1. first\n2. second");
        c.author = "Ana".into();
        let block = comment_block(&c, &[], &Utc, &style);
        assert!(!block.contains("\x1b[2J"), "{block:?}");
        insta::assert_snapshot!(visible(&block));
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
    fn the_indent_stops_at_the_sixth_level_and_then_says_the_level() {
        let today = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
        let mut tasks: Vec<Task> = Vec::new();
        for level in 1..=8 {
            let mut task = standup_task(&format!("t{level}"), ProjectId::from_uuid(Uuid::nil()));
            task.parent_id = tasks.last().map(|t| t.id);
            tasks.push(task);
        }
        let list = task_list(&tasks, None, &plain_render(today));
        let starts: Vec<&str> = list
            .lines()
            .map(|line| &line[..line.find('○').unwrap()])
            .collect();
        let spaces = |n: usize| " ".repeat(n);
        let expected = [0, 4, 8, 12, 16, 20].map(spaces);
        assert_eq!(starts[..6], expected);
        let deeper = [7, 8].map(|level| format!("{}{level}› ", spaces(20)));
        assert_eq!(starts[6..], deeper);

        // What goes under a line is still aligned with its title.
        let title = list.lines().last().unwrap();
        let below = aligned_below(&tasks[7], 7, "t8");
        assert_eq!(
            display_width(&below),
            display_width(title),
            "{title}\n{below}"
        );

        let colored = task_list(&tasks, None, &color_render(today));
        let dimmed = Style::coloured().dim("7› ");
        assert!(colored.contains(&dimmed), "{colored:?}");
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
        let line = task_line(&task, 0, &plain_render(today));
        assert!(line.ends_with(" fix it [type/bug] [ui] ≡"), "{line}");

        // A pill in the label's color, with the text color that contrasts with it.
        let colored = task_line(&task, 0, &color_render(today));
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
        let colored = |task: &Task| task_line(task, 0, &color_render(today));
        // No mark adds no escape codes either: the line ends right after the title.
        assert!(task_line(&task, 0, &plain_render(today)).ends_with(" fix it"));
        assert!(colored(&task).ends_with(" fix it"), "{:?}", colored(&task));

        task.comments = vec![comment(1, "seen")];
        assert!(task_line(&task, 0, &plain_render(today)).ends_with(" fix it ❝"));
        assert!(colored(&task).ends_with(" fix it\x1b[2m ❝\x1b[0m"));
        task.notes_md = "why".into();
        assert!(task_line(&task, 0, &plain_render(today)).ends_with(" fix it ≡ ❝"));
        task.comments.clear();
        assert!(task_line(&task, 0, &plain_render(today)).ends_with(" fix it ≡"));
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
        assert!(task_line(&task, 0, &plain_render(today)).ends_with(" fix it ⎇"));
        task.notes_md = "why".into();
        assert!(task_line(&task, 0, &plain_render(today)).ends_with(" fix it ≡ ⎇"));
    }

    pub(crate) fn standup_task(title: &str, project: ProjectId) -> Task {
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

        let line = task_line_under(&task, Some("par\u{1b}[8ment"), 0, &plain_render(today));
        assert!(
            line.ends_with(&format!("par\\u{{1b}}[8ment › {ESCAPED_TITLE} ≡")),
            "{line}"
        );
        // With colors, the only escape sequences are the ones the style adds.
        let colored = task_line(&task, 0, &color_render(today));
        assert!(colored.contains(ESCAPED_TITLE), "{colored:?}");
        assert!(!colored.contains("\u{1b}]") && !colored.contains('\u{7}'));

        let detail = task_detail(&task, "pro\u{1b}[2Jject", &[], &plain_render(today));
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
        let style = Style::coloured();
        let bold = snippet("**ma\u{1b}tch**", &style);
        assert_eq!(
            bold,
            format!("\u{1b}[1m{}\u{1b}[0m", style.accent("ma\\u{1b}tch"))
        );
    }

    /// A project with the template stages, one of them (`ready`) with a colour of its own.
    fn project_with_stages() -> Project {
        let mut stages = [StageDef::MANDATORY.to_vec(), StageDef::TEMPLATE.to_vec()].concat();
        let ready = stages.iter_mut().find(|s| s.id == StageId::READY).unwrap();
        (ready.tone, ready.color) = (None, Rgb::new(1, 2, 3));
        serde_json::from_value(serde_json::json!({
            "id": "0190a8a0-0000-7000-8000-000000000001", "key": "k", "name": "n", "kind": "dir",
            "created_at": "2026-11-09T00:00:00Z", "updated_at": "2026-11-09T00:00:00Z",
            "stages": stages,
        }))
        .unwrap()
    }

    /// Tasks of a listing that cover every colour of it: overdue, today, a stage by tone and
    /// one by colour, a done task and a subtask.
    fn listing(project: &Project) -> Vec<Task> {
        let task = |title: &str, due: Option<&str>, stage| Task {
            // Fixed ids, so the snapshot does not change from run to run.
            id: TaskId::from_uuid(Uuid::from_u128(title.len() as u128 + 0x00ab_c000)),
            project_id: project.id,
            due_date: due.map(|d| d.parse().unwrap()),
            stage,
            ..standup_task(title, project.id)
        };
        let mut done = task("shipped docker image", None, None);
        done.completed_at = Some(Utc::now());
        let parent = task("Docker setup", Some("2026-10-01"), Some(StageId::ON_REVIEW));
        let mut child = task(
            "pin Dockerfile base",
            Some("2026-10-02"),
            Some(StageId::READY),
        );
        child.parent_id = Some(parent.id);
        vec![
            parent,
            child,
            task("write docs", Some("2026-10-03"), None),
            done,
        ]
    }

    fn themed_render(today: NaiveDate, stages: &StageNames) -> Render<'_> {
        Render {
            today,
            style: Box::leak(Box::new(Style::themed(theme::default_styles(false), true))),
            stages,
        }
    }

    #[test]
    fn a_global_listing_paints_headers_dates_and_stages() {
        let project = project_with_stages();
        let tasks = listing(&project);
        let names = StageNames::from_projects([&project]);
        let today = NaiveDate::from_ymd_opt(2026, 10, 2).unwrap();
        let projects = HashMap::from([(project.id, "nudo".to_string())]);

        let plain = task_list(&tasks, Some(&projects), &render_with(today, Style::plain()));
        assert!(plain.starts_with("nudo 4\n"), "{plain}");
        assert!(plain.contains("| overdue 2026-10-01"), "{plain}");
        assert!(plain.contains("| today"), "{plain}");
        assert!(plain.contains("(in review)"), "{plain}");
        insta::assert_snapshot!(task_list(
            &tasks,
            Some(&projects),
            &themed_render(today, &names)
        ));
    }

    #[test]
    fn a_search_highlights_the_words_of_the_query_in_titles_and_notes() {
        let project = project_with_stages();
        let tasks = listing(&project);
        let hits: Vec<SearchHit> = tasks
            .into_iter()
            .map(|task| SearchHit {
                snippet: (task.title == "write docs").then(|| "…run **docker** build…".into()),
                task,
            })
            .collect();
        let names = StageNames::default();
        let today = NaiveDate::from_ymd_opt(2026, 10, 2).unwrap();

        let plain = search_results("DOCKER", &hits, None, &render_with(today, Style::plain()));
        assert!(plain.contains("Docker setup"), "{plain}");
        assert!(plain.contains("\n         …run docker build…\n"), "{plain}");
        insta::assert_snapshot!(search_results(
            "DOCKER",
            &hits,
            None,
            &themed_render(today, &names)
        ));
    }

    #[test]
    fn words_are_highlighted_only_where_they_start_a_word() {
        let style = Style::themed(theme::default_styles(false), true);
        let words = vec!["doc".to_string(), "é".to_string()];
        let out = highlight_words("Dockerfile in dedoc Éa", &words, &style);
        assert_eq!(out.matches("\x1b[1m").count(), 2, "{out:?}");
        assert!(out.contains("dedoc"), "{out:?}");
        assert_eq!(highlight_words("Docker", &words, &Style::plain()), "Docker");
        assert_eq!(highlight_words("Docker", &[], &style), "Docker");
    }

    #[test]
    fn a_highlight_never_splits_a_grapheme() {
        let style = Style::themed(theme::default_styles(false), true);
        let bold = |text: &str| style.bold(&style.accent(text));
        let words = vec!["cafe".to_string()];
        // The match ends before the combining accent: the whole grapheme is highlighted.
        assert_eq!(
            highlight_words("cafe\u{301} bar", &words, &style),
            format!("{} bar", bold("cafe\u{301}"))
        );
        // A combining accent is not a word boundary: `cole` does not start a word.
        let words = vec!["cole".to_string()];
        assert_eq!(
            highlight_words("e\u{301}cole", &words, &style),
            "e\u{301}cole"
        );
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
