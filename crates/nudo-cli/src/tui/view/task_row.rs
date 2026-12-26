//! The rows of the list as drawn: a section header, or a task with its fold marker, check,
//! title, marks and pills. How tall each one is comes from `row_layout`, which this follows.

use std::borrow::Cow;

use nudo_core::model::{StageDef, Task};
use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};
use unicode_width::UnicodeWidthStr;

use super::row_layout::{ListRows, TitleColumns, pill_lines, pill_room, row_marks, title_space};
use super::row_pills::{clip_lines, marker_text, push_marker};
use crate::tui::app::select::TextRow;
use crate::tui::app::{Row, SectionKey, Subtasks};
use crate::tui::components::with_selection_bar;
use crate::tui::shared::anim::BlinkPhase;
use crate::tui::shared::markdown_inline;
use crate::tui::shared::text::{Join, wrap_spans_spaced_hanging};
use crate::tui::shared::theme::Theme;
use crate::tui::view::section_row::section_text;
use crate::tui::view::task_tree::{Branch, gutter};

/// The mark of a section whose tasks show.
pub(in crate::tui) const UNFOLDED: &str = "⏷";
/// The mark of a section whose tasks are folded away.
pub(in crate::tui) const FOLDED: &str = "⏵";
/// The marker, at the end of its row, of a task whose subtasks show: up, to fold them.
pub(in crate::tui) const SUBTASKS_SHOWN: &str = "⏶";
/// The marker of a task whose subtasks are folded away: down, to show them.
pub(in crate::tui) const SUBTASKS_FOLDED: &str = "⏷";

/// The style of a task's marks: bright on open tasks, faded with the rest of a completed
/// one.
pub(super) fn marks_style(task: &Task, theme: Theme) -> Style {
    if task.is_completed() {
        theme.dim()
    } else {
        Style::new().fg(theme.bright_text())
    }
}

/// A list row, with the selection bar when it is the selected one.
#[cfg(test)]
pub(in crate::tui) fn row_text(
    rows: &mut ListRows,
    row: &Row,
    section: Option<SectionKey>,
    selected: bool,
) -> Text<'static> {
    row_text_and_title(rows, row, section, (selected, Branch::NONE)).0
}

/// [`row_text`], and for a task the rows of its id and title as text, to select them.
pub(in crate::tui) fn row_text_and_title(
    rows: &mut ListRows,
    row: &Row,
    section: Option<SectionKey>,
    (selected, branch): (bool, Branch),
) -> (Text<'static>, Option<Vec<TextRow>>) {
    let (text, title) = unmarked_row_text(rows, row, section, (selected, branch));
    let text = if selected {
        with_selection_bar(text, rows.context.theme)
    } else {
        text
    };
    (text, title)
}

/// A list row without the selection bar: a section header, or a task (see [`task_text`]).
fn unmarked_row_text(
    rows: &mut ListRows,
    row: &Row,
    section: Option<SectionKey>,
    (selected, branch): (bool, Branch),
) -> (Text<'static>, Option<Vec<TextRow>>) {
    match row {
        Row::Section {
            key,
            title,
            count,
            more,
            collapsed,
        } => {
            let header = (*key, title.as_str(), *count, *more, *collapsed);
            (section_text(rows, header), None)
        }
        Row::Task {
            id,
            depth,
            subtasks,
        } => match rows.task(*id) {
            Some(task) => {
                let (text, title) =
                    task_text(rows, task, (*depth, *subtasks), section, (selected, branch));
                (text, Some(title))
            }
            None => (Text::raw(""), None),
        },
    }
}

/// The row of a task at `depth` with its `subtasks`, in `section`. Its due date is left out
/// when the section header already says it; see [`ListRows::pills`] for the pills, and
/// [`task_row_layout`] for where everything goes.
fn task_text(
    rows: &mut ListRows,
    task: &Task,
    (depth, subtasks): (u8, Subtasks),
    section: Option<SectionKey>,
    (selected, branch): (bool, Branch),
) -> (Text<'static>, Vec<TextRow>) {
    let context = rows.context;
    let def = task
        .stage
        .and_then(|stage| context.source.stage_def(task.project_id, stage));
    let (check, title_style) = check_and_title(task, def, context.theme, context.blink);
    let marks = row_marks(task, context.icons);
    // The lines of a title that wraps start under the id, not under the title, and the
    // pills go on the last of them or below it.
    let plan = rows.task_layout(task, (depth, subtasks), section);
    let width = rows.task_width(subtasks);

    let title = markdown_inline::inline(&task.title, context.theme);
    let mut layout = task_row_layout(
        title,
        plan.columns,
        if plan.inline { &[] } else { &plan.widths },
        marks.width(),
        width,
    );
    layout.pills_inline = plan.inline;
    let completed = task.is_completed();
    layout.title = layout
        .title
        .into_iter()
        .map(|row| title_spans(row, title_style, completed))
        .collect();
    let parts = TaskRowParts {
        indent: " ".repeat(2 + 3 * depth as usize),
        marker: Span::styled(
            marker_text(subtasks, context.icons),
            marker_style(subtasks, selected, context.theme),
        ),
        check,
        // The id is a span of its own, after the check: inside the title it would be read
        // as a link.
        id: context
            .ids
            .then(|| Span::styled(format!("[{}] ", task.short_id()), context.theme.dim())),
        project: plan.project.as_ref().map_or_else(Vec::new, |pill| {
            let mut spans = pill.spans(context.icons);
            spans.push(Span::raw(" "));
            spans
        }),
        marks,
        marks_style: marks_style(task, context.theme),
        pills: plan
            .pills
            .iter()
            .map(|pill| pill.spans(context.icons))
            .collect(),
        columns: plan.columns,
        branch,
        line: context.theme.dim(),
        width: rows.width,
    };
    task_row_text(layout, parts)
}

