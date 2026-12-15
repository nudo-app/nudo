//! The header of the open task as a table: each field in a row, its label in one column and
//! its value in another, in a rounded frame.
//!
//! ```text
//! ╭──────────┬───────────────────────────────────╮
//! │ id       │ 1d0a51                            │
//! ├──────────┼───────────────────────────────────┤
//! │ depends  │ [0d2bbd] Detalle de tarea: título │
//! │          │          y notas en Markdown      │
//! │          │ [a1b2c3] Otra dependencia         │
//! ├──────────┼───────────────────────────────────┤
//! │ due      │ 30 nov · en 2 días                │
//! ╰──────────┴───────────────────────────────────╯
//! ```
//!
//! A rule between fields and none between the entries of one. The borders are drawing: the
//! rows are [`Join::Table`] and [`Join::Layout`], so copying gives `depends   [0d2bbd] title`
//! (ADR 0070). A header too narrow for the frame is drawn without it, a rule under the
//! title's labels and each field as [`field_lines`] lays it out.

use chrono::Local;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::detail::{DetailLine, DetailPane, LABEL_WIDTH, rule, selected_line_without_bar};
use super::detail_comments::ButtonSpot;
use super::detail_fields::{
    CellRow, MIN_VALUE, cell_rows, date_value, field_lines, link_rows, wrap_value,
};
use super::detail_remotes::remote_cell;
use super::hyperlink::Hyperlink;
use super::icons;
use super::pills::{AUTO_MARK, stage_in};
use crate::tui::app::DetailItem;
use crate::tui::app::frame_map::DetailButton;
use crate::tui::shared::markdown_inline;
use crate::tui::shared::text::Join;
use crate::tui::shared::theme::Theme;
use crate::width::pad_to_width;

/// The column where a value starts in the frame: its border, a space, the label column, the
/// separator and a space.
pub(super) const VALUE_COL: usize = LABEL_WIDTH + 4;

/// Columns the frame takes after the value: a space and the border.
const RIGHT: usize = 2;

/// The narrowest a header can be to have the frame: [`MIN_VALUE`] columns for the value.
const MIN_BOX: usize = VALUE_COL + MIN_VALUE + RIGHT;

