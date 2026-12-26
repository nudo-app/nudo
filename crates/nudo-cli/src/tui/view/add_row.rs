//! The draft row of a new task: the row the task will have once it is
//! saved, being typed where it will appear, with the buttons of its date and its labels
//! under it. A task's is not one of the list's rows: the list puts it among its items at the
//! place `ListView::draft_slot` gives, every frame, and a sibling of a subtask's at
//! `ListView::sibling_draft_slot`, indented under its parent with the tree's elbow. A
//! subtask's in the detail goes at the end of the open task's subtasks ([`subtask`]). The
//! same row also edits a task in place: it takes the task's own place, with its
//! check and id, instead of going among the rows ([`replace`]).

use nudo_core::config::Density;
use ratatui::layout::{Position, Rect};
use ratatui::text::{Line, Span, Text};

use super::footer_chips::{Look, Placed, chip_line, chip_rows, label_rows, more_after_dates};
use super::pills::Pill;
use super::row_layout::{
    ListItem, ListRows, PROJECT_SEPARATOR, RowContext, ids_width, left_width, pill_room, title_left,
};
use super::task_row::check_and_title;
use super::task_tree::{Branch, lines_from, outdent};
use crate::tui::app::frame_map::DraftDrawn;
use crate::tui::app::{Chip, DraftRow, Input, Row, Subtasks};
use crate::tui::components::text_input::InputDrawn;
use crate::tui::components::with_selection_bar;
use crate::tui::shared::text::{to_u16, truncate};
use crate::tui::shared::theme::Theme;

/// Columns after the bar's before the text of a continuation line, and before the buttons,
/// in the list: the indent and the check of a task row, which the title hangs from.
const INDENT: usize = 3;
/// What each level of the tree adds to it, for a sibling of a subtask.
const LEVEL_INDENT: usize = 3;
/// The same in the detail, where a subtask has no indent before its check.
const SUBTASK_INDENT: usize = 2;
/// Most rows the buttons may take, as under the footer's input.
const CHIP_ROWS_MAX: usize = 4;

/// The draft row laid out for a width and a height: its lines, and where in them the text,
/// the cursor and the buttons are.
pub(super) struct DraftLayout {
    /// The lines of the row, the selection bar in front.
    pub text: Text<'static>,
    pub height: usize,
    /// The rows the text takes, from the first.
    text_rows: usize,
    /// The cursor, as (column, row) within the row.
    cursor: Option<(usize, usize)>,
    drawn: InputDrawn,
    /// The buttons, placed within the row.
    chips: Vec<(Rect, Chip)>,
    /// Columns after the first, the bar's, that the text and the buttons start at.
    indent: usize,
}

impl DraftLayout {
    /// Where the row is once drawn in `area` with its first line `offset` lines from the top
    /// of the area (negative when it starts above), for the frame map.
    pub(super) fn drawn(&self, area: Rect, offset: i32) -> DraftDrawn {
        let at = |rect: Rect| on_screen(area, offset, rect);
        let text = Rect::new(
            to_u16(self.indent),
            0,
            area.width.saturating_sub(to_u16(self.indent)),
            to_u16(self.text_rows),
        );
        DraftDrawn {
            drawn: self.drawn,
            text: at(text),
            area: at(Rect::new(0, 0, area.width, to_u16(self.height))),
            chips: (self.chips.iter())
                .map(|(rect, chip)| (at(*rect), chip.clone()))
                .collect(),
            cursor: self.cursor.and_then(|(column, row)| {
                let place = at(Rect::new(to_u16(column), to_u16(row), 1, 1));
                (place.width > 0).then(|| Position::new(place.x, place.y))
            }),
        }
    }
}

/// `rect`, which is within a row `offset` lines from the top of `area`, as it is on screen:
/// cut to the area, and empty when none of it is in.
fn on_screen(area: Rect, offset: i32, rect: Rect) -> Rect {
    let top = i32::from(area.y) + offset + i32::from(rect.y);
    let from = top.max(i32::from(area.y));
    let to = (top + i32::from(rect.height)).min(i32::from(area.bottom()));
    let (Ok(y), Ok(height)) = (u16::try_from(from), u16::try_from(to - from)) else {
        return Rect::default();
    };
    if height == 0 {
        return Rect::default();
    }
    Rect::new(area.x.saturating_add(rect.x), y, rect.width, height).intersection(area)
}