/// The color of a row's marker: what is hidden under it decides it when it counts, and
/// otherwise it is brighter on the selected row, where it is the one the keys fold.
pub(super) fn marker_style(subtasks: Subtasks, selected: bool, theme: Theme) -> Style {
    let below = match subtasks {
        Subtasks::Below { overdue: true, .. } => Some(theme.danger()),
        Subtasks::Below { waiting: true, .. } => Some(theme.warning()),
        _ => None,
    };
    match below {
        Some(color) => Style::new().fg(color),
        None if selected => Style::new().fg(theme.bright_text()),
        None => theme.dim(),
    }
}

/// Where the parts of a task row go, in columns.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::tui) struct TaskRowLayout {
    /// Title lines; the first sits after the check, the rest under the id.
    pub title: Vec<Vec<Span<'static>>>,
    /// Whether the marks follow the first title line (else the last).
    pub marks_on_first: bool,
    /// The pill lines below the title: the indices of the pills on each, in order.
    /// Empty when the task has no pills.
    pub pills: Vec<Vec<usize>>,
    /// Whether the pills follow the marks on the last title line instead of going below
    /// it (all of them; `pills` is then empty).
    pub pills_inline: bool,
    /// The column where the pills below the title start: under the id, in both densities.
    pub column: usize,
    /// For each title line, whether it starts after a break between words rather than
    /// inside a word that was cut; `false` for the first.
    pub spaced: Vec<bool>,
}

/// Lays out a task row `width` columns wide: `columns` for the indent, the check and the
/// id, and `marks_width` for the marks, with one free column at the end. The title
/// starts right after the check on the first line, and under the id on the lines after
/// it. Below it go the pills, `pill_widths` columns each, left to right and a space
/// apart, starting under the id; a pill that does not fit in the rest of a line starts
/// the next one, so none is cut here. When the pills go on the title
/// ([`TaskRowLayout::pills_inline`], set by the caller after this), `pill_widths` must
/// be empty: the caller has checked that all of them fit after the marks of the last
/// line.
pub(in crate::tui) fn task_row_layout(
    title: Vec<Span<'static>>,
    columns: TitleColumns,
    pill_widths: &[usize],
    marks_width: usize,
    width: usize,
) -> TaskRowLayout {
    let (title, spaced): (Vec<_>, Vec<_>) = wrap_spans_spaced_hanging(
        title,
        title_space(width, columns.first, marks_width),
        title_space(width, columns.rest, marks_width),
    )
    .into_iter()
    .unzip();
    let marks_on_first = title.len() <= 1;
    // The pills below the title start under the id.
    let column = columns.rest;
    TaskRowLayout {
        title,
        marks_on_first,
        pills: pill_lines(pill_widths, pill_room(width, column)),
        pills_inline: false,
        column,
        spaced,
    }
}

/// What goes in a task row besides its title, already styled.
struct TaskRowParts {
    /// The indent of its depth, before the check.
    indent: String,
    /// Its marker (see [`marker_text`]), at the end of its first line, before the free
    /// column; empty when it has none.
    marker: Span<'static>,
    check: Span<'static>,
    /// Its short id in brackets, when the ids show.
    id: Option<Span<'static>>,
    /// Its project and a space, before the id and the title in mixed views.
    project: Vec<Span<'static>>,
    /// The marks of a task with notes, comments or remotes, and their style.
    marks: Cow<'static, str>,
    marks_style: Style,
    /// Each pill's spans, in the order of the layout's indices.
    pills: Vec<Vec<Span<'static>>>,
    /// The columns where the title starts: the first line after the id, the lines after
    /// it under it.
    columns: TitleColumns,
    /// Its place in the tree of a parent and its subtasks, and the style of the lines.
    branch: Branch,
    line: Style,
    /// The row's columns, the marker's included.
    width: usize,
}

