//! The rows of the list as drawn: a section header, or a task with its fold marker, check,
//! title, marks and pills. How tall each one is comes from `row_layout`, which this follows.

use std::borrow::Cow;

use nudo_core::model::Task;
use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};
use unicode_width::UnicodeWidthStr;

use super::row_layout::{ListRows, TitleColumns, pill_lines, pill_room, row_marks, title_space};
use crate::tui::app::select::TextRow;
use crate::tui::app::{Row, SectionKey, Subtasks};
use crate::tui::components::with_selection_bar;
use crate::tui::shared::pill;
use crate::tui::shared::text::{Join, wrap_spans_spaced_hanging};
use crate::tui::shared::theme::Theme;
use crate::tui::view::icons;
use crate::tui::view::markdown_inline;

/// The style of a task's marks: easy to spot on open tasks, faded with the rest of a
/// completed one.
pub(super) fn marks_style(task: &Task, theme: Theme) -> Style {
    if task.is_completed() {
        theme.dim()
    } else {
        Style::new().fg(theme.accent())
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
    row_text_and_title(rows, row, section, selected).0
}

/// [`row_text`], and for a task the rows of its id and title as text, to select them.
pub(in crate::tui) fn row_text_and_title(
    rows: &mut ListRows,
    row: &Row,
    section: Option<SectionKey>,
    selected: bool,
) -> (Text<'static>, Option<Vec<TextRow>>) {
    let (text, title) = unmarked_row_text(rows, row, section, selected);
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
    selected: bool,
) -> (Text<'static>, Option<Vec<TextRow>>) {
    let (key, title, count, more, collapsed) = match row {
        Row::Section {
            key,
            title,
            count,
            done,
            more,
            collapsed,
        } => (*key, title, (*count, *done), *more, *collapsed),
        Row::Task {
            id,
            depth,
            subtasks,
        } => {
            return match rows.task(*id) {
                Some(task) => {
                    let (text, title) =
                        task_text(rows, task, (*depth, *subtasks), section, selected);
                    (text, Some(title))
                }
                None => (Text::raw(""), None),
            };
        }
    };
    let icons = rows.context.icons;
    let theme = rows.context.theme;
    let faded = theme.dim_color();
    let dim = theme.dim();
    let arrow = if collapsed { "▸" } else { "▾" };
    let color = match key {
        SectionKey::Overdue => theme.danger(),
        SectionKey::Today => theme.warning(),
        SectionKey::Completed | SectionKey::CompletedResults | SectionKey::Yesterday => faded,
        _ => theme.accent(),
    };
    let icon = match key {
        SectionKey::Overdue if icons => format!("{} ", icons::OVERDUE),
        SectionKey::Today if icons => format!("{} ", icons::TODAY),
        SectionKey::Upcoming if icons => format!("{} ", icons::UPCOMING),
        _ => String::new(),
    };
    let mut spans = vec![Span::styled(
        format!(" {arrow} {icon}{title}"),
        Style::new().bold().fg(color),
    )];
    spans.extend(section_count(count, theme));
    if more > 0 {
        spans.push(Span::styled(
            format!(" · {}", fl!("tui-section-more", count = more)),
            dim,
        ));
    }
    (Line::from(spans).into(), None)
}

/// The count of a section header, `(count, done)`, after two spaces: `open / done` when
/// some of its tasks are done (only Today counts them), the open ones in the text color so
/// they stand out and the rest in `dim`; just `count`, in `dim`, otherwise.
fn section_count((count, done): (usize, usize), theme: Theme) -> Vec<Span<'static>> {
    let dim = theme.dim();
    if done == 0 {
        return vec![Span::styled(format!("  {count}"), dim)];
    }
    vec![
        Span::styled("  ", dim),
        Span::styled(count.saturating_sub(done).to_string(), theme.text()),
        Span::styled(
            format!("{}{done}", fl!("tui-section-progress-separator")),
            dim,
        ),
    ]
}

