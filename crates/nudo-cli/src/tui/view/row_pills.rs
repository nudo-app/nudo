//! What a task row carries besides its title: the pills of its stage, due date, blocked
//! state and labels, the project before its title, and the marker at the end of its first
//! line. `row_layout` measures the row with them.

use std::borrow::Cow;

use chrono::{NaiveDate, NaiveTime};
use nudo_core::model::{ProjectId, Task};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::pills::{
    Pill, due_label, due_text, label_pills, stage_pill_of, stage_to_show, waiting_pill,
};
use super::row_layout::{
    ListRows, MARKER_ROOM, PROJECT_SEPARATOR, RowContext, pill_room, title_left,
};
use crate::tui::app::{SectionKey, Subtasks};
use crate::tui::shared::pill;
use crate::tui::shared::text::truncate;
use crate::tui::view::icons;
use crate::tui::view::task_row::{SUBTASKS_FOLDED, SUBTASKS_SHOWN};

/// The marker of a task row: whether its subtasks show or are folded, or how many open ones
/// are too deep to show (`+3`, with the mark of open questions when one needs input).
pub(super) fn marker_text(subtasks: Subtasks, icons: bool) -> Cow<'static, str> {
    match subtasks {
        Subtasks::None => Cow::Borrowed(""),
        Subtasks::Shown => Cow::Borrowed(SUBTASKS_SHOWN),
        Subtasks::Folded => Cow::Borrowed(SUBTASKS_FOLDED),
        Subtasks::Below { open, waiting, .. } => {
            let mark = match (waiting, icons) {
                (false, _) => "",
                (true, false) => crate::marks::QUESTIONS,
                (true, true) => icons::QUESTION,
            };
            Cow::Owned(format!("+{open}{}", mark.trim()))
        }
    }
}

/// The columns at the end of the row for its `marker`: the marker and a free column after
/// it, and never fewer than [`MARKER_ROOM`].
pub(super) fn marker_room(marker: &str) -> usize {
    MARKER_ROOM.max(marker.width() + 1)
}

/// Puts the `marker` of a task at the end of the first line of its row, `width` columns
/// wide, before the free column; nothing for a task without one. In a row too narrow for
/// both, what is on the line is cut to leave the marker its columns.
pub(super) fn push_marker(spans: &mut Vec<Span<'static>>, marker: Span<'static>, width: usize) {
    if marker.content.is_empty() {
        return;
    }
    let at = width.saturating_sub(marker_room(&marker.content));
    let used = clip(spans, at);
    spans.push(Span::raw(" ".repeat(at - used)));
    spans.push(marker);
}

/// Cuts each of `lines` to `width` columns.
pub(super) fn clip_lines(lines: &mut [Line<'static>], width: usize) {
    for line in lines {
        clip(&mut line.spans, width);
    }
}

/// Cuts `spans` to `width` columns, and returns how many they take then.
fn clip(spans: &mut Vec<Span<'static>>, width: usize) -> usize {
    let mut used = 0;
    spans.retain_mut(|span| {
        let room = width - used;
        if span.width() > room {
            let fits = |(at, c): &(usize, char)| span.content[..at + c.len_utf8()].width() <= room;
            let end = (span.content.char_indices().take_while(fits).last())
                .map_or(0, |(at, c)| at + c.len_utf8());
            span.content = span.content[..end].to_string().into();
        }
        used += span.width();
        !span.content.is_empty()
    });
    used
}

impl ListRows<'_> {
    fn due(&mut self, due: NaiveDate, time: Option<NaiveTime>) -> Pill {
        let RowContext { today, theme, .. } = self.context;
        let entry = self.due.entry((due, time));
        let icons = self.context.icons;
        let pill = entry.or_insert_with(|| due_label(due, time, today, icons, theme));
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
        let Pill { fg, .. } = self.due(due, None);
        let time = time.format("%H:%M").to_string();
        Some(due_text(&time, fg, self.context.icons))
    }

    /// The stage pill of a task, which goes first, when it shows one (see [`stage_to_show`]).
    fn stage_pill(&mut self, task: &Task) -> Option<Pill> {
        let RowContext {
            theme,
            icons,
            source,
            ..
        } = self.context;
        let stage = stage_to_show(task)?;
        let pill = self
            .stages
            .entry((task.project_id, stage))
            .or_insert_with(|| {
                stage_pill_of(
                    stage,
                    source.stage_def(task.project_id, stage),
                    icons,
                    theme,
                )
            });
        Some(pill.clone())
    }

    /// The project of a top-level task in mixed views, as bare text before its title,
    /// with [`PROJECT_SEPARATOR`] between them, in the dim colour; a name wider than half
    /// the row is cut.
    pub(super) fn project_pill(&mut self, task: &Task, depth: u8, width: usize) -> Option<Pill> {
        let RowContext { theme, global, .. } = self.context;
        if !global || depth != 0 {
            return None;
        }
        // A long name takes at most half the row, so the title keeps room beside it.
        let half = pill_room(width, title_left(depth, self.context.ids)) / 2;
        let name = truncate(
            &self.project(task.project_id),
            half.saturating_sub(2).max(1),
        );
        Some(Pill::text(
            format!("{name} {PROJECT_SEPARATOR}"),
            theme.dim_color(),
        ))
    }

    fn project(&mut self, id: ProjectId) -> String {
        let source = self.context.source;
        let entry = self.projects.entry(id);
        let name = entry.or_insert_with(|| source.project_name(id).into_owned());
        name.clone()
    }

    /// The pills of a task, below its title or, in the comfortable density, on its line
    /// when they all fit, in this order: the stage pill (see
    /// [`stage_to_show`]); the due pill (see [`ListRows::due_pill`]); the pill of a blocked
    /// task; then its [labels](label_pills). The project goes before the title instead (see
    /// [`ListRows::project_pill`]). A pill always shows whole, except one wider than the whole row,
    /// which is cut to fit it; a row without room for even an empty pill shows none.
    pub(super) fn pills(
        &mut self,
        task: &Task,
        section: Option<SectionKey>,
        (column, width): (usize, usize),
    ) -> Vec<Pill> {
        let RowContext { today, theme, .. } = self.context;
        let section_date = match section {
            Some(SectionKey::Today) => Some(today),
            Some(SectionKey::Date(d)) => Some(d),
            _ => None,
        };
        let mut pills = Vec::new();
        if self.context.stage_pills {
            pills.extend(self.stage_pill(task));
        }
        pills.extend(self.due_pill(task, section_date));
        if task.is_blocked() {
            pills.push(waiting_pill(theme));
        }
        pills.extend(label_pills(task, theme));
        let room = pill_room(width, column);
        if room > pill::width("…") {
            for Pill { text, .. } in &mut pills {
                if text.width() > room - 2 {
                    *text = truncate(text, room - 2);
                }
            }
        } else {
            pills.clear();
        }
        pills
    }
}
