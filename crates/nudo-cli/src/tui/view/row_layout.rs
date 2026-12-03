//! How tall each row of the list is, without building it: a frame measures every row to
//! scroll, but builds only the ones on screen. The parts of a task row that decide its
//! height are worked out here, for the measurement and for the row that `task_row` builds,
//! so that the two cannot drift apart.

use std::borrow::Cow;
use std::collections::HashMap;

use chrono::{Days, NaiveDate, NaiveTime};
use nudo_core::config::Density;
use nudo_core::model::{ProjectId, SHORT_ID_LEN, Task, TaskId};
use ratatui::style::Color;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::{Row, SectionKey};
use crate::tui::shared::anim::BlinkPhase;
use crate::tui::shared::dates;
use crate::tui::shared::pill;
use crate::tui::shared::text::{truncate, wrap_count_hanging, wrap_spans_hanging};
use crate::tui::shared::theme::Theme;
use crate::tui::view::icons;
use crate::tui::view::markdown_inline;

/// A pill's label and its background and text colors.
pub(super) type Pill = (String, Color, Color);

/// Where the rows of the list find what they show by id. The TUI's is `App`; a test can
/// have its own.
pub(in crate::tui) trait TaskSource {
    /// A loaded task, or else one a search found.
    fn task(&self, id: TaskId) -> Option<&Task>;
    /// The name to show for a project (the inbox is translated).
    fn project_name(&self, id: ProjectId) -> Cow<'_, str>;
    /// Whether a task changed elsewhere stands out.
    fn is_highlighted(&self, id: TaskId) -> bool;
}

/// What the rows of the list are drawn from, besides the rows themselves.
#[derive(Clone, Copy)]
pub(in crate::tui) struct RowContext<'a> {
    pub source: &'a dyn TaskSource,
    /// The client's today, which the due dates are relative to.
    pub today: NaiveDate,
    pub theme: Theme,
    pub icons: bool,
    /// The look of a blinking task symbol in this frame.
    pub blink: BlinkPhase,
    pub density: Density,
    /// The view mixes projects, so each task that is not a subtask shows its project.
    pub global: bool,
    /// The rows show the short id of every task.
    pub ids: bool,
}

/// The rows of one drawing of the list, `width` columns wide, and the pill labels they
/// share. Thousands of rows share a few dozen due dates and projects, and each label goes
/// through the catalog. It lives for one frame, so nothing in it can go stale.
pub(in crate::tui) struct ListRows<'a> {
    pub(super) context: RowContext<'a>,
    pub(super) width: usize,
    due: HashMap<(NaiveDate, Option<NaiveTime>), Pill>,
    projects: HashMap<ProjectId, String>,
}

/// An item of the list as drawn: a row, or the blank line before a section or, in the
/// comfortable density, before a task.
pub(super) struct ListItem {
    /// The index of its row in the list's rows; `None` for a blank line.
    pub row: Option<usize>,
    /// The section it is in; a header is in its own.
    pub section: Option<SectionKey>,
    pub height: usize,
    /// On a blank line between two sibling tasks, the column the faint dashed rule across
    /// it starts at: theirs, so the rule between subtasks is indented like them.
    pub rule: Option<usize>,
    /// Whether the blank line is between a parent and its subtasks, or between two of them:
    /// the line of the tree goes through it.
    pub trunk: bool,
}

impl<'a> ListRows<'a> {
    pub(in crate::tui) fn new(context: RowContext<'a>, width: usize) -> Self {
        ListRows {
            context,
            width,
            due: HashMap::new(),
            projects: HashMap::new(),
        }
    }

