//! The bottom rows: the open input or question, a message, or the key hints.

use std::borrow::Cow;

use nudo_core::model::Rgb;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use super::hints::{footer_hints, hints, text_hints};
use super::pills::Pill;
use crate::tui::app::{AddDraft, Chip, HintContext, Input, InputKind, Modal, Status};
use crate::tui::components::text_input::InputDrawn;
use crate::tui::shared::pill;
use crate::tui::shared::text::{margined, to_u16, truncate, wrap};
use crate::tui::shared::theme::Theme;

/// Tallest the footer gets, however long its text; it also stays within a third of
/// the screen, so that the list keeps most of it.
const FOOTER_MAX_ROWS: usize = 5;
/// Columns left for typing below which an input prompt is shortened.
const INPUT_MIN_WIDTH: usize = 20;
/// Columns the project's name may take in the pill of the add input.
const INPUT_PILL_MAX: usize = 20;

/// What the footer shows.
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent display flags, not a state machine"
)]
pub(in crate::tui) struct FooterProps<'a> {
    /// What is open: an input or a question takes the footer.
    pub modal: &'a Modal,
    pub status: Option<&'a Status>,
    /// A write is taking long enough to say so.
    pub slow_write: bool,
    /// The first load is over; until then the keys do nothing, so no hint shows.
    pub ready: bool,
    pub hints: HintContext,
    /// The keys of the dashboard, in place of those of the panels, while it is open.
    pub dashboard_hints: Option<Vec<(&'static str, String)>>,
    /// Show the main view's keys when nothing else takes the footer (`tui.key_hints`).
    pub key_hints: bool,
    /// The project a new task goes to, while the add input is open.
    pub add_target: Option<Cow<'a, str>>,
    pub theme: Theme,
    pub icons: bool,
}

/// The footer, laid out for its width and the rows it may take.
pub(in crate::tui) struct Footer {
    lines: Vec<Line<'static>>,
    /// Text cursor as (column, row) within the footer.
    cursor: Option<(u16, u16)>,
    /// How it laid out the input it shows, if it shows one.
    input: Option<InputDrawn>,
    /// The buttons below the new-task input, if it has room for them, with their place
    /// within the footer.
    chips: Vec<(Rect, Chip)>,
}

/// Rows the footer may take on a screen `height` rows tall.
pub(super) fn max_rows(height: u16) -> usize {
    (height as usize / 3).clamp(1, FOOTER_MAX_ROWS)
}

impl Footer {
    pub(in crate::tui) fn new(props: &FooterProps, width: u16, max_rows: usize) -> Self {
        // Every row starts with this margin.
        let text_width = (width as usize).saturating_sub(1);
        let plain = |lines| Self {
            lines,
            cursor: None,
            input: None,
            chips: Vec::new(),
        };
        match props.modal {
            // The popup of labels is drawn over the panels; the input stays in the footer.
            // The search is typed in the header.
            Modal::Input(input) | Modal::AddLabels { input, .. }
                if input.kind != InputKind::Search =>
            {
                match props.status {
                    // A failed save leaves the input open: the error goes above it.
                    Some(Status {
                        text, error: true, ..
                    }) if max_rows > 1 => below(
                        status_lines(text, text_width, 1, props.theme.danger()),
                        input_footer(props, input, text_width, max_rows - 1),
                    ),
                    // A slow save leaves it open too: say why the next `enter` waits. No other
                    // message shows here, so none can stand in for this one.
                    _ if props.slow_write && max_rows > 1 => below(
                        status_lines(&fl!("tui-saving"), text_width, 1, props.theme.warning()),
                        input_footer(props, input, text_width, max_rows - 1),
                    ),
                    _ => input_footer(props, input, text_width, max_rows),
                }
            }
            Modal::Confirm(confirm) => plain(confirm.lines(text_width, max_rows, props.theme)),
            _ => plain(match props.status {
                Some(Status { text, error, .. }) => {
                    let color = if *error {
                        props.theme.danger()
                    } else {
                        props.theme.success()
                    };
                    status_lines(text, text_width, max_rows, color)
                }
                // The keys do nothing yet.
                None if !props.ready => Vec::new(),
                None if props.slow_write => status_lines(
                    &fl!("tui-saving"),
                    text_width,
                    max_rows,
                    props.theme.warning(),
                ),
                // The search typed in the header takes every key but these.
                None if matches!(props.modal, Modal::Input(i) if i.kind == InputKind::Search) => {
                    text_hints(width, max_rows, &fl!("tui-search-hint"), props.theme)
                }
                None => match &props.dashboard_hints {
                    // `?` does nothing in the dashboard yet, so no `? help` there.
                    Some(keys) => hints(width, max_rows, keys.clone(), false, props.theme),
                    // The main view's keys are switched off: the footer takes no row.
                    None if !props.key_hints => Vec::new(),
                    None => hints(
                        width,
                        max_rows,
                        footer_hints(props.hints),
                        true,
                        props.theme,
                    ),
                },
            }),
        }
    }