/// What an entry of a field shows.
pub(super) enum Value {
    /// Spans that wrap keeping their parts together.
    Parts(Vec<Span<'static>>),
    /// `[id] title`: the title wraps under the id.
    Linked {
        lead: Vec<Span<'static>>,
        title: Vec<Span<'static>>,
    },
    /// Rows already laid out, with whether each follows the one above with a space.
    Rows(Vec<(Vec<Span<'static>>, bool)>),
}

/// One of the values of a field; the item says what a click on it selects.
pub(super) struct Entry {
    pub value: Value,
    pub item: Option<DetailItem>,
    pub selected: bool,
    /// A button at the end of its first row: what it does and what it shows.
    pub button: Option<(DetailButton, String)>,
}

impl Entry {
    pub(super) fn parts(value: Vec<Span<'static>>) -> Self {
        Self {
            value: Value::Parts(value),
            item: None,
            selected: false,
            button: None,
        }
    }

    /// The rows of its value in `room` columns.
    fn rows(&self, room: usize) -> Vec<CellRow> {
        match &self.value {
            Value::Parts(value) => cell_rows(wrap_value(value.clone(), room)),
            Value::Linked { lead, title } => link_rows(lead, title, room, self.reserve(room)),
            Value::Rows(rows) => cell_rows(rows.clone()),
        }
    }

    /// The columns its button takes at the end of the first row, with the space before it:
    /// none without one, or where the title would be too narrow beside it.
    fn reserve(&self, room: usize) -> usize {
        let (Value::Linked { lead, .. }, Some((_, glyph))) = (&self.value, &self.button) else {
            return 0;
        };
        let hang: usize = lead.iter().map(|s| s.content.width()).sum();
        let reserve = glyph.width() + 1;
        if room < hang + reserve + MIN_VALUE {
            0
        } else {
            reserve
        }
    }

    /// Its value on one line of spans, as a header without the frame wraps it.
    fn flat(&self) -> Vec<Span<'static>> {
        match &self.value {
            Value::Parts(value) => value.clone(),
            Value::Linked { lead, title } => lead.iter().chain(title).cloned().collect(),
            Value::Rows(rows) => rows.iter().flat_map(|(row, _)| row.clone()).collect(),
        }
    }
}

/// A field of the header: its label, with one entry or more.
pub(super) struct FieldCell {
    pub label: String,
    pub entries: Vec<Entry>,
}

/// The header drawn: its lines, the item each one shows, and the line each entry of each
/// field starts at.
pub(super) struct Table {
    pub lines: Vec<DetailLine>,
    pub items: Vec<Option<DetailItem>>,
    pub starts: Vec<Vec<usize>>,
    /// The buttons: the line of the table, what it does and the columns it takes.
    pub buttons: Vec<(usize, DetailButton, usize)>,
}

impl Table {
    fn push(&mut self, line: Line<'static>, join: Join, item: Option<DetailItem>) {
        self.lines.push((line, join));
        self.items.push(item);
    }
}

/// The columns a value has on a line, drawn with the frame or without it.
pub(super) fn value_room(width: usize) -> usize {
    if width >= MIN_BOX {
        width - VALUE_COL - RIGHT
    } else {
        width.saturating_sub(LABEL_WIDTH).max(1)
    }
}

/// A horizontal border `width` columns wide, with `left`, `cross` and `right` as its ends
/// and where the label column ends.
fn frame(width: usize, [left, cross, right]: [char; 3]) -> String {
    let label = VALUE_COL - 3;
    let value = width - VALUE_COL;
    format!(
        "{left}{}{cross}{}{right}",
        "─".repeat(label),
        "─".repeat(value)
    )
}

/// The fields `width` columns wide, with the frame when `boxed`.
pub(super) fn draw(fields: &[FieldCell], width: usize, boxed: bool, theme: Theme) -> Table {
    let mut table = Table {
        lines: Vec::new(),
        items: Vec::new(),
        starts: Vec::new(),
        buttons: Vec::new(),
    };
    let border = theme.markdown().table_border;
    let layout = |text: String| (Line::styled(text, border), Join::Layout);
    if boxed {
        let (line, join) = layout(frame(width, ['╭', '┬', '╮']));
        table.push(line, join, None);
    }
    for (f, field) in fields.iter().enumerate() {
        if boxed && f > 0 {
            let (line, join) = layout(frame(width, ['├', '┼', '┤']));
            table.push(line, join, None);
        }
        let starts = field_rows(&mut table, field, width, boxed, theme);
        table.starts.push(starts);
    }
    if boxed {
        let (line, join) = layout(frame(width, ['╰', '┴', '╯']));
        table.push(line, join, None);
    }
    table
}

/// The rows of `field`, with the line each of its entries starts at.
fn field_rows(
    table: &mut Table,
    field: &FieldCell,
    width: usize,
    boxed: bool,
    theme: Theme,
) -> Vec<usize> {
    let mut starts = Vec::new();
    for (e, entry) in field.entries.iter().enumerate() {
        starts.push(table.lines.len());
        let text = if e == 0 {
            field.label.clone()
        } else {
            String::new()
        };
        let label = Span::styled(text, theme.dim());
        if boxed {
            entry_rows(table, &label, entry, width, theme);
        } else {
            loose_rows(table, &label, entry, width, theme);
        }
    }
    starts
}

/// The rows of `entry` inside the frame. `label` is empty past a field's first entry.
fn entry_rows(table: &mut Table, label: &Span<'static>, entry: &Entry, width: usize, theme: Theme) {
    let border = theme.markdown().table_border;
    let room = value_room(width);
    let button = entry.button.as_ref().filter(|_| entry.reserve(room) > 0);
    for (i, row) in entry.rows(room).into_iter().enumerate() {
        let first = i == 0;
        let shown = button.filter(|_| first);
        // The text of a row ends at the border, or where the button starts.
        let end = width - shown.map_or(1, |(_, glyph)| RIGHT + glyph.width());
        let join = row_join(first, !label.content.is_empty(), end, row.wrap);
        // The detail moves the left border a column out, into its margin, which leaves the
        // space before the label (`reach_the_margin`); the label's column keeps its width.
        let text = if first { &label.content } else { "" };
        let label = Span::styled(pad_to_width(text, LABEL_WIDTH + 1), label.style);
        let cell = value_cell(entry, row.spans, shown, room, theme);
        if let Some((kind, glyph)) = shown {
            table
                .buttons
                .push((table.lines.len(), *kind, glyph.width()));
        }
        let mut spans = vec![Span::styled("│", border), label, Span::styled("│", border)];
        spans.extend(cell);
        spans.push(Span::styled("│", border));
        table.push(Line::from(spans), join, entry.item);
    }
}

/// How a row of an entry follows the one above, from the frame's column where its text
/// starts to where it ends. `labelled` says the entry's first row carries the field's label.
fn row_join(first: bool, labelled: bool, end: usize, wrap: Option<bool>) -> Join {
    // The label starts right after the border (see `reach_the_margin`).
    let (indent, sep) = if first && labelled {
        (1, Some(VALUE_COL - 2))
    } else {
        (VALUE_COL, None)
    };
    let wrap = wrap.filter(|_| !first);
    Join::Table {
        indent,
        sep,
        end,
        wrap,
    }
}

/// The value cell of a row: a blank column after the separator, then the value, the button at the value's last column if it has one, then blank up to the space
/// before the border.
fn value_cell(
    entry: &Entry,
    value: Vec<Span<'static>>,
    button: Option<&(DetailButton, String)>,
    room: usize,
    theme: Theme,
) -> Vec<Span<'static>> {
    let mut used = value.iter().map(|s| s.content.width()).sum::<usize>();
    let mut cell = vec![Span::raw(" ")];
    cell.extend(value);
    if let Some((_, glyph)) = button {
        let gap = room.saturating_sub(used + glyph.width());
        let shown = Span::styled(glyph.clone(), Style::new().fg(theme.accent()));
        cell.extend([Span::raw(" ".repeat(gap)), shown]);
        used += gap + glyph.width();
    }
    cell.push(Span::raw(" ".repeat((room + 1).saturating_sub(used))));
    if entry.selected {
        for span in &mut cell {
            span.style = theme.selection().patch(span.style);
        }
    }
    cell
}

/// The rows of `entry` in a header without the frame, as the fields were laid out before it.
fn loose_rows(table: &mut Table, label: &Span<'static>, entry: &Entry, width: usize, theme: Theme) {
    let Value::Rows(rows) = &entry.value else {
        for (line, join) in field_lines(label, entry.flat(), width) {
            let line = if entry.selected {
                selected_line_without_bar(line, width, theme)
            } else {
                line
            };
            table.push(line, join, entry.item);
        }
        return;
    };
    for (i, (row, space)) in rows.iter().enumerate() {
        let pad = |text: &str| Span::styled(pad_to_width(text, LABEL_WIDTH), label.style);
        let (lead, join) = match (label.content.is_empty(), i) {
            (false, 0) => (pad(&label.content), Join::Break),
            (true, 0) => (pad(""), Join::Break),
            _ => (
                pad(""),
                Join::Wrap {
                    space: *space,
                    indent: LABEL_WIDTH,
                },
            ),
        };
        let mut line = vec![lead];
        line.extend(row.iter().cloned());
        table.push(Line::from(line), join, entry.item);
    }
}

/// The header laid out: its lines, the item each one shows, where the terminal can open its
/// links and where its buttons are.
pub(super) struct HeaderTable {
    pub lines: Vec<DetailLine>,
    pub items: Vec<Option<DetailItem>>,
    pub links: Vec<Hyperlink>,
    pub buttons: Vec<ButtonSpot>,
}

impl DetailPane<'_> {
    /// The header `width` columns wide: the fields of the task, the dependencies and the
    /// links in a table, or under a rule when there is no room for the frame. The detail's
    /// line `first` is its first; the lines come with the item each one shows and where the
    /// terminal can open the links.
    pub(super) fn header_table(&self, width: usize, first: usize) -> HeaderTable {
        let mut fields = self.header_fields();
        let (remote, pending) = match remote_cell(self.task, value_room(width), self.theme) {
            Some((cell, pending)) => (Some(cell), Some(pending)),
            None => (None, None),
        };
        let boxed = width >= MIN_BOX;
        fields.extend(remote);
        let table = draw(&fields, width, boxed, self.theme);
        let (mut lines, mut items) = (Vec::new(), Vec::new());
        if !boxed {
            lines.push((rule(width, self.theme), Join::Break));
            items.push(None);
        }
        let offset = first + lines.len();
        let links = pending.map_or_else(Vec::new, |pending| {
            let starts = table.starts.last().map_or(&[][..], Vec::as_slice);
            let col = if boxed { VALUE_COL } else { LABEL_WIDTH };
            pending.place(starts, offset, col)
        });
        let buttons = (table.buttons.into_iter())
            .map(|(line, kind, wide)| ButtonSpot::new(offset + line, RIGHT, wide, kind))
            .collect();
        lines.extend(table.lines);
        items.extend(table.items);
        HeaderTable {
            lines,
            items,
            links,
            buttons,
        }
    }