/// Lays the draft out and puts it among the `items` of the list, before the item of the
/// row at its slot (and the blank line that goes before that), with a blank line before it
/// in the comfortable density, as a sibling has. `rows` are the list's, which the items are
/// of, `branch` where the draft sits in the tree, and `height` the lines of the list.
/// Returns the layout and the index of its item.
pub(super) fn insert(
    draft: &DraftRow,
    (rows, task_rows): (&ListRows, &[Row]),
    items: &mut Vec<ListItem>,
    (branch, height): (Branch, usize),
) -> (DraftLayout, usize) {
    let slot = draft.slot;
    let layout = layout(draft, rows, (branch, height));
    let mut at = (items.iter())
        .position(|item| item.row.is_some_and(|row| row >= slot))
        .unwrap_or(items.len());
    let blank_before = at > 0 && items[at - 1].row.is_none();
    if blank_before {
        at -= 1;
    }
    let blank = |rule| ListItem {
        row: None,
        section: None,
        height: 1,
        rule,
        branch,
        draft: false,
    };
    let comfortable = rows.context.density == Density::Comfortable;
    let sibling = left_width(draft.depth) - 2;
    let sibling_row =
        |row: Option<&Row>| matches!(row, Some(Row::Task { depth, .. }) if *depth == draft.depth);
    let mut put = Vec::with_capacity(3);
    if comfortable {
        // The rule between siblings, as between two tasks.
        let rule = (slot > 0 && sibling_row(task_rows.get(slot - 1))).then_some(sibling);
        put.push(blank(rule));
    }
    let draft_item = ListItem {
        height: layout.height,
        draft: true,
        ..blank(None)
    };
    put.push(draft_item);
    let before_header = matches!(task_rows.get(slot), Some(Row::Section { .. }));
    if blank_before && sibling_row(task_rows.get(slot)) {
        items[at].rule = Some(sibling);
    }
    if before_header && !blank_before {
        put.push(blank(None));
    }
    let index = at + usize::from(comfortable);
    items.splice(at..at, put);
    (layout, index)
}

/// Lays out the draft of an edit and makes it the item of the task's own row,
/// which it replaces, with the branch the row has in the tree. Returns the layout and the
/// index of its item.
pub(super) fn replace(
    draft: &DraftRow,
    (rows, task_rows): (&ListRows, &[Row]),
    items: &mut [ListItem],
    height: usize,
) -> Option<(DraftLayout, usize)> {
    debug_assert!(matches!(task_rows.get(draft.slot), Some(Row::Task { .. })));
    let index = items.iter().position(|item| item.row == Some(draft.slot))?;
    let layout = layout(draft, rows, (items[index].branch, height));
    items[index].height = layout.height;
    items[index].draft = true;
    Some((layout, index))
}

/// The draft laid out in rows `rows.width` wide, in a list `height` lines tall.
fn layout(draft: &DraftRow, rows: &ListRows, (branch, height): (Branch, usize)) -> DraftLayout {
    let RowContext {
        theme,
        icons,
        ids,
        global,
        blink,
        ..
    } = rows.context;
    // After the check go the project, in the views that mix them, and the id of an edit.
    let mut prompt = Vec::new();
    let mut start = 0;
    if let Some(name) = draft.project.as_ref().filter(|_| global) {
        let half = pill_room(rows.task_width(Subtasks::None), title_left(0, ids)) / 2;
        let name = truncate(name, half.saturating_sub(2).max(1));
        let pill = Pill::text(format!("{name} {PROJECT_SEPARATOR}"), theme.dim_color());
        start += pill.width() + 1;
        prompt.extend(pill.spans(icons));
        prompt.push(Span::raw(" "));
    }
    // An edit keeps the task's own check and id; a new task has the check of an open one
    // and no room for an id, so its text starts right after the check.
    let task = draft.editing.and_then(|id| rows.task(id));
    let check = match task {
        Some(task) => {
            let def = (task.stage)
                .and_then(|stage| rows.context.source.stage_def(task.project_id, stage));
            check_and_title(task, def, theme, blink).0
        }
        None => Span::raw("○ "),
    };
    if let Some(task) = task.filter(|_| ids) {
        prompt.push(Span::styled(format!("[{}] ", task.short_id()), theme.dim()));
        start += ids_width(ids);
    }
    let shape = Shape {
        check,
        theme,
        look: Look { icons, blink },
        indent: INDENT + LEVEL_INDENT * usize::from(draft.depth),
        branch,
        outdented: false,
        bar: true,
        width: rows.width,
        height,
    };
    build(draft.input, prompt, start, &shape)
}