    /// Rows it takes.
    pub(in crate::tui) fn height(&self) -> u16 {
        to_u16(self.lines.len())
    }

    /// Where the text cursor goes, as (column, row) within the footer, if it shows one.
    pub(in crate::tui) fn cursor(&self) -> Option<(u16, u16)> {
        self.cursor
    }

    /// How it laid out the input it shows, if it shows one.
    pub(in crate::tui) fn input(&self) -> Option<InputDrawn> {
        self.input
    }

    /// Where the buttons below the new-task input are on screen once the footer is drawn in
    /// `area`, in the order of the row.
    pub(in crate::tui) fn chips(&self, area: Rect) -> Vec<(Rect, Chip)> {
        self.chips
            .iter()
            .map(|(rect, chip)| {
                let at = Rect::new(area.x + rect.x, area.y + rect.y, rect.width, rect.height);
                (at.intersection(area), chip.clone())
            })
            .collect()
    }
}

impl Widget for Footer {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(self.lines).render(area, buf);
    }
}

/// An input with `lines` above it, laid out in the rows they leave it.
fn below(mut lines: Vec<Line<'static>>, mut footer: Footer) -> Footer {
    let rows = lines.len();
    lines.append(&mut footer.lines);
    Footer {
        lines,
        cursor: footer
            .cursor
            .map(|(column, row)| (column, row + to_u16(rows))),
        input: footer.input,
        chips: (footer.chips.into_iter())
            .map(|(rect, chip)| {
                (
                    Rect::new(rect.x, rect.y + to_u16(rows), rect.width, 1),
                    chip,
                )
            })
            .collect(),
    }
}

/// The message, wrapped, ending in `…` if it does not fit in `max_rows`.
fn status_lines(text: &str, width: usize, max_rows: usize, color: Color) -> Vec<Line<'static>> {
    let mut rows = wrap(text, width);
    if rows.len() > max_rows {
        rows.truncate(max_rows);
        let last = rows.last_mut().expect("at least one row");
        if last.width() >= width {
            last.pop();
        }
        last.push('…');
    }
    let style = Style::new().fg(color);
    margined(
        rows.into_iter()
            .map(|row| vec![Span::styled(row, style)])
            .collect(),
    )
}

/// The prompt and the text, wrapped. Past `max_rows` it shows the rows around the
/// cursor, with `…` in the margin next to hidden ones.
fn input_footer(props: &FooterProps, input: &Input, width: usize, max_rows: usize) -> Footer {
    if !matches!(input.kind, InputKind::Add { .. }) {
        return text_footer(props, input, input.prompt(), width, max_rows);
    }
    // The rows of buttons take the rows the text leaves; if the dates do not all fit, there
    // are none, and the explanation does not offer them. It names the labels only when some
    // toggle is drawn.
    let with_labels = input
        .draft()
        .is_some_and(|d| d.labels.iter().flatten().next().is_some());
    let shown = |with| add_footer(props, input, width, max_rows, with);
    if with_labels && let Some((footer, true)) = shown(true) {
        return footer;
    }
    shown(false).map_or_else(
        || text_footer(props, input, input.prompt(), width, max_rows),
        |(footer, _)| footer,
    )
}

/// The new-task input with its rows of buttons, and whether a toggle of a label is among
/// them; `None` if the dates do not fit. `labels` is for the explanation to name them.
fn add_footer(
    props: &FooterProps,
    input: &Input,
    width: usize,
    max_rows: usize,
    labels: bool,
) -> Option<(Footer, bool)> {
    let mut footer = text_footer(props, input, input.prompt_with_row(labels), width, max_rows);
    let room = max_rows.saturating_sub(footer.lines.len());
    let mut dates = chip_rows(&Chip::dates(), width, room)?;
    // The labels take the rows the dates leave, and those that do not fit are reached
    // with the button at the end of the last row.
    let toggles = label_rows(input, width, room - dates.len());
    if toggles.is_empty() {
        let spare = room - dates.len();
        more_after_dates(input, &mut dates, width, spare);
    }
    let drawn = !toggles.is_empty();
    let focus = input.chip_focus();
    for placed in dates.into_iter().chain(toggles) {
        let row = to_u16(footer.lines.len());
        let line = chip_line(props, input, placed, row, &mut footer.chips);
        footer.lines.push(line);
    }
    if focus.is_some() {
        footer.cursor = None;
    }
    Some((footer, drawn))
}

