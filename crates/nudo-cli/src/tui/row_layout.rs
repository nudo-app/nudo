//! How tall each row of the list is, without building it: a frame measures every row to
//! scroll, but builds only the ones on screen. The parts of a task row that decide its
//! height are worked out here, for the measurement and for the row that `ui` builds, so
//! that the two cannot drift apart.

use std::collections::HashMap;

use chrono::{Days, NaiveDate};
use nudo_core::model::Task;
use ratatui::style::Color;
use unicode_width::UnicodeWidthStr;
use uuid::Uuid;

use super::app::{App, Row, SectionKey};
use super::dates;
use super::icons;
use super::markdown;
use super::pill;
use super::text::{truncate, wrap_count, wrap_spans};
use super::theme::Theme;

/// A pill's label and its background and text colors.
pub(super) type Pill = (String, Color, Color);

/// The pill labels of one drawing of the list. Thousands of rows share a few dozen due
/// dates and projects, and each label goes through the catalog. It lives for one frame,
/// so nothing in it can go stale.
#[derive(Default)]
pub(super) struct Labels {
    due: HashMap<NaiveDate, Pill>,
    projects: HashMap<Uuid, String>,
}

impl Labels {
    fn due(&mut self, app: &App, due: NaiveDate) -> Pill {
        let entry = self.due.entry(due);
        let pill = entry.or_insert_with(|| due_label(due, app.today, &app.theme));
        pill.clone()
    }

    fn project(&mut self, app: &App, id: Uuid) -> String {
        let entry = self.projects.entry(id);
        let name = entry.or_insert_with(|| app.project_name(id).into_owned());
        name.clone()
    }
}

/// An item of the list as drawn: a row, or the blank line before a section.
pub(super) struct ListItem {
    /// The index of its row in [`App::rows`]; `None` for a blank line.
    pub row: Option<usize>,
    /// The section it is in; a header is in its own.
    pub section: Option<SectionKey>,
    pub height: usize,
}

/// The items of `rows` drawn `width` columns wide, measured but not built, and the item
/// of the selected row. A blank line goes before every section but the first. Drawing
/// only: the selection indexes rows, so it is shifted by the blank lines above it.
pub(super) fn list_items(
    app: &App,
    rows: &[Row],
    width: usize,
    labels: &mut Labels,
) -> (Vec<ListItem>, usize) {
    let mut items = Vec::with_capacity(rows.len() + 16);
    let mut selected = app.selected;
    let mut section = None;
    for (i, row) in rows.iter().enumerate() {
        if let Row::Section { key, .. } = row {
            section = Some(*key);
            if i > 0 {
                items.push(ListItem {
                    row: None,
                    section,
                    height: 1,
                });
                if i <= app.selected {
                    selected += 1;
                }
            }
        }
        let height = row_height(app, row, section, width, labels);
        items.push(ListItem {
            row: Some(i),
            section,
            height,
        });
    }
    (items, selected)
}

/// Lines a list row takes `width` columns wide, as [`ui::row_text`] builds it, selected
/// or not: a section header and a task that is not there take one.
///
/// [`ui::row_text`]: super::ui::row_text
pub(super) fn row_height(
    app: &App,
    row: &Row,
    section: Option<SectionKey>,
    width: usize,
    labels: &mut Labels,
) -> usize {
    let Row::Task { id, depth } = row else {
        return 1;
    };
    let Some(task) = app.task(*id) else {
        return 1;
    };
    let left = left_width(*depth);
    let pills = task_pills(app, task, *depth, section, width, labels);
    let widths: Vec<usize> = pills
        .iter()
        .map(|(label, _, _)| pill::width(label))
        .collect();
    let notes = notes_marker(task, app.icons).width();
    title_rows(&task.title, &app.theme, title_space(width, left, notes))
        + pill_lines(&widths, pill_room(width, left)).len()
}

/// Columns of a task row before its title: the indent of its depth and the check.
pub(super) fn left_width(depth: u8) -> usize {
    3 * (1 + depth as usize) + 2
}

/// Columns for the title of a task row `width` wide, after `left_width` columns and
/// before the notes marker and one free column at the end.
pub(super) fn title_space(width: usize, left_width: usize, notes_width: usize) -> usize {
    width.saturating_sub(left_width + 1 + notes_width).max(1)
}