/// The draft of a new subtask laid out as one of the open task's subtasks in the detail,
/// `width` columns wide, in a detail `height` lines tall: with no bar, as nothing is
/// highlighted while typing.
pub(super) fn subtask(
    input: &Input,
    (depth, branch): (u8, Branch),
    theme: Theme,
    look: Look,
    width: usize,
    height: usize,
) -> DraftLayout {
    let shape = Shape {
        check: Span::raw("○ "),
        theme,
        look,
        indent: SUBTASK_INDENT + LEVEL_INDENT * usize::from(depth),
        branch,
        outdented: true,
        bar: false,
        width,
        height,
    };
    build(input, Vec::new(), 0, &shape)
}

#[derive(Clone)]
/// How a draft is laid out: in what look, from which column the text starts, with the
/// selection bar or not, in how much room.
struct Shape {
    /// The mark before the title: an open task's, or the task's own when editing it.
    check: Span<'static>,
    theme: Theme,
    /// How the buttons are drawn.
    look: Look,
    /// The columns after the first that the text hangs from.
    indent: usize,
    /// Where the row sits in the tree of its parent's subtasks: its elbow before the check
    /// and the line down its other lines.
    branch: Branch,
    /// Whether the tree is a column left of the list's, as the detail draws it.
    outdented: bool,
    /// Whether the first column has the selection bar.
    bar: bool,
    width: usize,
    height: usize,
}