/// Builds a task row from its layout: the first title line after the indent and check,
/// continuation lines under the id, and the pills, a space between them: after the marks
/// on the last title line when the layout has them inline, else on lines below the
/// title.
fn task_row_text(layout: TaskRowLayout, parts: TaskRowParts) -> (Text<'static>, Vec<TextRow>) {
    let TaskRowParts {
        indent,
        marker,
        check,
        id,
        project,
        marks,
        marks_style,
        pills,
        columns,
        branch,
        line,
        width,
    } = parts;
    let column = layout.column;
    let spaced = layout.spaced;
    let mut title = layout.title.into_iter();
    let first = title.next().unwrap_or_default();
    let rest: Vec<Vec<Span<'static>>> = title.collect();
    let first_marks = if layout.marks_on_first {
        marks.clone()
    } else {
        Cow::Borrowed("")
    };

    // A space first, which the selection bar takes. The elbow of a subtask takes the last
    // columns of its indent, up to the check.
    let mut spans = vec![Span::raw(" ")];
    match branch.lead(line) {
        Some(lead) => spans.extend(lead),
        None => spans.push(Span::raw(indent.get(1..).unwrap_or_default().to_string())),
    }
    spans.push(check);
    // The project goes before the id, so that a drag, which selects the id and the title,
    // leaves it out as layout.
    spans.extend(project);
    let left: usize = spans.iter().map(Span::width).sum();
    let text_rows = selectable_rows(left, id.as_ref(), &first, &rest, &spaced, columns.rest);
    spans.extend(id);
    spans.extend(first);
    spans.push(Span::styled(first_marks, marks_style));
    let mut lines = vec![Line::from(spans)];
    let last = rest.len();
    for (i, text) in rest.into_iter().enumerate() {
        let mut spans = gutter(columns.rest, branch, line);
        spans.extend(text);
        if i + 1 == last {
            spans.push(Span::styled(marks.clone(), marks_style));
        }
        lines.push(Line::from(spans));
    }
    // The pills that go on the title follow the marks on its last line.
    if layout.pills_inline {
        let line = lines.last_mut().expect("the title's line");
        for pill in &pills {
            line.spans.push(Span::raw(" "));
            line.spans.extend(pill.iter().cloned());
        }
    }
    // The fold marker goes at the right end of the first line, after any pills on it.
    push_marker(&mut lines[0].spans, marker, width);
    for indices in layout.pills {
        let mut spans = gutter(column, branch, line);
        for (n, i) in indices.into_iter().enumerate() {
            if n > 0 {
                spans.push(Span::raw(" "));
            }
            spans.extend(pills.get(i).cloned().unwrap_or_default());
        }
        lines.push(Line::from(spans));
    }
    clip_lines(&mut lines, width);
    (Text::from(lines), text_rows)
}