/// One placed button: its column, what it stands for and the text it shows.
type Placed = (usize, Chip, String);

/// The line of a row of buttons at `row`, adding each button's place to `chips`.
fn chip_line(
    props: &FooterProps,
    input: &Input,
    placed: Vec<Placed>,
    row: u16,
    chips: &mut Vec<(Rect, Chip)>,
) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    for (n, (column, chip, shown)) in placed.into_iter().enumerate() {
        if n > 0 {
            spans.push(Span::raw(" "));
        }
        let rect = Rect::new(to_u16(column), row, to_u16(shown.width()), 1);
        spans.push(Span::styled(shown, chip_style(props, input, &chip)));
        chips.push((rect, chip));
    }
    Line::from(spans)
}

/// How a button of the row looks: a pill, or the selection's colors while it has the focus.
/// A label's is in its color while it is checked, and only its text in that color otherwise.
fn chip_style(props: &FooterProps, input: &Input, chip: &Chip) -> Style {
    if input.chip_focus() == Some(chip) {
        return props.theme.selection();
    }
    match (chip, input.draft()) {
        (Chip::Label(name), Some(draft)) => {
            let color = (draft.labels.iter().flatten())
                .find(|(n, _)| n == name)
                .map_or(Rgb::new(0x80, 0x80, 0x80), |(_, color)| *color);
            let (bg, fg) = props.theme.label_pill(color);
            if draft.is_chosen(name) {
                Style::new().bg(bg).fg(fg)
            } else {
                Style::new().fg(bg)
            }
        }
        _ => {
            let (bg, fg) = props.theme.quiet_pill(true);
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
fn label_rows(input: &Input, width: usize, rows: usize) -> Vec<Vec<Placed>> {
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
fn more_after_dates(input: &Input, dates: &mut Vec<Vec<Placed>>, width: usize, spare: usize) {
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
fn chip_rows(chips: &[Chip], width: usize, rows: usize) -> Option<Vec<Vec<Placed>>> {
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

/// The prompt, with `name` and `hint`, and the text, wrapped.
fn text_footer(
    props: &FooterProps,
    input: &Input,
    (name, hint): (String, Option<String>),
    width: usize,
    max_rows: usize,
) -> Footer {
    // What follows the name: the counter of a title and the explanation, in parentheses.
    let counter = input
        .field
        .counted_chars()
        .zip(input.field.limit())
        .map(|(chars, limit)| format!("{chars}/{limit}"));
    let full = match (&counter, &hint) {
        (Some(counter), Some(hint)) => format!(" ({counter}, {hint}): "),
        (Some(counter), None) => format!(" ({counter}): "),
        (None, Some(hint)) => format!(" ({hint}): "),
        (None, None) => ": ".to_string(),
    };
    let short = match &counter {
        Some(counter) => format!(" ({counter}): "),
        None => ": ".to_string(),
    };
    // The project a new task goes to, as a pill after the name.
    let target = (props.add_target.as_deref()).map(|project| truncate(project, INPUT_PILL_MAX));
    let pill_width = target.as_deref().map_or(0, |t| 1 + pill::width(t));
    // When the prompt would leave little room to type, the explanation goes first, then
    // the pill; the counter always stays.
    let candidates = [(full, true), (short.clone(), true), (short, false)];
    let fits = |rest: &str, with_pill: bool| {
        let used = name.width() + rest.width() + if with_pill { pill_width } else { 0 };
        width.saturating_sub(used) >= INPUT_MIN_WIDTH
    };
    let (rest, with_pill) = candidates
        .iter()
        .find(|(rest, with_pill)| fits(rest, *with_pill))
        .unwrap_or(&candidates[2])
        .clone();
    let target = target.filter(|_| with_pill);
    let prompt_width = name.width() + rest.width() + target.as_deref().map_or(0, |_| pill_width);
    let prompt_color = if input.field.over_limit() {
        props.theme.danger()
    } else {
        props.theme.accent()
    };
    let prompt_style = Style::new().fg(prompt_color);
    let mut prompt = vec![Span::styled(name, prompt_style)];
    if let Some(target) = &target {
        let (bg, fg) = props.theme.quiet_pill(true);
        prompt.push(Span::raw(" "));
        // The target is the app's pill, never a label: a box even with icons.
        prompt.extend(Pill::auto(target.clone(), bg, fg).spans(props.icons));
    }
    prompt.push(Span::styled(rest, prompt_style));
    let shown = input
        .field
        .lines(prompt, prompt_width, width, max_rows, props.theme);
    Footer {
        lines: shown.lines,
        cursor: Some(shown.cursor),
        input: Some(shown.drawn),
        chips: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::tui::app::{Focus, Target};

    const IDLE: HintContext = HintContext {
        focus: Focus::List,
        target: Target::Task { completed: false },
        filtered: false,
        task_open: false,
        project_deletable: false,
        to_parent: false,
        beside: true,
        factory: false,
    };

    fn props<'a>(modal: &'a Modal, status: Option<&'a Status>) -> FooterProps<'a> {
        FooterProps {
            modal,
            status,
            slow_write: false,
            ready: true,
            hints: IDLE,
            dashboard_hints: None,
            key_hints: true,
            add_target: None,
            theme: Theme::default(),
            icons: false,
        }
    }

    fn rows(footer: Footer, width: u16) -> (Vec<String>, Buffer) {
        let height = footer.height();
        let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
        footer.render(buf.area, &mut buf);
        let rows = (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
            .collect();
        (rows, buf)
    }

    #[test]
    fn the_hints_end_with_the_help_on_the_right() {
        let footer = Footer::new(&props(&Modal::None, None), 100, 2);
        assert_eq!(footer.cursor(), None);
        let (rows, _) = rows(footer, 100);
        let last = rows.last().unwrap();
        assert!(last.ends_with(" ? help "), "{last:?}");
    }

    #[test]
    fn with_the_hints_off_the_footer_takes_no_row() {
        let props = FooterProps {
            key_hints: false,
            ..props(&Modal::None, None)
        };
        assert_eq!(Footer::new(&props, 100, 2).height(), 0);
    }

    #[test]
    fn with_the_hints_off_the_dashboard_keeps_its_keys() {
        let props = FooterProps {
            key_hints: false,
            dashboard_hints: Some(vec![("tab", "next".into())]),
            ..props(&Modal::None, None)
        };
        let (rows, _) = rows(Footer::new(&props, 100, 2), 100);
        assert!(rows.iter().any(|r| r.contains("next")), "{rows:?}");
    }

    #[test]
    fn with_the_hints_off_the_search_keeps_its_help() {
        let modal = Modal::Input(Input::new(InputKind::Search, ""));
        let props = FooterProps {
            key_hints: false,
            ..props(&modal, None)
        };
        assert!(Footer::new(&props, 100, 2).height() > 0);
    }

    #[test]
    fn with_the_hints_off_an_error_still_shows() {
        let status = Status {
            text: "the server is gone".into(),
            error: true,
            since: Instant::now(),
        };
        let props = FooterProps {
            key_hints: false,
            ..props(&Modal::None, Some(&status))
        };
        let (rows, _) = rows(Footer::new(&props, 100, 2), 100);
        assert!(rows[0].contains("the server is gone"), "{rows:?}");
    }

    #[test]
    fn nothing_shows_before_the_first_load() {
        let props = FooterProps {
            ready: false,
            ..props(&Modal::None, None)
        };
        assert_eq!(Footer::new(&props, 100, 2).height(), 0);
    }

    #[test]
    fn an_error_is_red_and_cut_to_the_rows_it_may_take() {
        let status = Status {
            text: "the server is gone and took the tasks with it".into(),
            error: true,
            since: Instant::now(),
        };
        let footer = Footer::new(&props(&Modal::None, Some(&status)), 20, 2);
        let (rows, buf) = rows(footer, 20);
        assert_eq!(rows, [" the server is gone ", " and took the tasks…"]);
        assert_eq!(buf[(1, 0)].fg, Theme::default().danger());
    }

    #[test]
    fn rows_stay_within_a_third_of_the_screen_and_five() {
        assert_eq!(max_rows(2), 1);
        assert_eq!(max_rows(9), 3);
        assert_eq!(max_rows(60), FOOTER_MAX_ROWS);
    }
}