    /// A loaded task, or one a search found.
    pub(super) fn task(&self, id: TaskId) -> Option<&'a Task> {
        let source = self.context.source;
        source.task(id)
    }

    fn due(&mut self, due: NaiveDate, time: Option<NaiveTime>) -> Pill {
        let RowContext { today, theme, .. } = self.context;
        let entry = self.due.entry((due, time));
        let pill = entry.or_insert_with(|| due_label(due, time, today, theme));
        pill.clone()
    }

    /// The due pill of a task: the day, with the time if it has one. A completed task has
    /// none. When the section header names the day already, only the time, in the colors
    /// of the day, and none when the task has no time.
    fn due_pill(&mut self, task: &Task, section_date: Option<NaiveDate>) -> Option<Pill> {
        let due = task.due_date.filter(|_| !task.is_completed())?;
        if Some(due) != section_date {
            return Some(self.due(due, task.due_time));
        }
        let time = task.due_time?;
        let (_, bg, fg) = self.due(due, None);
        Some((time.format("%H:%M").to_string(), bg, fg))
    }

    fn project(&mut self, id: ProjectId) -> String {
        let source = self.context.source;
        let entry = self.projects.entry(id);
        let name = entry.or_insert_with(|| source.project_name(id).into_owned());
        name.clone()
    }

    /// The items of `rows`, measured but not built, and the item of the `selected` row. A
    /// blank line goes before every section but the first and, in the comfortable
    /// density, before every task but a first row: between two siblings it carries a rule,
    /// and under a header, a parent or a last subtask it stays blank. Drawing only: the selection indexes rows, so it is
    /// shifted by the blank lines above it.
    pub(super) fn items(&mut self, rows: &[Row], selected: usize) -> (Vec<ListItem>, usize) {
        let comfortable = self.context.density == Density::Comfortable;
        let mut items = Vec::with_capacity(rows.len() * (1 + usize::from(comfortable)) + 16);
        let mut shifted = selected;
        let mut section = None;
        for (i, row) in rows.iter().enumerate() {
            let gap = match row {
                Row::Section { key, .. } => {
                    section = Some(*key);
                    (i > 0).then_some(None)
                }
                Row::Task { depth, .. } if comfortable && i > 0 => {
                    // Only between siblings: not under a parent nor under its last subtask.
                    let sibling = matches!(rows[i - 1], Row::Task { depth: d, .. } if d == *depth);
                    Some(sibling.then(|| left_width(*depth) - 2))
                }
                Row::Task { .. } => None,
            };
            if let Some(rule) = gap {
                items.push(ListItem {
                    row: None,
                    section,
                    height: 1,
                    rule,
                    trunk: matches!(row, Row::Task { depth: 1, .. }),
                });
                if i <= selected {
                    shifted += 1;
                }
            }
            let height = self.height(row, section);
            items.push(ListItem {
                row: Some(i),
                section,
                height,
                rule: None,
                trunk: false,
            });
        }
        (items, shifted)
    }

    /// Lines a list row takes, as [`row_text`] builds it, selected or not: a section header
    /// and a task that is not there take one.
    ///
    /// [`row_text`]: super::task_row::row_text
    pub(in crate::tui) fn height(&mut self, row: &Row, section: Option<SectionKey>) -> usize {
        let Row::Task { id, depth, .. } = row else {
            return 1;
        };
        let Some(task) = self.task(*id) else {
            return 1;
        };
        let layout = self.task_layout(task, *depth, section);
        if layout.inline {
            return layout.rows;
        }
        layout.rows + pill_lines(&layout.widths, pill_room(self.width, layout.column)).len()
    }

    /// The layout of a task's row: where its title starts, the lines it takes, its pills
    /// and where they go. The measurement of a row and its drawing both read it, so the
    /// two cannot drift apart.
    pub(super) fn task_layout(
        &mut self,
        task: &Task,
        depth: u8,
        section: Option<SectionKey>,
    ) -> TaskLayout {
        let columns = TitleColumns::of(depth, self.context.ids);
        let marks = row_marks(task, self.context.icons).width();
        // The title is laid out as if it had no pills: they go on its last line or below
        // it, never inside it.
        let (rows, last) = title_layout(
            &task.title,
            self.context.theme,
            title_space(self.width, columns.first, marks),
            title_space(self.width, columns.rest, marks),
        );
        // The pills below the title start under the id, whatever the density.
        let column = columns.rest;
        let pills = self.pills(task, depth, section, column);
        let widths: Vec<usize> = pills
            .iter()
            .map(|(label, _, _)| pill::width(label))
            .collect();
        let inline = self.pills_inline(last_line_column(columns, rows), last, marks, &widths);
        TaskLayout {
            columns,
            rows,
            column,
            pills,
            widths,
            inline,
        }
    }

    /// Whether a task's pills, `widths` columns each, go on the last line of its title,
    /// after the marks, instead of below it: only in the comfortable density, and only
    /// when there are some and the line, the marks and every pill (a space before each)
    /// fit on it, with the free column at the end. All or nothing.
    fn pills_inline(
        &self,
        column: usize,
        last: usize,
        marks_width: usize,
        widths: &[usize],
    ) -> bool {
        if self.context.density != Density::Comfortable || widths.is_empty() {
            return false;
        }
        let used = column + last + marks_width + widths.iter().map(|w| 1 + w).sum::<usize>();
        // The free column at the end of the row.
        used < self.width
    }

    /// The pills of a task, below its title or, in the comfortable density, on its line
    /// when they all fit (see [`ListRows::pills_inline`]), in this order: the due pill
    /// (see [`ListRows::due_pill`]); the pill of a blocked task; then the project, in mixed views, unless the parent
    /// just above shows it; then its [labels](label_pills). The project is faded on a
    /// completed task. A pill always shows whole, except one wider than the whole row,
    /// which is cut to fit it; a row without room for even an empty pill shows none.
    pub(super) fn pills(
        &mut self,
        task: &Task,
        depth: u8,
        section: Option<SectionKey>,
        column: usize,
    ) -> Vec<Pill> {
        let RowContext {
            today,
            theme,
            global,
            ..
        } = self.context;
        let section_date = match section {
            Some(SectionKey::Today) => Some(today),
            Some(SectionKey::Date(d)) => Some(d),
            _ => None,
        };
        let mut pills = Vec::new();
        pills.extend(self.due_pill(task, section_date));
        if task.is_blocked() {
            pills.push(waiting_pill(self.context.icons, theme));
        }
        if global && depth == 0 {
            let (bg, fg) = if task.is_completed() {
                theme.done_pill()
            } else {
                theme.quiet_pill(true)
            };
            pills.push((self.project(task.project_id), bg, fg));
        }
        pills.extend(label_pills(task, theme));
        let room = pill_room(self.width, column);
        if room > pill::width("…") {
            for (label, _, _) in &mut pills {
                if label.width() > room - 2 {
                    *label = truncate(label, room - 2);
                }
            }
        } else {
            pills.clear();
        }
        pills
    }
}