    /// The id, the project and the parent, the dependencies, and the due date and when it
    /// was created and done.
    fn header_fields(&self) -> Vec<FieldCell> {
        let task = self.task;
        let today = self.today;
        let theme = self.theme;
        let field = |label: String, value: Vec<Span<'static>>| FieldCell {
            label,
            entries: vec![Entry::parts(value)],
        };
        let mut fields = vec![
            field(
                fl!("tui-field-id"),
                vec![Span::styled(task.short_id(), theme.dim())],
            ),
            field(
                fl!("tui-field-project"),
                vec![Span::styled(
                    self.project.to_string(),
                    Style::new().fg(theme.accent()),
                )],
            ),
        ];
        if let Some(parent) = self.parent {
            // The parent's short id is a link to it, like the ones in the notes.
            let lead = vec![
                Span::styled("[", theme.dim()),
                Span::styled(parent.short_id(), theme.markdown().task_link),
                Span::styled("] ", theme.dim()),
            ];
            fields.push(FieldCell {
                label: fl!("tui-field-parent"),
                entries: vec![Entry {
                    value: Value::Linked {
                        lead,
                        title: markdown_inline::inline(&parent.title, theme),
                    },
                    item: None,
                    selected: false,
                    button: None,
                }],
            });
        }
        fields.extend(self.dependency_cells());
        if let Some(stage) = task.stage {
            let def = stage_in(self.stages, Some(stage));
            // The mark the list puts before it, which says it is set automatically.
            let mark = if self.icons { icons::AUTO } else { AUTO_MARK };
            fields.push(field(
                fl!("tui-field-stage"),
                vec![Span::styled(
                    format!("{mark} {}", crate::i18n::stage_label(stage, def)),
                    theme.stage(def).0,
                )],
            ));
        }
        if let Some(due) = task.due_date {
            let style = match (task.is_completed(), due.cmp(&today)) {
                (true, _) => Style::new(),
                (false, std::cmp::Ordering::Less) => Style::new().fg(theme.danger()),
                (false, std::cmp::Ordering::Equal) => Style::new().fg(theme.warning()),
                (false, std::cmp::Ordering::Greater) => Style::new(),
            };
            fields.push(field(
                fl!("tui-field-due"),
                date_value(due, task.due_time, today, style, theme),
            ));
        }
        let created = task.created_at.with_timezone(&Local).date_naive();
        fields.push(field(
            fl!("tui-field-created"),
            date_value(created, None, today, Style::new(), theme),
        ));
        if let Some(done) = task.completed_at {
            let done = done.with_timezone(&Local).date_naive();
            let style = Style::new().fg(theme.success());
            fields.push(field(
                fl!("tui-field-done"),
                date_value(done, None, today, style, theme),
            ));
        }
        fields
    }
}

