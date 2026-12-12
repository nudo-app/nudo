//! The bottom rows: the open input or question, a message, or the key hints.

use std::borrow::Cow;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use super::footer_chips::{chip_line, chip_rows, label_rows, more_after_dates};
use super::hints::{footer_hints, hints, text_hints};
use super::pills::Pill;
use crate::tui::app::{Chip, HintContext, Input, InputKind, Modal, Status};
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
    /// The rows of the input's text, as (first, count) within the footer.
    input_rows: Option<(u16, u16)>,
    /// The buttons below the new-task input, if it has room for them, with their place
    /// within the footer.
    chips: Vec<(Rect, Chip)>,
    /// It holds the keys of the draft of a new task, which say what the list drew with it
    /// (see [`Footer::draft_keys`]).
    keys: bool,
}

/// Rows the footer may take on a screen `height` rows tall.
pub(super) fn max_rows(height: u16) -> usize {
    (height as usize / 3).clamp(1, FOOTER_MAX_ROWS)
}

impl Footer {
    pub(in crate::tui) fn new(props: &FooterProps, width: u16, max_rows: usize) -> Self {
        // Every row starts with a one-column margin. A message leaves as much free at its
        // end; an input takes it, as its cursor may stand past the last character.
        let text_width = (width as usize).saturating_sub(2);
        let input_width = (width as usize).saturating_sub(1);
        let plain = |lines| Self {
            lines,
            cursor: None,
            input: None,
            input_rows: None,
            chips: Vec::new(),
            keys: false,
        };
        match props.modal {
            // The draft of a new task is typed in the list: the footer has its keys.
            Modal::Input(input) | Modal::AddLabels { input, .. } if input.is_draft() => {
                match draft_message(props, text_width, max_rows) {
                    Some(lines) => plain(lines),
                    None => Self {
                        keys: true,
                        ..plain(draft_keys(props.theme, input, &[]))
                    },
                }
            }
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
                        input_footer(props, input, input_width, max_rows - 1),
                    ),
                    // A slow save leaves it open too: say why the next `enter` waits. No other
                    // message shows here, so none can stand in for this one.
                    _ if props.slow_write && max_rows > 1 => below(
                        status_lines(&fl!("tui-saving"), text_width, 1, props.theme.warning()),
                        input_footer(props, input, input_width, max_rows - 1),
                    ),
                    _ => input_footer(props, input, input_width, max_rows),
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
                // The search typed in the header or the sidebar takes every key but these.
                None if props.modal.typed_in_place() => {
                    text_hints(width, max_rows, &props.modal.typed_hint(), props.theme)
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

    /// Words the keys of the draft of a new task for the `chips` the list drew with it,
    /// which the footer cannot know until the list is drawn. The row it takes stays.
    pub(in crate::tui) fn draft_keys(&mut self, props: &FooterProps, chips: &[(Rect, Chip)]) {
        if let (true, Modal::Input(input) | Modal::AddLabels { input, .. }) =
            (self.keys, props.modal)
        {
            self.lines = draft_keys(props.theme, input, chips);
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

    /// Where the rows of the input's text are on screen once the footer is drawn in `area`.
    pub(in crate::tui) fn input_area(&self, area: Rect) -> Option<Rect> {
        let (first, count) = self.input_rows?;
        Some(Rect::new(area.x, area.y + first, area.width, count).intersection(area))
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
        input_rows: (footer.input_rows).map(|(first, count)| (first + to_u16(rows), count)),
        keys: false,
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

/// The error or the wait of a save, which the footer says over the draft of a new task
/// instead of its keys. They are short, so that the list keeps the room for the draft.
fn draft_message(props: &FooterProps, width: usize, max_rows: usize) -> Option<Vec<Line<'static>>> {
    let theme = props.theme;
    match props.status {
        Some(Status {
            text, error: true, ..
        }) => Some(status_lines(text, width, max_rows.min(2), theme.danger())),
        _ if props.slow_write => Some(status_lines(&fl!("tui-saving"), width, 1, theme.warning())),
        _ => None,
    }
}

/// The keys of the draft of a new task and the characters left of its title, for the
/// `chips` the list drew with it: the explanation names the dates and the labels only when
/// their buttons are drawn.
fn draft_keys(theme: Theme, input: &Input, chips: &[(Rect, Chip)]) -> Vec<Line<'static>> {
    let drawn = |is: fn(&Chip) -> bool| chips.iter().any(|(_, chip)| is(chip));
    let (dates, labels) = (
        drawn(|chip| matches!(chip, Chip::Today)),
        drawn(|chip| matches!(chip, Chip::Label(_))),
    );
    // The counter first, so that a narrow footer cuts the keys and not it.
    let mut spans = Vec::new();
    if let Some((chars, limit)) = input.field.counted_chars().zip(input.field.limit()) {
        let style = if input.field.over_limit() {
            Style::new().fg(theme.danger())
        } else {
            theme.dim()
        };
        spans.push(Span::styled(format!("{chars}/{limit}  "), style));
    }
    let hint = if dates {
        input.prompt_with_row(labels).1
    } else {
        input.prompt().1
    };
    spans.push(Span::styled(hint.unwrap_or_default(), theme.dim()));
    margined(vec![spans])
}

/// The footer's band: `footer_area` on the popup surface, with the row above `band_area`'s
/// text half of it (its lower half takes the band's color, so the band starts half a row above
/// the text) and the row below the other half.
pub(super) fn paint_band(buf: &mut Buffer, band_area: Rect, footer_area: Rect, theme: Theme) {
    let surface = theme.popup();
    buf.set_style(footer_area, Style::new().bg(surface));
    let style = Style::new().fg(surface);
    if band_area.height > 0 {
        for x in band_area.left()..band_area.right() {
            buf[(x, band_area.y)].set_symbol("▄").set_style(style);
        }
    }
    // Below the text goes the same: the upper half of the last row takes the band's color.
    if footer_area.bottom() < band_area.bottom() {
        for x in band_area.left()..band_area.right() {
            buf[(x, band_area.bottom() - 1)]
                .set_symbol("▀")
                .set_style(style);
        }
    }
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
        let line = chip_line(props.theme, input, placed, (row, 0), &mut footer.chips);
        footer.lines.push(line);
    }
    if focus.is_some() {
        footer.cursor = None;
    }
    Some((footer, drawn))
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
    let rows = to_u16(shown.lines.len());
    Footer {
        lines: shown.lines,
        cursor: Some(shown.cursor),
        input: Some(shown.drawn),
        input_rows: Some((0, rows)),
        chips: Vec::new(),
        keys: false,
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
        factory: false,
        comment: false,
        reorderable: false,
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
    fn the_hints_end_with_the_help_right_after_them() {
        let footer = Footer::new(&props(&Modal::None, None), 100, 2);
        assert_eq!(footer.cursor(), None);
        let (rows, _) = rows(footer, 100);
        let last = rows.last().unwrap().trim_end();
        assert!(last.ends_with("del delete  ? help"), "{last:?}");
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
        // The last column stays free.
        assert_eq!(rows, [" the server is gone ", " and took the task… "]);
        assert_eq!(buf[(1, 0)].fg, Theme::default().danger());
    }

    #[test]
    fn rows_stay_within_a_third_of_the_screen_and_five() {
        assert_eq!(max_rows(2), 1);
        assert_eq!(max_rows(9), 3);
        assert_eq!(max_rows(60), FOOTER_MAX_ROWS);
    }
}