/// How a task's row is laid out: the columns of its title, the lines it takes, its pills
/// and where they go. The measurement of a row and its drawing both read it.
pub(super) struct TaskLayout {
    /// The columns where the title starts: the first line and the lines after it.
    pub columns: TitleColumns,
    /// The lines the title takes.
    pub rows: usize,
    /// The column where the pills below the title start: under the id, in both densities.
    pub column: usize,
    /// The pills of the task, in the order they go.
    pub pills: Vec<Pill>,
    /// The columns each pill takes.
    pub widths: Vec<usize>,
    /// Whether the pills go on the last line of the title, after the marks.
    pub inline: bool,
}

/// The pill of a task with an open dependency, led by a link icon when icons are on. Its
/// text is not "blocked", so it never reads as the user's label of that name.
fn waiting_pill(icons: bool, theme: Theme) -> Pill {
    let text = fl!("tui-pill-blocked");
    let text = if icons {
        format!("{} {text}", icons::WAITING)
    } else {
        text
    };
    (text, theme.warning(), theme.on_alert())
}

/// The pills of a task's labels, in the order the server sends them (by name), each in
/// its label's color, or faded like the project's on a completed task.
pub(super) fn label_pills(task: &Task, theme: Theme) -> impl Iterator<Item = Pill> + '_ {
    task.labels.iter().map(move |label| {
        let (bg, fg) = if task.is_completed() {
            theme.done_pill()
        } else {
            theme.label_pill(label.color)
        };
        (label.name.clone(), bg, fg)
    })
}