/// The id and the title of a task as the rows a drag selects: what comes before them (the
/// `left` columns of the first row, the project included, and the `rest_column` of the
/// others) is layout. `spaced`
/// tells, for each title line, a break between words from a word cut in two.
fn selectable_rows(
    left: usize,
    id: Option<&Span<'static>>,
    first: &[Span<'static>],
    rest: &[Vec<Span<'static>>],
    spaced: &[bool],
    rest_column: usize,
) -> Vec<TextRow> {
    let mut spans = vec![Span::raw(" ".repeat(left))];
    spans.extend(id.cloned());
    spans.extend(first.iter().cloned());
    let line = Line::from(spans);
    let mut rows = vec![TextRow::new(&line, Join::Indented { indent: left })];
    // A title that starts on its second line begins with a whole word, so a space belongs
    // between the id and it.
    let skipped = first.is_empty() && spaced.len() > 1;
    for (i, text) in rest.iter().enumerate() {
        let mut spans = vec![Span::raw(" ".repeat(rest_column))];
        spans.extend(text.iter().cloned());
        let join = Join::Wrap {
            space: spaced.get(i + 1).copied().unwrap_or(false) || (skipped && i == 0),
            indent: rest_column,
        };
        rows.push(TextRow::new(&Line::from(spans), join));
    }
    rows
}

/// Puts the row's style under the Markdown styles of a title. With `completed`, the title
/// keeps its own colors (a completed row) and only bold, italic and the like
/// show.
pub(super) fn title_spans(
    row: Vec<Span<'static>>,
    base: Style,
    completed: bool,
) -> Vec<Span<'static>> {
    row.into_iter()
        .map(|span| {
            let style = if completed {
                Style {
                    fg: None,
                    bg: None,
                    ..span.style
                }
            } else {
                span.style
            };
            Span::styled(span.content, base.patch(style))
        })
        .collect()
}

/// The mark of a task (`○` open, in the colour of its stage; `◉` completed) and the style of
/// its title, in the list, among the subtasks of the open task, or in front of the open task's
/// own title. A selected row only adds the selection's background and weight. In a stage the
/// project says blinks, the mark is `●` in the `On` phase and `○` otherwise, in the stage colour.
pub(super) fn check_and_title(
    task: &Task,
    def: Option<&StageDef>,
    theme: Theme,
    blink: BlinkPhase,
) -> (Span<'static>, Style) {
    if task.is_completed() {
        (
            Span::styled("◉ ", Style::new().fg(theme.success())),
            theme.dim(),
        )
    } else {
        let (mark, blinks) = theme.stage(def);
        let symbol = if blinks && blink == BlinkPhase::On {
            "● "
        } else {
            "○ "
        };
        (Span::styled(symbol, mark), Style::new())
    }
}

#[cfg(test)]
mod tests {
    use crate::tui::view::icons;
    use nudo_core::config::Density;
    use nudo_core::model::{Comment, CommentId, TaskId};
    use uuid::Uuid;

    use super::super::row_layout::RowContext;
    use super::super::row_layout::testing::{Tasks, task};
    use super::*;

    /// The foreground of the first character of `code` in the title, if it is on the row.
    fn code_fg(text: &Text<'static>) -> Option<ratatui::style::Color> {
        text.lines
            .iter()
            .flat_map(|l| &l.spans)
            .find(|s| s.content.contains("zzcode"))
            .and_then(|s| s.style.fg)
    }

    #[test]
    fn inline_code_keeps_its_color_in_a_selected_row_but_not_in_a_completed_one() {
        let code = Theme::default().code_style().fg;
        assert!(code.is_some());
        let mut open = task(1, "run `zzcode` now", None);
        let mut done = task(2, "run `zzcode` now", None);
        done.completed_at = Some(open.created_at);
        open.completed_at = None;
        let tasks = Tasks {
            tasks: vec![open, done],
            ..Tasks::default()
        };
        let row = |n| Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(n)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        let mut rows = ListRows::new(tasks.context(false), 40);
        for selected in [false, true] {
            let text = row_text(&mut rows, &row(1), None, selected);
            assert_eq!(code_fg(&text), code, "open, selected: {selected}");
            let text = row_text(&mut rows, &row(2), None, selected);
            assert_ne!(code_fg(&text), code, "completed, selected: {selected}");
        }
    }

    fn lines(text: &Text) -> Vec<String> {
        text.lines.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_comments_mark_follows_the_last_title_line_and_fades_on_a_completed_task() {
        let mut commented = task(1, "buy biscuits and doughnuts", None);
        commented.comments = vec![Comment {
            id: CommentId::from_uuid(Uuid::from_u128(7)),
            task_id: commented.id,
            body_md: "seen".into(),
            author: String::new(),
            created_at: commented.created_at,
            ..Comment::default()
        }];
        let mut tasks = Tasks {
            tasks: vec![commented, task(2, "buy biscuits and doughnuts", None)],
            ..Tasks::default()
        };
        let row = |n| Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(n)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        let mut rows = ListRows::new(tasks.context(false), 21);
        // The mark takes room from the title, which wraps once more than without it.
        let text = row_text(&mut rows, &row(1), None, false);
        assert_eq!(
            lines(&text),
            ["  ○ buy biscuits", "    and", "    doughnuts ❝"]
        );
        assert_eq!(rows.height(&row(1), None), 3);
        let bare = row_text(&mut rows, &row(2), None, false);
        assert_eq!(lines(&bare), ["  ○ buy biscuits", "    and doughnuts"]);
        assert_eq!(rows.height(&row(2), None), 2);
        let mark = |text: &Text<'static>| text.lines[2].spans.last().unwrap().clone();
        assert_eq!(mark(&text).style.fg, Some(Theme::default().bright_text()));

        tasks.tasks[0].completed_at = Some(tasks.tasks[0].created_at);
        let mut rows = ListRows::new(tasks.context(false), 21);
        let done = row_text(&mut rows, &row(1), None, false);
        assert_eq!(mark(&done).content, " ❝");
        assert_eq!(mark(&done).style.fg, Some(Theme::default().dim_color()));
    }

    #[test]
    fn a_folded_section_header_shows_its_arrow_its_icon_and_its_count() {
        let tasks = Tasks::default();
        let header = Row::Section {
            key: SectionKey::Overdue,
            title: "Overdue".into(),
            count: 3,
            more: 0,
            collapsed: true,
        };
        let section = Some(SectionKey::Overdue);
        let mut rows = ListRows::new(tasks.context(false), 30);
        let text = row_text(&mut rows, &header, section, false);
        assert_eq!(lines(&text), [" ⏵ Overdue  3"]);
        assert_eq!(
            text.lines[0].spans[0].style.fg,
            Some(Theme::default().danger())
        );
        let context = RowContext {
            icons: true,
            ..tasks.context(false)
        };
        let mut rows = ListRows::new(context, 30);
        let text = row_text(&mut rows, &header, section, false);
        assert_eq!(lines(&text), [format!(" ⏵ {} Overdue  3", icons::OVERDUE)]);
    }

    #[test]
    fn the_completed_today_header_is_green_and_older_completed_ones_stay_dimmed() {
        let tasks = Tasks::default();
        let theme = Theme::default();
        let color = |key, title: &str| {
            let header = Row::Section {
                key,
                title: title.into(),
                count: 1,
                more: 0,
                collapsed: false,
            };
            let mut rows = ListRows::new(tasks.context(false), 30);
            let text = row_text(&mut rows, &header, Some(key), false);
            text.lines[0].spans[0].style.fg
        };
        assert_eq!(
            color(SectionKey::CompletedToday, "Completed today"),
            Some(theme.success())
        );
        assert_eq!(
            color(SectionKey::Yesterday, "Completed yesterday"),
            Some(theme.dim_color())
        );
    }

    #[test]
    fn the_no_date_header_is_dimmed_and_bold() {
        let tasks = Tasks::default();
        let theme = Theme::default();
        let header = Row::Section {
            key: SectionKey::NoDate,
            title: "No date".into(),
            count: 1,
            more: 0,
            collapsed: false,
        };
        let mut rows = ListRows::new(tasks.context(false), 30);
        let text = row_text(&mut rows, &header, Some(SectionKey::NoDate), false);
        let style = text.lines[0].spans[0].style;
        assert_eq!(style.fg, Some(theme.dim_color()));
        assert!(style.add_modifier.contains(ratatui::style::Modifier::BOLD));
    }

    #[test]
    fn a_task_shows_its_project_only_in_a_view_that_mixes_projects() {
        let tasks = Tasks {
            tasks: vec![task(1, "milk", None)],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        let mut here = ListRows::new(tasks.context(false), 30);
        assert_eq!(lines(&row_text(&mut here, &row, None, false)), ["  ○ milk"]);
        assert_eq!(here.height(&row, None), 1);
        let mut mixed = ListRows::new(tasks.context(true), 30);
        // Selected, every line of the row gets the bar.
        let text = row_text(&mut mixed, &row, None, true);
        assert_eq!(lines(&text), ["▌ ○ nudo › milk"]);
        assert_eq!(mixed.height(&row, None), 1);
    }

    #[test]
    fn comfortable_pills_go_on_the_title_line_only_when_they_all_fit() {
        let tasks = Tasks {
            tasks: vec![task(1, "milk", Some("2026-10-19"))],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        let drawn = |density, width| {
            let mut context = tasks.context(false);
            context.density = density;
            let mut rows = ListRows::new(context, width);
            let text = row_text(&mut rows, &row, None, false);
            assert_eq!(rows.height(&row, None), text.height());
            lines(&text)
        };
        // Today: "◷ today" after the title.
        assert_eq!(drawn(Density::Comfortable, 42), ["  ○ milk ◷ today"]);
        // Compact never moves it.
        assert_eq!(drawn(Density::Compact, 40).len(), 2);
        // The boundary: 19 columns fit title, pill, the free column and the marker's room;
        // at 18 it stays below, as in compact.
        assert_eq!(drawn(Density::Comfortable, 19), ["  ○ milk ◷ today"]);
        assert_eq!(drawn(Density::Comfortable, 18).len(), 2);
        assert_eq!(drawn(Density::Comfortable, 18), drawn(Density::Compact, 18));
    }

    #[test]
    fn inline_pills_follow_the_marks_on_a_subtask() {
        let mut subtask = task(2, "milk", None);
        subtask.notes_md = "2%".into();
        subtask.labels = vec![nudo_core::model::Label {
            id: nudo_core::model::LabelId::now_v7(),
            project_id: subtask.project_id,
            name: "shop".into(),
            color: nudo_core::model::Rgb::new(1, 2, 3),
            description: String::new(),
        }];
        let tasks = Tasks {
            tasks: vec![subtask],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(2)),
            depth: 1,
            subtasks: Subtasks::None,
        };
        let mut context = tasks.context(true);
        context.density = Density::Comfortable;
        let mut rows = ListRows::new(context, 40);
        let text = row_text(&mut rows, &row, None, false);
        assert_eq!(lines(&text), ["     ○ milk ≡  shop "]);
        assert_eq!(rows.height(&row, None), 1);
    }

    #[test]
    fn an_inline_pill_keeps_a_blank_after_the_icons() {
        let mut noted = task(1, "milk", Some("2026-10-19"));
        noted.notes_md = "2%".into();
        let tasks = Tasks {
            tasks: vec![noted],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        let mut context = tasks.context(false);
        context.density = Density::Comfortable;
        context.icons = true;
        let mut rows = ListRows::new(context, 40);
        let drawn = lines(&row_text(&mut rows, &row, None, false));
        // The marks end in a space of their own, and one more goes before the pill.
        assert_eq!(drawn, [format!("  ○ milk {} \u{20}⏰ today", icons::NOTES)]);
    }

    #[test]
    fn a_pill_below_a_one_line_title_starts_under_the_id() {
        let tasks = Tasks {
            tasks: vec![task(1, "milk", Some("2026-10-19"))],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        // Too narrow for the pills after the title, in both densities.
        for density in [Density::Comfortable, Density::Compact] {
            let mut context = tasks.context(false);
            context.density = density;
            context.ids = true;
            let mut rows = ListRows::new(context, 22);
            let text = row_text(&mut rows, &row, None, false);
            assert_eq!(
                lines(&text),
                ["  ○ [000001] milk", "    ◷ today"],
                "{density:?}"
            );
        }
    }

    #[test]
    fn the_short_id_takes_its_columns_before_the_title() {
        let tasks = Tasks {
            tasks: vec![task(1, "milk", None)],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        let mut context = tasks.context(false);
        context.ids = true;
        let mut rows = ListRows::new(context, 40);
        let text = row_text(&mut rows, &row, None, false);
        assert_eq!(lines(&text), ["  ○ [000001] milk"]);
        assert_eq!(
            rows.height(&row, None),
            text.height(),
            "as tall as measured"
        );
        let id = text.lines[0]
            .spans
            .iter()
            .find(|s| s.content.starts_with('['))
            .expect("the id");
        assert_eq!(id.style.fg, Some(Theme::default().dim_color()));
    }

    #[test]
    fn the_ids_push_the_pills_under_the_title_when_they_no_longer_fit() {
        let tasks = Tasks {
            tasks: vec![task(1, "milk", Some("2026-10-19"))],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        let drawn = |ids: bool, width| {
            let mut context = tasks.context(false);
            context.density = Density::Comfortable;
            context.ids = ids;
            let mut rows = ListRows::new(context, width);
            let text = row_text(&mut rows, &row, None, false);
            assert_eq!(
                rows.height(&row, None),
                text.height(),
                "as tall as measured"
            );
            lines(&text)
        };
        // Without the ids the pill fits on the title line at 19 columns.
        assert_eq!(drawn(false, 19), ["  ○ milk ◷ today"]);
        assert_eq!(
            drawn(false, 18).len(),
            2,
            "one column short and they go below"
        );
        // With them it takes nine more columns, so it goes under the title.
        assert_eq!(drawn(true, 28), ["  ○ [000001] milk ◷ today"]);
        assert_eq!(
            drawn(true, 27),
            ["  ○ [000001] milk", "    ◷ today"],
            "the pills under the id"
        );
    }

    /// The row of a task with a title that wraps and a due pill, with the ids shown and
    /// the comfortable density.
    fn wrapped_task(title: &str) -> (Tasks, Row) {
        let tasks = Tasks {
            tasks: vec![task(1, title, Some("2026-10-19"))],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        (tasks, row)
    }

    /// The row of a task, drawn `width` columns wide, with the ids shown and the density
    /// given.
    fn drawn_row(tasks: &Tasks, row: &Row, density: Density, width: usize) -> Vec<String> {
        let mut context = tasks.context(false);
        context.density = density;
        context.ids = true;
        let mut rows = ListRows::new(context, width);
        let text = row_text(&mut rows, row, None, false);
        assert_eq!(rows.height(row, None), text.height(), "as tall as measured");
        lines(&text)
    }

    /// The row of a task with a title that wraps and a due pill, drawn `width` columns
    /// wide, with the ids shown and the density given.
    fn wrapped_row(title: &str, density: Density, width: usize) -> Vec<String> {
        let (tasks, row) = wrapped_task(title);
        drawn_row(&tasks, &row, density, width)
    }

    #[test]
    fn the_pills_go_on_the_last_line_of_a_title_that_wraps() {
        // The title takes two lines and the pill goes on the second, after the marks.
        assert_eq!(
            wrapped_row(
                "buy milk and eggs for the breakfast",
                Density::Comfortable,
                42
            ),
            [
                "  ○ [000001] buy milk and eggs for the",
                "    breakfast ◷ today"
            ]
        );
    }

    #[test]
    fn the_pills_go_below_a_title_that_wraps_when_they_do_not_fit_on_it() {
        // The pill does not fit on the last line of the title: all of them go below it,
        // in the column of its text.
        assert_eq!(
            wrapped_row(
                "buy milk and eggs for the breakfast",
                Density::Comfortable,
                32
            ),
            [
                "  ○ [000001] buy milk and",
                "    eggs for the breakfast",
                "    ◷ today"
            ]
        );
    }

    #[test]
    fn the_pills_go_on_the_last_line_of_a_title_that_wraps_only_when_they_all_fit() {
        // The title takes the same two lines at 31 and at 32 columns: the pill goes on
        // the last line at 32 and below it at 31.
        let title = "milk and averyverylongword";
        assert_eq!(
            wrapped_row(title, Density::Comfortable, 32),
            ["  ○ [000001] milk and", "    averyverylongword ◷ today"]
        );
        assert_eq!(
            wrapped_row(title, Density::Comfortable, 31),
            [
                "  ○ [000001] milk and",
                "    averyverylongword",
                "    ◷ today"
            ]
        );
    }

    #[test]
    fn a_label_goes_on_the_last_line_of_a_title_that_wraps() {
        let mut labelled = task(1, "buy milk and eggs for the breakfast", Some("2026-10-19"));
        labelled.labels = vec![nudo_core::model::Label {
            id: nudo_core::model::LabelId::now_v7(),
            project_id: labelled.project_id,
            name: "forgejo".into(),
            color: nudo_core::model::Rgb::new(1, 2, 3),
            description: String::new(),
        }];
        let tasks = Tasks {
            tasks: vec![labelled],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 0,
            subtasks: Subtasks::None,
        };
        // The date and the label go together on the last line of the title.
        assert_eq!(
            drawn_row(&tasks, &row, Density::Comfortable, 42),
            [
                "  ○ [000001] buy milk and eggs for the",
                "    breakfast ◷ today  forgejo "
            ]
        );
    }

    #[test]
    fn the_compact_density_keeps_the_pills_below_a_title_that_wraps() {
        // The pills never go up in the compact density, and they start under the id.
        assert_eq!(
            wrapped_row("buy milk and eggs for the breakfast", Density::Compact, 42),
            [
                "  ○ [000001] buy milk and eggs for the",
                "    breakfast",
                "    ◷ today"
            ]
        );
    }

    #[test]
    fn a_parent_task_shows_whether_its_subtasks_are_folded() {
        let tasks = Tasks {
            tasks: vec![task(1, "milk", None)],
            ..Tasks::default()
        };
        let row = |subtasks| Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 0,
            subtasks,
        };
        let mut rows = ListRows::new(tasks.context(false), 30);
        // At the end of the first line, before the free column: up while they show, to
        // fold them, and down while they are folded.
        let shown = row_text(&mut rows, &row(Subtasks::Shown), None, false);
        assert_eq!(lines(&shown), [format!("  ○ milk{}⏶", " ".repeat(20))]);
        let marker = |text: &Text<'static>| text.lines[0].spans.last().unwrap().clone();
        assert_eq!(marker(&shown).style.fg, Some(Theme::default().dim_color()));
        // Brighter on the selected row.
        let folded = row_text(&mut rows, &row(Subtasks::Folded), None, true);
        assert_eq!(lines(&folded), [format!("▌ ○ milk{}⏷", " ".repeat(20))]);
        assert_eq!(
            marker(&folded).style.fg,
            Some(Theme::default().bright_text())
        );
    }

    #[test]
    fn a_count_wider_than_the_fold_marker_takes_its_columns_from_the_title() {
        let (tasks, _) = wrapped_task("water the plants on the balcony");
        let marked = |subtasks| Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 2,
            subtasks,
        };
        let below = Subtasks::Below {
            open: 128,
            overdue: false,
            waiting: true,
        };
        for density in [Density::Compact, Density::Comfortable] {
            for width in 30..60 {
                // `drawn_row` checks that the row is as tall as measured.
                let drawn = drawn_row(&tasks, &marked(below), density, width);
                assert!(drawn[0].ends_with(" +128⁇"), "{width}: {drawn:?}");
                assert_eq!(drawn[0].chars().count(), width - 1, "{width}: {drawn:?}");
            }
        }
    }

    #[test]
    fn a_row_too_narrow_for_its_id_cuts_it_and_keeps_the_count() {
        let (tasks, _) = wrapped_task("water the plants on the balcony");
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 2,
            subtasks: Subtasks::Below {
                open: 4,
                overdue: false,
                waiting: true,
            },
        };
        for density in [Density::Compact, Density::Comfortable] {
            for width in 4..30 {
                let context = RowContext {
                    density,
                    ids: true,
                    stage_pills: true,
                    ..tasks.context(true)
                };
                let mut rows = ListRows::new(context, width);
                let drawn = lines(&row_text(&mut rows, &row, None, false));
                assert!(drawn[0].ends_with("+4⁇"), "{width}: {drawn:?}");
                assert!(
                    drawn.iter().all(|line| line.width() < width + 1),
                    "{width}: {drawn:?}"
                );
                assert_eq!(rows.height(&row, None), drawn.len(), "{width}: {drawn:?}");
            }
        }
    }

    #[test]
    fn a_count_is_red_with_something_overdue_and_else_amber_with_a_question() {
        let theme = Theme::default();
        let (tasks, _) = wrapped_task("plants");
        let color = |overdue, waiting, selected| {
            let row = Row::Task {
                id: TaskId::from_uuid(Uuid::from_u128(1)),
                depth: 2,
                subtasks: Subtasks::Below {
                    open: 3,
                    overdue,
                    waiting,
                },
            };
            let mut rows = ListRows::new(tasks.context(false), 40);
            let text = row_text(&mut rows, &row, None, selected);
            let mut spans = text.lines[0].spans.iter();
            let marker = spans.find(|s| s.content.starts_with("+3"));
            marker.expect("a count").style.fg
        };
        assert_eq!(color(true, true, false), Some(theme.danger()));
        assert_eq!(color(false, true, true), Some(theme.warning()));
        assert_eq!(color(false, false, false), Some(theme.dim_color()));
        assert_eq!(color(false, false, true), Some(theme.bright_text()));
    }

    fn branch_rows(depth: u8, subtasks: Subtasks, branch: Branch, selected: bool) -> Vec<String> {
        let tasks = Tasks {
            tasks: vec![task(
                1,
                "buy milk and eggs for the breakfast",
                Some("2026-10-19"),
            )],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth,
            subtasks,
        };
        let mut rows = ListRows::new(tasks.context(true), 25);
        let (text, _) = row_text_and_title(&mut rows, &row, None, (selected, branch));
        lines(&text)
    }

    #[test]
    fn a_subtask_hangs_from_the_line_down_to_its_check_and_the_line_goes_on_below_it() {
        assert_eq!(
            branch_rows(1, Subtasks::None, Branch::FORK, false),
            [
                "  ├──○ buy milk and",
                "  │    eggs for the",
                "  │    breakfast",
                "  │    ◷ today"
            ]
        );
        assert_eq!(
            branch_rows(1, Subtasks::None, Branch::LAST, false),
            [
                "  ╰──○ buy milk and",
                "       eggs for the",
                "       breakfast",
                "       ◷ today"
            ]
        );
    }

    #[test]
    fn a_parent_with_its_subtasks_shown_starts_the_line_under_its_check() {
        assert_eq!(
            branch_rows(0, Subtasks::Shown, Branch::TRUNK, false),
            [
                "  ○ nudo › buy milk    ⏶",
                "  │ and eggs for the",
                "  │ breakfast",
                "  │ ◷ today"
            ]
        );
        // Without subtasks right below it, nothing is drawn.
        assert_eq!(
            branch_rows(0, Subtasks::Shown, Branch::NONE, false)[1],
            "    and eggs for the"
        );
    }

    #[test]
    fn the_selected_row_keeps_its_lines_and_they_are_dim() {
        let rows = branch_rows(1, Subtasks::None, Branch::FORK, true);
        assert_eq!(rows[0], "▌ ├──○ buy milk and");
        assert_eq!(rows[1], "▌ │    eggs for the");
        let tasks = Tasks {
            tasks: vec![task(1, "milk", None)],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 1,
            subtasks: Subtasks::None,
        };
        let mut rows = ListRows::new(tasks.context(false), 30);
        let text = row_text(&mut rows, &row, None, false);
        assert_eq!(lines(&text), ["     ○ milk"], "no elbow without a branch");
        let (text, _) = row_text_and_title(&mut rows, &row, None, (false, Branch::LAST));
        let elbow = text.lines[0].spans.iter().find(|s| s.content == "╰──");
        assert_eq!(elbow.unwrap().style, Theme::default().dim());
    }

    #[test]
    fn the_lines_of_the_tree_are_not_part_of_the_selectable_text() {
        let tasks = Tasks {
            tasks: vec![task(1, "buy milk and eggs for the breakfast", None)],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 1,
            subtasks: Subtasks::None,
        };
        let mut rows = ListRows::new(tasks.context(false), 24);
        let plain = row_text_and_title(&mut rows, &row, None, (false, Branch::NONE)).1;
        let fork = row_text_and_title(&mut rows, &row, None, (false, Branch::FORK)).1;
        assert!(plain.as_ref().is_some_and(|rows| rows.len() > 1));
        assert_eq!(fork, plain);
    }

    #[test]
    fn the_branch_of_a_row_follows_its_parent_and_the_subtask_after_it() {
        let task = |depth, subtasks| Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth,
            subtasks,
        };
        let rows = [
            task(0, Subtasks::Shown),
            task(1, Subtasks::None),
            task(1, Subtasks::None),
            task(0, Subtasks::Folded),
        ];
        let branches = Branch::all(&rows, None).0;
        assert_eq!(
            branches,
            [Branch::TRUNK, Branch::FORK, Branch::LAST, Branch::NONE]
        );
    }

    #[test]
    fn the_elbow_of_a_completed_subtask_sticks_to_its_mark() {
        let mut done = task(1, "bump version", None);
        done.completed_at = Some("2026-10-12T12:00:00Z".parse().unwrap());
        let tasks = Tasks {
            tasks: vec![done],
            ..Tasks::default()
        };
        let row = Row::Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            depth: 1,
            subtasks: Subtasks::None,
        };
        let mut rows = ListRows::new(tasks.context(false), 30);
        for (branch, elbow) in [(Branch::FORK, "├──"), (Branch::LAST, "╰──")] {
            let (text, _) = row_text_and_title(&mut rows, &row, None, (false, branch));
            assert_eq!(lines(&text), [format!("  {elbow}◉ bump version")]);
        }
    }

    /// The definition of a stage in a project with the six stages of the template.
    fn def_of(stage: Option<nudo_core::model::StageId>) -> Option<StageDef> {
        StageDef::MANDATORY
            .iter()
            .chain(&StageDef::TEMPLATE)
            .find(|def| Some(def.id) == stage)
            .cloned()
    }

    #[test]
    fn the_mark_of_an_open_task_takes_the_colour_of_its_stage() {
        use nudo_core::model::StageId;
        let theme = Theme::default();
        let mark = |stage: Option<StageId>| {
            let mut open = task(1, "ship it", None);
            open.stage = stage;
            check_and_title(&open, def_of(stage).as_ref(), theme, BlinkPhase::Steady)
                .0
                .style
        };
        for stage in [
            StageId::OPEN,
            StageId::PLANNING,
            StageId::READY,
            StageId::IN_PROGRESS,
            StageId::ON_REVIEW,
            StageId::ON_REVIEW,
            StageId::NEEDS_INPUT,
        ] {
            let style = mark(Some(stage));
            assert!(style.fg.is_some(), "{stage:?}");
            assert_eq!(
                style,
                theme.stage(def_of(Some(stage)).as_ref()).0,
                "{stage:?}"
            );
        }
        assert_eq!(mark(None), Style::new());
        assert_eq!(mark(Some(StageId::UNKNOWN)), Style::new());
        assert_ne!(
            mark(Some(StageId::IN_PROGRESS)),
            mark(Some(StageId::ON_REVIEW))
        );
        // A completed task keeps its tick, whatever its stage.
        let mut done = task(1, "ship it", None);
        done.stage = Some(StageId::IN_PROGRESS);
        done.completed_at = Some(done.created_at);
        let (check, _) = check_and_title(&done, None, theme, BlinkPhase::Off);
        assert_eq!(check.style.fg, Some(theme.success()));
    }

    #[test]
    fn the_mark_of_a_stage_that_blinks_goes_from_empty_to_filled_and_the_rest_stay_steady() {
        use nudo_core::model::StageId;
        let theme = Theme::default();
        let symbol = |stage: Option<StageId>, phase| {
            let mut open = task(1, "ship it", None);
            open.stage = stage;
            check_and_title(&open, def_of(stage).as_ref(), theme, phase)
                .0
                .content
                .to_string()
        };
        let looks =
            |stage| [BlinkPhase::On, BlinkPhase::Off, BlinkPhase::Steady].map(|p| symbol(stage, p));
        for stage in [StageId::PLANNING, StageId::IN_PROGRESS, StageId::ON_REVIEW] {
            assert_eq!(looks(Some(stage)), ["● ", "○ ", "○ "], "{stage:?}");
        }
        for stage in [
            Some(StageId::OPEN),
            Some(StageId::READY),
            Some(StageId::NEEDS_INPUT),
            Some(StageId::UNKNOWN),
            None,
        ] {
            assert_eq!(looks(stage), ["○ "; 3], "{stage:?}");
        }
    }

    #[test]
    fn a_blinking_mark_keeps_the_stage_colour_in_both_phases() {
        use nudo_core::model::StageId;
        let theme = Theme::default();
        let mut open = task(1, "ship it", None);
        open.stage = Some(StageId::IN_PROGRESS);
        let def = def_of(open.stage);
        let [on, off] = [BlinkPhase::On, BlinkPhase::Off]
            .map(|p| check_and_title(&open, def.as_ref(), theme, p).0.style);
        assert_eq!(on, theme.stage(def.as_ref()).0);
        assert_eq!(on, off);
    }
}
