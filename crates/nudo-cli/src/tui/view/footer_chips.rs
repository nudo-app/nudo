//! The rows of buttons below the new-task input: the dates, then the project's labels,
//! placed in order on the rows the footer leaves them.

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::pills::Pill;
use crate::tui::app::{AddDraft, Chip, Input};
use crate::tui::shared::anim::BlinkPhase;
use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;

/// One placed button: its column, what it stands for and the text it reserves room for.
pub(super) type Placed = (usize, Chip, String);

/// How the buttons are drawn: with round caps or boxes, and in which phase of the blink of
/// the one that has the focus.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub icons: bool,
    pub blink: BlinkPhase,
}

/// The line of a row of buttons at `row`, adding each button's place to `chips`. The row
/// starts `indent` columns in: the buttons were placed as if it did not, in rows that much
/// narrower. A label is placed with the room of its name checked, so one that is not
/// checked is narrower and checking it only moves the buttons after it.
pub(super) fn chip_line(
    (theme, look): (Theme, Look),
    input: &Input,
    placed: Vec<Placed>,
    (row, indent): (u16, usize),
    chips: &mut Vec<(Rect, Chip)>,
) -> Line<'static> {
    let mut spans = vec![Span::raw(" ".repeat(1 + indent))];
    let mut column = 1 + indent;
    for (n, (_, chip, shown)) in placed.into_iter().enumerate() {
        if n > 0 {
            spans.push(Span::raw(" "));
            column += 1;
        }
        let pill = chip_spans(theme, look, input, &chip, shown.trim());
        let width: usize = pill.iter().map(Span::width).sum();
        chips.push((Rect::new(to_u16(column), row, to_u16(width), 1), chip));
        spans.extend(pill);
        column += width;
    }
    Line::from(spans)
}

/// How a button of the row looks: a pill like a task's labels (a label's own color, or the
/// plain one when it has none; `✓` before its name once checked) or the quiet one of a
/// date. With the focus it is in the selection's colors, and in the blink's other phase in
/// its own, in bold and underlined, so that it is never lost.
fn chip_spans(
    theme: Theme,
    Look { icons, blink }: Look,
    input: &Input,
    chip: &Chip,
    text: &str,
) -> Vec<Span<'static>> {
    let pill = match (chip, input.draft()) {
        (Chip::Label(name), Some(draft)) => {
            let color = (draft.labels.iter().flatten()).find(|(n, _)| n == name);
            let (bg, fg) = color.map_or_else(
                || theme.plain_label_pill(),
                |(_, color)| theme.label_pill(*color),
            );
            let text = if draft.is_chosen(name) {
                format!("✓ {name}")
            } else {
                name.clone()
            };
            Pill::label(text, bg, fg)
        }
        _ => {
            let (bg, fg) = theme.quiet_pill(true);
            Pill::auto(text.to_string(), bg, fg)
        }
    };
    let mut spans = pill.spans(icons);
    if input.chip_focus() != Some(chip) {
        return spans;
    }
    for span in &mut spans {
        let body = span.style.bg.is_some();
        span.style = match (blink, body) {
            (BlinkPhase::Off, true) => span
                .style
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            (BlinkPhase::Off, false) => span.style,
            (_, true) => theme.selection(),
            (_, false) => Style::new().fg(theme.selection_bg()),
        };
    }
    spans
}

/// Most labels the row shows; the rest are behind the button that opens the popup.
const LABELS_MAX: usize = 5;

/// The labels the new-task input can offer, in the order of use: those of the project,
/// then the chosen or pinned names that it does not have (created in the popup, even if
/// unchecked since). Each comes with
/// whether it is pinned, that is, whether the row must show it.
fn offered(draft: &AddDraft) -> Vec<(String, bool)> {
    let mut all: Vec<(String, bool)> = (draft.labels.iter().flatten())
        .map(|(name, _)| (name.clone(), draft.pinned.contains(name)))
        .collect();
    for name in draft.chosen.iter().chain(&draft.pinned) {
        if !all.iter().any(|(n, _)| n == name) {
            all.push((name.clone(), true));
        }
    }
    all
}