/// Whether the header at `width` columns is drawn in a frame.
pub(super) fn is_boxed(width: usize) -> bool {
    width >= MIN_BOX
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(line: &DetailLine) -> String {
        line.0.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    fn field(label: &str, values: &[&str]) -> FieldCell {
        FieldCell {
            label: label.into(),
            entries: values
                .iter()
                .map(|v| Entry::parts(vec![Span::raw((*v).to_string())]))
                .collect(),
        }
    }

    fn fields() -> Vec<FieldCell> {
        vec![
            field("id", &["abc123"]),
            field("depends", &["one", "two"]),
            field("due", &["Mon 19 Oct 2026 · today"]),
        ]
    }

    #[test]
    fn the_frame_has_rounded_corners_and_the_crossings_of_a_grid() {
        let table = draw(&fields(), 40, true, Theme::default());
        let rows: Vec<String> = table.lines.iter().map(text).collect();
        assert_eq!(rows[0], format!("╭{}┬{}╮", "─".repeat(10), "─".repeat(27)));
        assert!(rows[2].starts_with("├─") && rows[2].contains('┼') && rows[2].ends_with('┤'));
        let last = rows.last().unwrap();
        assert!(last.starts_with('╰') && last.contains('┴') && last.ends_with('╯'));
        assert!(rows[1].starts_with("│id        │ abc123"), "{rows:#?}");
    }

    #[test]
    fn no_line_is_wider_than_the_table() {
        for width in [MIN_BOX, 30, 40, 80] {
            let table = draw(&fields(), width, true, Theme::default());
            for line in &table.lines {
                assert_eq!(line.0.width(), width, "{}", text(line));
            }
        }
    }

    #[test]
    fn the_entries_of_a_field_have_no_rule_between_them() {
        let table = draw(&fields(), 40, true, Theme::default());
        let rows: Vec<String> = table.lines.iter().map(text).collect();
        let two = rows.iter().position(|r| r.contains("two")).unwrap();
        assert!(rows[two - 1].contains("one"), "{rows:#?}");
        // The rows of the frame are layout; the entries are cells.
        let cell = Join::Table {
            indent: VALUE_COL,
            sep: None,
            end: 39,
            wrap: None,
        };
        assert_eq!(table.lines[two].1, cell);
        assert_eq!(table.lines[0].1, Join::Layout);
        assert_eq!(table.starts, [vec![1], vec![3, 4], vec![6]]);
    }

    #[test]
    fn without_room_for_the_value_there_is_no_frame() {
        let table = draw(&fields(), MIN_BOX - 1, false, Theme::default());
        let rows: Vec<String> = table.lines.iter().map(text).collect();
        assert!(
            rows.iter().all(|r| !r.contains(['│', '╭', '─'])),
            "{rows:#?}"
        );
        assert!(rows[0].starts_with("id       abc123"), "{rows:#?}");
        assert_eq!(value_room(MIN_BOX - 1), MIN_BOX - 1 - LABEL_WIDTH);
        assert_eq!(value_room(MIN_BOX), MIN_VALUE);
    }

    fn linked(button: bool) -> Vec<FieldCell> {
        let lead = vec![Span::raw("[abc123] ")];
        let kind = DetailButton::Delete(nudo_core::model::CommentId::default());
        let entry = Entry {
            value: Value::Linked {
                lead,
                title: vec![Span::raw("a title")],
            },
            item: None,
            selected: false,
            button: button.then(|| (kind, "✕".to_string())),
        };
        vec![FieldCell {
            label: "waiting".into(),
            entries: vec![entry],
        }]
    }

    #[test]
    fn the_selected_row_has_the_background_and_no_bar() {
        let theme = Theme::default();
        for (width, boxed) in [(40, true), (MIN_BOX - 1, false)] {
            let mut fields = linked(false);
            fields[0].entries[0].selected = true;
            let table = draw(&fields, width, boxed, theme);
            let rows: Vec<&DetailLine> = table
                .lines
                .iter()
                .filter(|l| text(l).contains("a title"))
                .collect();
            rows.first().expect("a row with the title");
            for line in &table.lines {
                assert!(!text(line).contains('▌'), "{}", text(line));
            }
            for line in rows {
                let styled = line.0.style.bg == Some(theme.selection_bg())
                    || line
                        .0
                        .spans
                        .iter()
                        .any(|s| s.style.bg == Some(theme.selection_bg()));
                assert!(styled, "{}", text(line));
            }
        }
    }

    #[test]
    fn a_button_ends_at_the_values_last_column_and_is_recorded() {
        let table = draw(&linked(true), 40, true, Theme::default());
        let row = text(&table.lines[1]);
        assert!(row.ends_with("a title        ✕ │"), "{row}");
        assert_eq!(table.buttons.len(), 1);
        assert_eq!((table.buttons[0].0, table.buttons[0].2), (1, 1));
        let table = draw(&linked(false), 40, true, Theme::default());
        assert_eq!(table.buttons.len(), 0);
    }

    #[test]
    fn there_is_no_button_without_the_frame_or_room() {
        let table = draw(&linked(true), MIN_BOX - 1, false, Theme::default());
        assert_eq!(table.buttons.len(), 0);
        let table = draw(&linked(true), MIN_BOX, true, Theme::default());
        assert_eq!(table.buttons.len(), 0, "no room for it");
    }
}
