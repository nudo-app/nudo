//! The rows of buttons below the new-task input: the dates, then the project's labels,
//! placed in order on the rows the footer leaves them.

use nudo_core::model::Rgb;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::{AddDraft, Chip, Input};
use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;

/// One placed button: its column, what it stands for and the text it shows.
pub(super) type Placed = (usize, Chip, String);

/// The line of a row of buttons at `row`, adding each button's place to `chips`. The row
/// starts `indent` columns in: the buttons were placed as if it did not, in rows that much
/// narrower.
pub(super) fn chip_line(
    theme: Theme,
    input: &Input,
    placed: Vec<Placed>,
    (row, indent): (u16, usize),
    chips: &mut Vec<(Rect, Chip)>,
) -> Line<'static> {
    let mut spans = vec![Span::raw(" ".repeat(1 + indent))];
    for (n, (column, chip, shown)) in placed.into_iter().enumerate() {
        if n > 0 {
            spans.push(Span::raw(" "));
        }
        let rect = Rect::new(to_u16(column + indent), row, to_u16(shown.width()), 1);
        spans.push(Span::styled(shown, chip_style(theme, input, &chip)));
        chips.push((rect, chip));
    }
    Line::from(spans)
}

/// How a button of the row looks: a pill, or the selection's colors while it has the focus.
/// A label's is in its color while it is checked, and only its text in that color otherwise.
fn chip_style(theme: Theme, input: &Input, chip: &Chip) -> Style {
    if input.chip_focus() == Some(chip) {
        return theme.selection();
    }
    match (chip, input.draft()) {
        (Chip::Label(name), Some(draft)) => {
            let color = (draft.labels.iter().flatten())
                .find(|(n, _)| n == name)
                .map_or(Rgb::new(0x80, 0x80, 0x80), |(_, color)| *color);
            let (bg, fg) = theme.label_pill(color);
            if draft.is_chosen(name) {
                Style::new().bg(bg).fg(fg)
            } else {
                Style::new().fg(bg)
            }
        }
        _ => {
            let (bg, fg) = theme.quiet_pill(true);
            Style::new().bg(bg).fg(fg)
        }
    }
}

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
/// opens the popup last. Checked or not, a toggle takes the same room: `✓` or `·` before
/// the name. The most used labels are shown until the room is full, and so are the pinned
/// ones, whatever their use; when they do not all fit, the last of the others (and then of
/// the pinned) give up their place. Empty without room for even one label with the button,
/// and before the labels arrive.
pub(super) fn label_rows(input: &Input, width: usize, rows: usize) -> Vec<Vec<Placed>> {
    let Some(draft) = input.draft().filter(|d| d.labels.is_some()) else {
        return Vec::new();
    };
    let all = offered(draft);
    let mut shown = all.clone();
    while !shown.is_empty() {
        let mut items: Vec<(Chip, String)> = (shown.iter())
            .map(|(name, _)| {
                let mark = if draft.is_chosen(name) { '✓' } else { '·' };
                (Chip::Label(name.clone()), format!(" {mark} {name} "))
            })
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