/// The text of the button that opens the labels popup, with how many labels are missing.
fn more_text(missing: usize) -> String {
    format!(" {} ", fl!("tui-add-more", count = missing))
}

/// The toggles of the project's labels, placed in at most `rows` rows, the button that
/// opens the popup last. Checked or not, a toggle takes the room of its name checked. The
/// pinned labels are shown, whatever their use, and the most used fill [`LABELS_MAX`] in
/// all (with that many pinned, only those, none cut); when they do not all fit the room,
/// the last of the others (and then of the pinned) give up their place. Empty without room
/// for even one label with the button, and before the labels arrive.
pub(super) fn label_rows(input: &Input, width: usize, rows: usize) -> Vec<Vec<Placed>> {
    let Some(draft) = input.draft().filter(|d| d.labels.is_some()) else {
        return Vec::new();
    };
    let all = offered(draft);
    let mut room = LABELS_MAX.saturating_sub(all.iter().filter(|(_, pinned)| *pinned).count());
    let mut shown: Vec<(String, bool)> = Vec::new();
    for (name, pinned) in &all {
        if *pinned || room > 0 {
            room -= usize::from(!*pinned);
            shown.push((name.clone(), *pinned));
        }
    }
    while !shown.is_empty() {
        let mut items: Vec<(Chip, String)> = (shown.iter())
            .map(|(name, _)| (Chip::Label(name.clone()), format!(" ✓ {name} ")))
            .collect();
        items.push((Chip::More, more_text(all.len() - shown.len())));
        let (placed, fits) = place(items, width, rows);
        if fits {
            return placed;
        }
        let last = shown.iter().rposition(|(_, pinned)| !pinned);
        shown.remove(last.unwrap_or(shown.len() - 1));
    }
    Vec::new()
}

/// Puts the button that opens the popup at the end of the last row of dates when there is no
/// row of labels, or in a row of its own if it does not fit there and `spare` rows remain.
pub(super) fn more_after_dates(
    input: &Input,
    dates: &mut Vec<Vec<Placed>>,
    width: usize,
    spare: usize,
) {
    let Some(draft) = input.draft().filter(|d| d.labels.is_some()) else {
        return;
    };
    let shown = more_text(offered(draft).len());
    let size = shown.width();
    let end = dates
        .last()
        .and_then(|row| row.last().map(|(column, _, text)| column + text.width()));
    match end {
        Some(end) if end + 1 + size <= width => {
            if let Some(row) = dates.last_mut() {
                row.push((end + 1, Chip::More, shown));
            }
        }
        _ if spare > 0 && size < width => dates.push(vec![(1, Chip::More, shown)]),
        _ => {}
    }
}

/// Places the date buttons in rows `width` columns wide (after the margin), a space apart.
/// `None` if they take more than `rows` rows.
pub(super) fn chip_rows(chips: &[Chip], width: usize, rows: usize) -> Option<Vec<Vec<Placed>>> {
    let items = (chips.iter())
        .map(|chip| (chip.clone(), format!(" {} ", chip.label())))
        .collect();
    let (placed, all) = place(items, width, rows);
    all.then_some(placed)
}

/// Places buttons, each with the text it shows, in at most `rows` rows `width` columns wide
/// (after the margin), a space apart. Stops at the first that does not fit the rows, and
/// skips one wider than a row; says whether all were placed.
fn place(items: Vec<(Chip, String)>, width: usize, rows: usize) -> (Vec<Vec<Placed>>, bool) {
    let mut placed: Vec<Vec<Placed>> = Vec::new();
    let mut column = 1;
    let mut all = true;
    for (chip, shown) in items {
        let size = shown.width();
        if size + 1 > width {
            all = false;
            continue;
        }
        let wraps = column + size > width;
        if placed.is_empty() || wraps {
            if placed.len() == rows {
                return (placed, false);
            }
            placed.push(Vec::new());
            column = 1;
        }
        if let Some(row) = placed.last_mut() {
            row.push((column, chip, shown));
        }
        column += size + 1;
    }
    (placed, all)
}