/// Columns of a task row before its title: the indent of its depth and the check. The
/// lines of a title that wraps start here, under the id when it shows.
pub(super) fn left_width(depth: u8) -> usize {
    3 * (1 + depth as usize) + 2
}

/// Columns the short id of a task takes before its title: the id in brackets and a space
/// after it, or none when the ids are hidden.
pub(super) fn ids_width(ids: bool) -> usize {
    if ids { SHORT_ID_LEN + 3 } else { 0 }
}

/// Columns before the title of a task row: the indent and the check, and the short id
/// when it shows. The first line of the title starts here; the lines after it start at
/// [`left_width`], under the id.
pub(super) fn title_left(depth: u8, ids: bool) -> usize {
    left_width(depth) + ids_width(ids)
}

/// The columns where the title of a task row starts: the first line after the id, and
/// the lines after it under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) struct TitleColumns {
    /// The columns before the title on its first line: the indent, the check and the id.
    pub first: usize,
    /// The columns before the lines of a title that wraps: the indent and the check.
    pub rest: usize,
}

impl TitleColumns {
    /// The columns of a task row at `depth`, with the ids shown or hidden.
    pub(in crate::tui) fn of(depth: u8, ids: bool) -> Self {
        Self {
            first: title_left(depth, ids),
            rest: left_width(depth),
        }
    }
}

/// The column where the text of the last line of a title starts: after the id when the
/// title takes one line, under it otherwise.
pub(super) fn last_line_column(columns: TitleColumns, rows: usize) -> usize {
    if rows <= 1 {
        columns.first
    } else {
        columns.rest
    }
}

/// Columns for the title of a task row `width` wide, after `left_width` columns and
/// before the marks and one free column at the end.
pub(super) fn title_space(width: usize, left_width: usize, marks_width: usize) -> usize {
    width.saturating_sub(left_width + 1 + marks_width).max(1)
}

/// Columns for the pills of a task row `width` wide, under its title.
pub(super) fn pill_room(width: usize, left_width: usize) -> usize {
    width.saturating_sub(left_width + 1)
}

/// The marks after the title of a task with notes, comments or remotes: the plain ones of
/// [`crate::marks`], or their icons. Only the icons mark remotes; the result stays
/// borrowed unless the task has some.
pub(super) fn row_marks(task: &Task, icons: bool) -> Cow<'static, str> {
    let notes_and_comments = match (crate::marks::marks(task), icons) {
        (plain, false) => plain,
        (" ≡", true) => icons::NOTES,
        (" ❝", true) => icons::COMMENTS,
        (" ≡ ❝", true) => icons::NOTES_AND_COMMENTS,
        (plain, true) => plain,
    };
    if icons && !task.links.is_empty() {
        // Notes and comments already end with their space.
        let gap = if notes_and_comments.is_empty() {
            " "
        } else {
            ""
        };
        Cow::Owned(format!("{notes_and_comments}{gap}{} ", icons::GIT))
    } else {
        Cow::Borrowed(notes_and_comments)
    }
}

/// The pills of `widths` columns each on lines `room` columns wide, left to right and a
/// space apart: the indices of the pills on each line. A pill that does not fit in the
/// rest of a line starts the next one, so none is cut here.
pub(super) fn pill_lines(widths: &[usize], room: usize) -> Vec<Vec<usize>> {
    let mut lines: Vec<Vec<usize>> = Vec::new();
    let mut used = 0;
    for (i, &w) in widths.iter().enumerate() {
        match lines.last_mut() {
            Some(line) if used + 1 + w <= room => {
                line.push(i);
                used += 1 + w;
            }
            _ => {
                lines.push(vec![i]);
                used = w;
            }
        }
    }
    lines
}