/// The lines of `input`, after `prompt` (which takes `start` columns), and its buttons.
fn build(input: &Input, prompt: Vec<Span<'static>>, start: usize, shape: &Shape) -> DraftLayout {
    let Shape {
        check,
        theme,
        look,
        indent,
        branch,
        outdented,
        bar,
        width,
        height,
    } = shape.clone();
    // The buttons take the rows they need, up to a few, and the text the rest. If the dates
    // do not all fit, there are none.
    let room = height.saturating_sub(1).min(CHIP_ROWS_MAX);
    let wide = width.saturating_sub(indent + 1);
    let placed: Vec<Vec<Placed>> = chip_rows(&Chip::dates(), wide, room)
        .map(|mut dates| {
            let spare = room - dates.len();
            let toggles = label_rows(input, wide, spare);
            if toggles.is_empty() {
                more_after_dates(input, &mut dates, wide, spare);
            }
            dates.into_iter().chain(toggles).collect()
        })
        .unwrap_or_default();
    let shown = input.field.lines(
        prompt,
        start,
        width.saturating_sub(indent + 1).max(1),
        height.saturating_sub(placed.len()).max(1),
        theme,
    );

    // Each line gets what a task row has before its title: the indent and the check on the
    // first, the room of them on the others.
    let first = shown.drawn.first;
    let dim = theme.dim();
    let mut lead = branch.lead(dim);
    // The column of the bar is the line's own.
    let mut hang = lines_from(1, indent + 1 + usize::from(outdented), branch, dim);
    if outdented {
        if let Some(spans) = &mut lead {
            outdent(spans);
        }
        outdent(&mut hang);
    }
    let lead = lead.unwrap_or_else(|| vec![Span::raw(" ".repeat(indent - 2))]);
    let mut lines: Vec<Line<'static>> = (shown.lines.into_iter().enumerate())
        .map(|(n, mut line)| {
            let before = if first + n == 0 {
                let mut spans = lead.clone();
                spans.push(check.clone());
                spans
            } else {
                hang.clone()
            };
            line.spans.splice(1..1, before);
            line
        })
        .collect();
    let text_rows = lines.len();
    let mut chips = Vec::new();
    for row in placed {
        let at = to_u16(lines.len());
        lines.push(chip_line(
            (theme, look),
            input,
            row,
            (at, indent),
            &mut chips,
        ));
    }
    let cursor = input.chip_focus().is_none().then_some((
        usize::from(shown.cursor.0) + indent,
        usize::from(shown.cursor.1),
    ));
    let text = Text::from(lines);
    DraftLayout {
        height: text.lines.len(),
        text: if bar {
            with_selection_bar(text, theme)
        } else {
            text
        },
        text_rows,
        cursor,
        drawn: shown.drawn,
        chips,
        indent,
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::super::row_layout::testing::{Tasks, task};
    use super::*;
    use crate::tui::app::{AddDraft, Input, InputKind};

    /// The draft of a task typed as `text`, laid out `width` columns wide in `height` lines.
    fn laid(text: &str, width: usize, height: usize) -> (DraftLayout, Vec<String>) {
        let tasks = Tasks::default();
        let rows = ListRows::new(tasks.context(false), width);
        let kind = InputKind::Add {
            project: None,
            parent: None,
            due_today: false,
            place: crate::tui::app::AddPlace::List,
            draft: AddDraft::default(),
        };
        let input = Input::new(kind, text);
        let draft = DraftRow {
            slot: 0,
            depth: 0,
            input: &input,
            project: Some(Cow::Borrowed("nudo")),
            editing: None,
        };
        let layout = layout(&draft, &rows, (Branch::NONE, height));
        let lines = layout.text.lines.iter().map(ToString::to_string).collect();
        (layout, lines)
    }

    /// Like [`laid`], with ids visible, for a new task or an edit of `editing`.
    fn laid_with_ids(text: &str, editing: bool) -> (DraftLayout, Vec<String>) {
        let tasks = Tasks {
            tasks: vec![task(0xabc, "saved", None)],
            highlighted: Vec::new(),
        };
        let rows = ListRows::new(
            RowContext {
                ids: true,
                stage_pills: true,
                ..tasks.context(false)
            },
            40,
        );
        let kind = InputKind::Add {
            project: None,
            parent: None,
            due_today: false,
            place: crate::tui::app::AddPlace::List,
            draft: AddDraft::default(),
        };
        let input = Input::new(kind, text);
        let draft = DraftRow {
            slot: 0,
            depth: 0,
            input: &input,
            project: None,
            editing: editing.then(|| tasks.tasks[0].id),
        };
        let layout = layout(&draft, &rows, (Branch::NONE, 6));
        let lines = layout.text.lines.iter().map(ToString::to_string).collect();
        (layout, lines)
    }

    #[test]
    fn a_new_task_with_ids_starts_its_text_right_after_the_check() {
        let (layout, lines) = laid_with_ids("text", false);
        assert_eq!(lines[0], "▌ ○ text");
        assert_eq!(layout.cursor, Some((8, 0)));
        assert_eq!(layout.drawn.prompt_width, 0);
    }

    #[test]
    fn an_edit_with_ids_keeps_showing_the_id_of_its_task() {
        let (layout, lines) = laid_with_ids("text", true);
        let id = tasks_short_id();
        assert_eq!(lines[0], format!("▌ ○ [{id}] text"));
        assert_eq!(layout.drawn.prompt_width, 9);
    }

    fn tasks_short_id() -> String {
        task(0xabc, "saved", None).short_id()
    }

    #[test]
    fn a_long_draft_wraps_under_its_title_and_keeps_its_chips() {
        let (layout, lines) = laid("configure access to the api of the server", 24, 12);
        assert_eq!(
            lines,
            [
                "▌ ○ configure access to ",
                "▌   the api of the ",
                "▌   server",
                "▌    @today ",
                "▌    @tomorrow   @+2d ",
                "▌    @monday ",
            ]
        );
        assert_eq!(layout.height, 6);
        assert_eq!(layout.text_rows, 3);
        // The cursor is after the last word, and the buttons start under the title.
        assert_eq!(layout.cursor, Some((10, 2)));
        assert_eq!(layout.chips[0].0.x, 4);
    }

    #[test]
    fn a_low_list_keeps_one_text_row() {
        let (layout, lines) = laid("configure access to the api of the server", 60, 2);
        // One row for the buttons and one for the text, which scrolls to the cursor.
        assert_eq!(layout.height, 2, "{lines:?}");
        assert_eq!(layout.text_rows, 1);
        assert_eq!(layout.chips.len(), 4);
        assert_eq!(layout.cursor, Some((4 + 41, 0)));
        // With room for nothing else, the text is all there is.
        let (layout, _) = laid("x", 60, 1);
        assert_eq!((layout.height, layout.text_rows), (1, 1));
        assert_eq!(layout.chips.len(), 0);
    }

    #[test]
    fn no_chips_when_the_dates_do_not_fit() {
        // A row too narrow for the buttons, though the list is tall.
        let (layout, _) = laid("x", 8, 12);
        assert_eq!(layout.chips.len(), 0);
        assert_eq!(layout.height, 1);
        // A list too low for all the dates: none of them.
        let (layout, _) = laid("x", 24, 3);
        assert_eq!(layout.chips.len(), 0, "{:?}", layout.chips);
        assert_eq!(layout.height, 1);
    }
}