/// Columns for the pills of a task row `width` wide, under its title.
pub(super) fn pill_room(width: usize, left_width: usize) -> usize {
    width.saturating_sub(left_width + 1)
}

/// The marker after the title of a task with notes.
pub(super) fn notes_marker(task: &Task, icons: bool) -> &'static str {
    match (task.notes_md.trim().is_empty(), icons) {
        (true, _) => "",
        (false, true) => icons::NOTES,
        (false, false) => " ≡",
    }
}

/// The pills below a task's title, in this order. The due date, unless the section header
/// already says it; then the project, in mixed views, unless the parent just above shows
/// it, faded on a completed task. A pill always shows whole, except one wider than the
/// whole row, which is cut to fit it; a row without room for even an empty pill shows
/// none.
pub(super) fn task_pills(
    app: &App,
    task: &Task,
    depth: u8,
    section: Option<SectionKey>,
    width: usize,
    labels: &mut Labels,
) -> Vec<Pill> {
    let section_date = match section {
        Some(SectionKey::Today) => Some(app.today),
        Some(SectionKey::Date(d)) => Some(d),
        _ => None,
    };
    let mut pills = Vec::new();
    if let (Some(due), false) = (task.due_date, task.is_completed())
        && Some(due) != section_date
    {
        pills.push(labels.due(app, due));
    }
    if app.is_global() && depth == 0 {
        let (bg, fg) = if task.is_completed() {
            app.theme.done_pill()
        } else {
            app.theme.quiet_pill(true)
        };
        pills.push((labels.project(app, task.project_id), bg, fg));
    }
    let room = pill_room(width, left_width(depth));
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

/// Lines a task title takes in `space` columns, as [`markdown::inline`] and
/// [`wrap_spans`] lay it out. A title without Markdown is its words a space apart in one
/// style, whose lines are counted without a parse or building them.
pub(super) fn title_rows(title: &str, theme: &Theme, space: usize) -> usize {
    if markdown::is_plain(title) {
        wrap_count(title, space)
    } else {
        wrap_spans(markdown::inline(title, theme), space).len()
    }
}

/// The label of a due date and its pill's background and text colors: red when overdue,
/// yellow today, a quiet one this week and a fainter one later on.
fn due_label(due: NaiveDate, today: NaiveDate, theme: &Theme) -> Pill {
    let (label, (bg, fg)) = if due < today {
        (dates::short(due), (Color::Red, Color::Black))
    } else if due == today {
        (fl!("tui-today"), (Color::Yellow, Color::Black))
    } else if Some(due) == today.checked_add_days(Days::new(1)) {
        (fl!("tui-tomorrow"), theme.quiet_pill(false))
    } else if due < today.checked_add_days(Days::new(7)).unwrap_or(due) {
        (dates::weekday(due), theme.quiet_pill(false))
    } else {
        (dates::short(due), theme.quiet_pill(true))
    };
    (label, bg, fg)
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
            due_label(day("2026-10-09"), today, &Theme::default()).0,
            "9 Oct"
        );
        assert_eq!(due_label(today, today, &Theme::default()).0, "today");
        assert_eq!(
            due_label(day("2026-10-20"), today, &Theme::default()).0,
            "tomorrow"
        );
        assert_eq!(
            due_label(day("2026-10-23"), today, &Theme::default()).0,
            "Fri"
        );
        assert_eq!(
            due_label(day("2026-11-03"), today, &Theme::default()).0,
            "3 Nov"
        );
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

    #[test]
    fn title_rows_count_the_lines_of_the_laid_out_title() {
        let theme = Theme::default();
        for title in TITLES {
            for space in 1..=40 {
                let laid_out = wrap_spans(markdown::inline(title, &theme), space).len();
                assert_eq!(
                    title_rows(title, &theme, space),
                    laid_out,
                    "{title:?} in {space} columns"
                );
            }
        }
    }

    #[test]
    fn a_plain_title_that_fits_takes_one_line_and_one_that_does_not_wraps() {
        let theme = Theme::default();
        assert_eq!(title_rows("buy milk", &theme, 8), 1);
        assert_eq!(title_rows("buy milk", &theme, 7), 2);
        assert_eq!(title_rows("", &theme, 1), 1);
        let spans = vec![Span::raw("buy milk")];
        assert_eq!(wrap_spans(spans, 7).len(), 2);
    }
}