/// A line of pills, with where each one sits on it.
pub(super) type PillLine = (Line<'static>, Vec<PillSpot>);

/// Where a pill sits on its line: its first column, the columns it takes and its index
/// among the pills laid out.
pub(super) type PillSpot = (usize, usize, usize);

/// `pills` on lines `room` columns wide, left to right and a space apart, as
/// [`pill_lines`] lays them out, with where each one sits. A label too wide for a line is
/// cut to fit it.
pub(super) fn wrapped_pills(pills: &[Pill], room: usize, rounded: bool) -> Vec<PillLine> {
    let label_room = room.saturating_sub(2).max(1);
    let spans: Vec<Vec<Span<'static>>> = pills
        .iter()
        .map(|(label, bg, fg)| pill::pill(&truncate(label, label_room), *bg, *fg, rounded))
        .collect();
    let widths: Vec<usize> = spans
        .iter()
        .map(|pill| pill.iter().map(Span::width).sum())
        .collect();
    pill_lines(&widths, room)
        .into_iter()
        .map(|line| {
            let mut out = Vec::new();
            let mut spots = Vec::new();
            let mut column = 0;
            for (n, i) in line.into_iter().enumerate() {
                if n > 0 {
                    out.push(Span::raw(" "));
                    column += 1;
                }
                spots.push((column, widths[i], i));
                column += widths[i];
                out.extend(spans[i].iter().cloned());
            }
            (Line::from(out), spots)
        })
        .collect()
}

/// Lines a task title takes and the width of its last one, as
/// [`markdown_inline::inline`] and [`wrap_spans_hanging`] lay it out: the first line in
/// `first_space` columns, the lines after it in `space`. A title without Markdown is its
/// words a space apart in one style, whose lines are counted without a parse or
/// building them.
pub(super) fn title_layout(
    title: &str,
    theme: Theme,
    first_space: usize,
    space: usize,
) -> (usize, usize) {
    if markdown_inline::is_plain(title) {
        wrap_count_hanging(title, first_space, space)
    } else {
        let rows = wrap_spans_hanging(markdown_inline::inline(title, theme), first_space, space);
        let last = rows
            .last()
            .map_or(0, |row| row.iter().map(Span::width).sum());
        (rows.len(), last)
    }
}

/// The label of a due date and its pill's background and text colors: red when overdue,
/// yellow today, a quiet one this week and a fainter one later on.
/// With a time, the day's text is followed by it; the colors follow the day alone.
fn due_label(due: NaiveDate, time: Option<NaiveTime>, today: NaiveDate, theme: Theme) -> Pill {
    let (label, (bg, fg)) = if due < today {
        (
            dates::short_in(due, today),
            (theme.danger(), theme.on_alert()),
        )
    } else if due == today {
        (fl!("tui-today"), (theme.warning(), theme.on_alert()))
    } else if Some(due) == today.checked_add_days(Days::new(1)) {
        (fl!("tui-tomorrow"), theme.quiet_pill(false))
    } else if due < today.checked_add_days(Days::new(7)).unwrap_or(due) {
        (dates::weekday(due), theme.quiet_pill(false))
    } else {
        (dates::short_in(due, today), theme.quiet_pill(true))
    };
    let label = match time {
        Some(time) => dates::with_time(&label, time),
        None => label,
    };
    (label, bg, fg)
}

/// What the view's tests draw rows from instead of `App`.
#[cfg(test)]
pub(super) mod testing {
    use chrono::{DateTime, Utc};
    use uuid::Uuid;

    use super::*;

    /// Some tasks, all in a project named `nudo`, and those that stand out.
    #[derive(Default)]
    pub(in crate::tui::view) struct Tasks {
        pub tasks: Vec<Task>,
        pub highlighted: Vec<TaskId>,
    }

    impl TaskSource for Tasks {
        fn task(&self, id: TaskId) -> Option<&Task> {
            self.tasks.iter().find(|t| t.id == id)
        }

        fn project_name(&self, _: ProjectId) -> Cow<'_, str> {
            Cow::Borrowed("nudo")
        }

        fn is_highlighted(&self, id: TaskId) -> bool {
            self.highlighted.contains(&id)
        }
    }

    impl Tasks {
        /// The rows drawn from these tasks on 2026-10-19, with no icons.
        pub(in crate::tui::view) fn context(&self, global: bool) -> RowContext<'_> {
            RowContext {
                source: self,
                today: "2026-10-19".parse().unwrap(),
                theme: Theme::default(),
                icons: false,
                blink: BlinkPhase::Steady,
                density: Density::Compact,
                global,
                ids: false,
            }
        }
    }

    /// An open task with the id `n`, made on 2026-10-12.
    pub(in crate::tui::view) fn task(n: u128, title: &str, due: Option<&str>) -> Task {
        let made: DateTime<Utc> = "2026-10-12T12:00:00Z".parse().unwrap();
        Task {
            stage: None,
            id: TaskId::from_uuid(Uuid::from_u128(n)),
            project_id: ProjectId::from_uuid(Uuid::from_u128(1000)),
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: due.map(|d| d.parse().unwrap()),
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: made,
            updated_at: made,
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::text::Span;

    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn due_labels_keep_their_format() {
        let today = day("2026-10-19");
        assert_eq!(
            due_label(day("2026-10-09"), None, today, Theme::default()).0,
            "9 Oct"
        );
        assert_eq!(due_label(today, None, today, Theme::default()).0, "today");
        assert_eq!(
            due_label(day("2026-10-20"), None, today, Theme::default()).0,
            "tomorrow"
        );
        assert_eq!(
            due_label(day("2026-10-23"), None, today, Theme::default()).0,
            "Fri"
        );
        assert_eq!(
            due_label(day("2026-11-03"), None, today, Theme::default()).0,
            "3 Nov"
        );
    }

    #[test]
    fn a_time_follows_the_day_in_the_pill_and_never_changes_its_colors() {
        let today = day("2026-10-19");
        let time = NaiveTime::from_hms_opt(9, 5, 0);
        for due in ["2026-10-09", "2026-10-19", "2026-10-20", "2026-10-23"] {
            let plain = due_label(day(due), None, today, Theme::default());
            let timed = due_label(day(due), time, today, Theme::default());
            assert_eq!(timed.0, format!("{} 09:05", plain.0), "{due}");
            assert_eq!((timed.1, timed.2), (plain.1, plain.2), "{due}");
        }
    }

    #[test]
    fn a_timed_task_shows_its_time_when_the_section_names_the_day() {
        use super::testing::{Tasks, task};
        let time = NaiveTime::from_hms_opt(10, 0, 0);
        let mut today = task(1, "today", Some("2026-10-19"));
        today.due_time = time;
        let mut soon = task(2, "soon", Some("2026-10-30"));
        soon.due_time = time;
        let all_day = task(3, "all day", Some("2026-10-19"));
        let tasks = Tasks {
            tasks: vec![today.clone(), soon.clone(), all_day.clone()],
            ..Tasks::default()
        };
        let mut rows = ListRows::new(tasks.context(false), 40);
        let theme = Theme::default();
        // The pills of a task that fits on one line start after the check.
        let column = TitleColumns::of(0, false).first;

        // In its own section the pill is the time alone, in the colors of the day.
        let in_today = rows.pills(&today, 0, Some(SectionKey::Today), column);
        assert_eq!(
            in_today,
            [("10:00".to_string(), theme.warning(), theme.on_alert())]
        );
        let in_date = rows.pills(&soon, 0, Some(SectionKey::Date(day("2026-10-30"))), column);
        let (_, bg, fg) = due_label(day("2026-10-30"), None, day("2026-10-19"), theme);
        assert_eq!(in_date, [("10:00".to_string(), bg, fg)]);
        // An all-day task has no pill there, and elsewhere the pill has day and time.
        assert_eq!(rows.pills(&all_day, 0, Some(SectionKey::Today), column), []);
        let elsewhere = rows.pills(&today, 0, None, column);
        assert_eq!(elsewhere[0].0, "today 10:00");
    }

    #[test]
    fn a_dependency_pill_differs_from_a_blocked_label() {
        use super::testing::{Tasks, task};
        use nudo_core::model::{Label, LabelId, Rgb, TaskRef};
        let awaited = task(2, "awaited", None);
        let mut waiting = task(1, "waiting", None);
        waiting.depends_on = vec![TaskRef {
            id: awaited.id,
            project_id: awaited.project_id,
            title: awaited.title.clone(),
            completed_at: None,
        }];
        waiting.labels = vec![Label {
            id: LabelId::now_v7(),
            project_id: waiting.project_id,
            name: "blocked".into(),
            color: Rgb::new(1, 2, 3),
            description: String::new(),
        }];
        let tasks = Tasks {
            tasks: vec![waiting.clone(), awaited],
            ..Tasks::default()
        };
        let column = TitleColumns::of(0, false).first;
        let mut rows = ListRows::new(tasks.context(false), 40);
        let texts: Vec<String> = rows
            .pills(&waiting, 0, None, column)
            .into_iter()
            .map(|(text, _, _)| text)
            .collect();
        assert_eq!(texts, ["waiting", "blocked"]);

        let mut context = tasks.context(false);
        context.icons = true;
        let mut rows = ListRows::new(context, 40);
        let pills = rows.pills(&waiting, 0, None, column);
        assert_eq!(pills[0].0, "\u{f0c1} waiting");
        assert_eq!(pills[1].0, "blocked");
    }

    #[test]
    fn a_due_label_of_another_year_has_its_year() {
        let today = day("2026-12-30");
        let label = |due: &str| due_label(day(due), None, today, Theme::default()).0;
        assert_eq!(label("2027-11-30"), "30 Nov 2027");
        assert_eq!(
            label("2025-12-24"),
            "24 Dec 2025",
            "overdue since last year"
        );
        assert_eq!(label("2026-12-02"), "2 Dec", "overdue this year");
        // Within the week, the weekday alone says it, even in the next year.
        assert_eq!(label("2027-01-02"), "Sat");
        assert_eq!(label("2026-12-31"), "tomorrow");
    }

    #[test]
    fn a_pill_that_does_not_fit_starts_the_next_line() {
        assert_eq!(pill_lines(&[], 20), Vec::<Vec<usize>>::new());
        assert_eq!(pill_lines(&[5, 6, 7], 20), [vec![0, 1, 2]]);
        // 5 + 1 + 6 = 12 fits; one more column and a pill of 8 does not.
        assert_eq!(pill_lines(&[5, 6, 8], 20), [vec![0, 1], vec![2]]);
        // A pill wider than the room still gets a line, alone.
        assert_eq!(pill_lines(&[25, 3], 20), [vec![0], vec![1]]);
        assert_eq!(pill_lines(&[3, 25, 3], 20), [vec![0], vec![1], vec![2]]);
    }

    /// Titles of every kind: plain, with Markdown, wide characters, odd spacing, and long.
    const TITLES: &[&str] = &[
        "",
        "   ",
        "milk",
        "buy milk and eggs",
        "  repeated   spaces\tand\ttabs  ",
        "a\u{a0}no-break\u{3000}ideographic space",
        "**bold** and _italic_ and ~~gone~~",
        "`code` in a title that is long enough to wrap at most widths",
        "[a link](https://example.com/a/very/long/path) and more",
        "<b>html</b> & entities &amp; \\*escapes\\*",
        "# not a heading, - not a list, 1. not a number, > not a quote",
        "日本語のタスクのタイトルはとても長いです",
        "emoji 🎉🎉 and flags 🇪🇸 and family 👨‍👩‍👧",
        "a supercalifragilisticexpialidocious word that has to be cut",
        "x",
        "Task 4 has a title long enough to wrap in the list, because it goes on and on \
         about everything there is to do before it can be called done",
    ];

    /// A task with the given links, notes and comments.
    fn marked(links: usize, notes: bool, comments: usize) -> Task {
        use nudo_core::model::{Comment, CommentId, LinkId, LinkKind, LinkState, TaskLink};
        use uuid::Uuid;
        let mut task = super::testing::task(1, "t", None);
        if notes {
            task.notes_md = "notes".into();
        }
        task.comments = (0..comments)
            .map(|n| Comment {
                id: CommentId::from_uuid(Uuid::from_u128(n as u128 + 1)),
                task_id: task.id,
                body_md: "c".into(),
                author: String::new(),
                created_at: task.created_at,
            })
            .collect();
        task.links = (0..links)
            .map(|n| TaskLink {
                id: LinkId::from_uuid(Uuid::from_u128(n as u128 + 1)),
                source: "github:github.com/xleon/nudo".into(),
                kind: LinkKind::Issue,
                remote_id: "1".into(),
                url: "https://github.com/xleon/nudo/issues/1".into(),
                title: "Remote".into(),
                state: LinkState::Open,
            })
            .collect();
        task
    }

    #[test]
    fn a_task_with_only_a_link_is_marked_with_icons_alone() {
        let task = marked(1, false, 0);
        assert_eq!(row_marks(&task, true), " \u{e725} ");
        assert_eq!(row_marks(&task, false), "");
    }

    #[test]
    fn the_remote_icon_follows_the_notes_and_comments_icons() {
        let task = marked(2, true, 1);
        assert_eq!(row_marks(&task, true), " \u{f24a} \u{f0e5} \u{e725} ");
    }

    #[test]
    fn row_marks_end_each_icon_with_a_space() {
        for (notes, comments, links, marks) in [
            (true, 0, 0, " \u{f24a} "),
            (false, 1, 0, " \u{f0e5} "),
            (true, 1, 0, " \u{f24a} \u{f0e5} "),
            (true, 1, 1, " \u{f24a} \u{f0e5} \u{e725} "),
        ] {
            let task = marked(links, notes, comments);
            let got = row_marks(&task, true);
            assert_eq!(got, marks);
            assert!(got.ends_with(' '));
            assert_eq!(got.width(), marks.chars().count());
        }
    }

    #[test]
    fn a_task_without_links_has_no_remote_icon() {
        for (notes, comments) in [(false, 0), (true, 0), (false, 1), (true, 1)] {
            let task = marked(0, notes, comments);
            assert!(!row_marks(&task, true).contains('\u{e725}'));
        }
    }

    #[test]
    fn title_layout_counts_the_lines_of_the_laid_out_title() {
        let theme = Theme::default();
        for title in TITLES {
            for space in 1..=40usize {
                // The first line has the room the id leaves it, the rest the whole width.
                for first in [space, space.saturating_sub(ids_width(true))] {
                    let laid_out =
                        wrap_spans_hanging(markdown_inline::inline(title, theme), first, space);
                    let (rows, last) = title_layout(title, theme, first, space);
                    assert_eq!(
                        rows,
                        laid_out.len(),
                        "{title:?} in {first} and {space} columns"
                    );
                    let drawn = laid_out
                        .last()
                        .map_or(0, |row| row.iter().map(Span::width).sum::<usize>());
                    assert_eq!(
                        last, drawn,
                        "the last line of {title:?} in {first} and {space} columns"
                    );
                }
            }
        }
    }

    #[test]
    fn a_plain_title_that_fits_takes_one_line_and_one_that_does_not_wraps() {
        let theme = Theme::default();
        assert_eq!(title_layout("buy milk", theme, 8, 8), (1, 8));
        assert_eq!(title_layout("buy milk", theme, 7, 7).0, 2);
        assert_eq!(title_layout("", theme, 1, 1), (1, 0));
        let spans = vec![Span::raw("buy milk")];
        assert_eq!(wrap_spans_hanging(spans, 7, 7).len(), 2);
    }
}