/// The row of a task at `depth` with its `subtasks`, in `section`. Its due date is left out
/// when the section header already says it; see [`ListRows::pills`] for the pills, and
/// [`task_row_layout`] for where everything goes.
fn task_text(
    rows: &mut ListRows,
    task: &Task,
    (depth, subtasks): (u8, Subtasks),
    section: Option<SectionKey>,
    selected: bool,
) -> (Text<'static>, Vec<TextRow>) {
    let context = rows.context;
    let (check, title_style) = check_and_title(task, context.theme);
    let marks = row_marks(task, context.icons);
    // The lines of a title that wraps start under the id, not under the title, and the
    // pills go on the last of them or below it.
    let plan = rows.task_layout(task, depth, section);

    let title = markdown_inline::inline(&task.title, context.theme);
    let mut layout = task_row_layout(
        title,
        plan.columns,
        if plan.inline { &[] } else { &plan.widths },
        marks.width(),
        rows.width,
    );
    layout.pills_inline = plan.inline;
    let plain = selected || task.is_completed();
    layout.title = layout
        .title
        .into_iter()
        .map(|row| title_spans(row, title_style, plain))
        .collect();
    let parts = TaskRowParts {
        indent: "   ".repeat(1 + depth as usize),
        marker: Span::styled(
            match subtasks {
                Subtasks::None => " ",
                Subtasks::Shown => "▾",
                Subtasks::Folded => "▸",
            },
            context.theme.dim(),
        ),
        check,
        // The id is a span of its own, after the check: inside the title it would be read
        // as a link.
        id: context
            .ids
            .then(|| Span::styled(format!("[{}] ", task.short_id()), context.theme.dim())),
        marks,
        marks_style: marks_style(task, context.theme),
        pills: plan
            .pills
            .iter()
            .map(|(label, bg, fg)| pill::pill(label, *bg, *fg, context.icons))
            .collect(),
        columns: plan.columns,
    };
    task_row_text(layout, parts)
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
    /// Whether its subtasks show (`▾`) or are folded (`▸`), in the second column of the
    /// indent; a space when it has none in the list.
    marker: Span<'static>,
    check: Span<'static>,
    /// Its short id in brackets, when the ids show.
    id: Option<Span<'static>>,
    /// The marks of a task with notes, comments or remotes, and their style.
    marks: Cow<'static, str>,
    marks_style: Style,
    /// Each pill's spans, in the order of the layout's indices.
    pills: Vec<Vec<Span<'static>>>,
    /// The columns where the title starts: the first line after the id, the lines after
    /// it under it.
    columns: TitleColumns,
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
        marks,
        marks_style,
        pills,
        columns,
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

    // A space first, which the selection bar takes.
    let after_marker = indent.get(2..).unwrap_or_default().to_string();
    let mut spans = vec![Span::raw(" "), marker, Span::raw(after_marker), check];
    let left: usize = spans.iter().map(Span::width).sum();
    let text_rows = selectable_rows(left, id.as_ref(), &first, &rest, &spaced, columns.rest);
    spans.extend(id);
    spans.extend(first);
    spans.push(Span::styled(first_marks, marks_style));
    let mut lines = vec![Line::from(spans)];
    let last = rest.len();
    for (i, text) in rest.into_iter().enumerate() {
        let mut spans = vec![Span::raw(" ".repeat(columns.rest))];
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
    for line in layout.pills {
        let mut spans = vec![Span::raw(" ".repeat(column))];
        for (n, i) in line.into_iter().enumerate() {
            if n > 0 {
                spans.push(Span::raw(" "));
            }
            spans.extend(pills.get(i).cloned().unwrap_or_default());
        }
        lines.push(Line::from(spans));
    }
    (Text::from(lines), text_rows)
}

/// The id and the title of a task as the rows a drag selects: what comes before them (the
/// `left` columns of the first row, the `rest_column` of the others) is layout. `spaced`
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

/// Puts the row's style under the Markdown styles of a title. With `plain`, the title
/// keeps its own colors (a selected or completed row) and only bold, italic and the like
/// show.
pub(super) fn title_spans(row: Vec<Span<'static>>, base: Style, plain: bool) -> Vec<Span<'static>> {
    row.into_iter()
        .map(|span| {
            let style = if plain {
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

/// The mark of a task (`○` open, `◉` completed) and the style of its title, in the list or
/// among the subtasks
/// of the open task. A selected row only adds the selection's background and weight.
pub(super) fn check_and_title(task: &Task, theme: Theme) -> (Span<'static>, Style) {
    if task.is_completed() {
        (
            Span::styled("◉ ", Style::new().fg(theme.success())),
            theme.dim(),
        )
    } else {
        (Span::styled("○ ", Style::new()), Style::new())
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::config::Density;
    use nudo_core::model::{Comment, CommentId, TaskId};
    use uuid::Uuid;

    use super::super::row_layout::RowContext;
    use super::super::row_layout::testing::{Tasks, task};
    use super::*;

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
        let mut rows = ListRows::new(tasks.context(false), 20);
        // The mark takes room from the title, which wraps once more than without it.
        let text = row_text(&mut rows, &row(1), None, false);
        assert_eq!(
            lines(&text),
            ["   ○ buy biscuits", "     and", "     doughnuts ❝"]
        );
        assert_eq!(rows.height(&row(1), None), 3);
        let bare = row_text(&mut rows, &row(2), None, false);
        assert_eq!(lines(&bare), ["   ○ buy biscuits", "     and doughnuts"]);
        assert_eq!(rows.height(&row(2), None), 2);
        let mark = |text: &Text<'static>| text.lines[2].spans.last().unwrap().clone();
        assert_eq!(mark(&text).style.fg, Some(Theme::default().accent()));

        tasks.tasks[0].completed_at = Some(tasks.tasks[0].created_at);
        let mut rows = ListRows::new(tasks.context(false), 20);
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
            done: 0,
            more: 0,
            collapsed: true,
        };
        let section = Some(SectionKey::Overdue);
        let mut rows = ListRows::new(tasks.context(false), 30);
        let text = row_text(&mut rows, &header, section, false);
        assert_eq!(lines(&text), [" ▸ Overdue  3"]);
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
        assert_eq!(lines(&text), [format!(" ▸ {} Overdue  3", icons::OVERDUE)]);
    }

    #[test]
    fn the_today_header_shows_its_open_tasks_brighter_than_its_done_ones() {
        let tasks = Tasks::default();
        let header = Row::Section {
            key: SectionKey::Today,
            title: "Today".into(),
            count: 3,
            done: 1,
            more: 0,
            collapsed: false,
        };
        let mut rows = ListRows::new(tasks.context(false), 30);
        let text = row_text(&mut rows, &header, Some(SectionKey::Today), false);
        assert_eq!(lines(&text), [" ▾ Today  2 / 1"]);
        let spans = &text.lines[0].spans;
        let open = spans.iter().find(|s| s.content == "2").expect("open count");
        let done = spans
            .iter()
            .find(|s| s.content.ends_with('1'))
            .expect("done");
        assert_eq!(open.style, Theme::default().text());
        assert_eq!(done.style, Theme::default().dim());
        assert_ne!(open.style, done.style);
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
        assert_eq!(
            lines(&row_text(&mut here, &row, None, false)),
            ["   ○ milk"]
        );
        assert_eq!(here.height(&row, None), 1);
        let mut mixed = ListRows::new(tasks.context(true), 30);
        // Selected, every line of the row gets the bar.
        let text = row_text(&mut mixed, &row, None, true);
        assert_eq!(lines(&text), ["▌  ○ milk", "▌     nudo "]);
        assert_eq!(mixed.height(&row, None), 2);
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
            let mut context = tasks.context(true);
            context.density = density;
            let mut rows = ListRows::new(context, width);
            let text = row_text(&mut rows, &row, None, false);
            assert_eq!(rows.height(&row, None), text.height());
            lines(&text)
        };
        // Today and the project: " today " and " nudo " after the title.
        assert_eq!(
            drawn(Density::Comfortable, 40),
            ["   ○ milk  today   nudo "]
        );
        // Compact never moves them.
        assert_eq!(drawn(Density::Compact, 40).len(), 2);
        // The boundary: 25 columns fit title, pills and the free column; at 24 everything
        // stays below, as in compact.
        assert_eq!(
            drawn(Density::Comfortable, 25),
            ["   ○ milk  today   nudo "]
        );
        assert_eq!(drawn(Density::Comfortable, 24).len(), 2);
        assert_eq!(drawn(Density::Comfortable, 24), drawn(Density::Compact, 24));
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
        assert_eq!(lines(&text), ["      ○ milk ≡  shop "]);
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
        assert_eq!(
            drawn,
            [format!(
                "   ○ milk{}\u{20}\u{e0b6}today\u{e0b4}",
                icons::NOTES
            )]
        );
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
            let mut context = tasks.context(true);
            context.density = density;
            context.ids = true;
            let mut rows = ListRows::new(context, 20);
            let text = row_text(&mut rows, &row, None, false);
            assert_eq!(
                lines(&text),
                ["   ○ [000001] milk", "      today   nudo "],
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
        assert_eq!(lines(&text), ["   ○ [000001] milk"]);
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
            let mut context = tasks.context(true);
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
        // Without the ids the pills fit on the title line at 25 columns.
        assert_eq!(drawn(false, 25), ["   ○ milk  today   nudo "]);
        assert_eq!(
            drawn(false, 24).len(),
            2,
            "one column short and they go below"
        );
        // With them they take nine more columns, so they go under the title.
        assert_eq!(drawn(true, 34), ["   ○ [000001] milk  today   nudo "]);
        assert_eq!(
            drawn(true, 33),
            ["   ○ [000001] milk", "      today   nudo "],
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
                40
            ),
            [
                "   ○ [000001] buy milk and eggs for the",
                "     breakfast  today "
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
                31
            ),
            [
                "   ○ [000001] buy milk and",
                "     eggs for the breakfast",
                "      today "
            ]
        );
    }

    #[test]
    fn the_pills_go_on_the_last_line_of_a_title_that_wraps_only_when_they_all_fit() {
        // The title takes the same two lines at 30 and at 31 columns: the pill goes on
        // the last line at 31 and below it at 30.
        let title = "milk and averyverylongword";
        assert_eq!(
            wrapped_row(title, Density::Comfortable, 31),
            ["   ○ [000001] milk and", "     averyverylongword  today "]
        );
        assert_eq!(
            wrapped_row(title, Density::Comfortable, 30),
            [
                "   ○ [000001] milk and",
                "     averyverylongword",
                "      today "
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
            drawn_row(&tasks, &row, Density::Comfortable, 40),
            [
                "   ○ [000001] buy milk and eggs for the",
                "     breakfast  today   forgejo "
            ]
        );
    }

    #[test]
    fn the_compact_density_keeps_the_pills_below_a_title_that_wraps() {
        // The pills never go up in the compact density, and they start under the id.
        assert_eq!(
            wrapped_row("buy milk and eggs for the breakfast", Density::Compact, 40),
            [
                "   ○ [000001] buy milk and eggs for the",
                "     breakfast",
                "      today "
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
        let shown = row_text(&mut rows, &row(Subtasks::Shown), None, false);
        assert_eq!(lines(&shown), [" ▾ ○ milk"]);
        assert_eq!(
            shown.lines[0].spans[1].style.fg,
            Some(Theme::default().dim_color())
        );
        let folded = row_text(&mut rows, &row(Subtasks::Folded), None, true);
        assert_eq!(lines(&folded), ["▌▸ ○ milk"]);
    }
}
