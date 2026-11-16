//! The bottom rows: the open input or question, a message, or the key hints.

use std::borrow::Cow;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use super::hints::hints;
use crate::tui::app::{Chip, HintContext, Input, InputKind, Modal, Status};
use crate::tui::components::text_input::InputDrawn;
use crate::tui::shared::pill;
use crate::tui::shared::text::{margined, to_u16, truncate, wrap};
use crate::tui::shared::theme::{ACCENT, Theme};

/// Tallest the footer gets, however long its text; it also stays within a third of
/// the screen, so that the list keeps most of it.
const FOOTER_MAX_ROWS: usize = 5;
/// Columns left for typing below which an input prompt is shortened.
const INPUT_MIN_WIDTH: usize = 20;
/// Columns the project's name may take in the pill of the add input.
const INPUT_PILL_MAX: usize = 20;

/// What the footer shows.
pub(in crate::tui) struct FooterProps<'a> {
    /// What is open: an input or a question takes the footer.
    pub modal: &'a Modal,
    pub status: Option<&'a Status>,
    /// A write is taking long enough to say so.
    pub slow_write: bool,
    /// The first load is over; until then the keys do nothing, so no hint shows.
    pub ready: bool,
    pub hints: HintContext,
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
            Modal::Input(input) => match props.status {
                // A failed save leaves the input open: the error goes above it.
                Some(Status {
                    text, error: true, ..
                }) if max_rows > 1 => below(
                    status_lines(text, text_width, 1, Color::Red),
                    input_footer(props, input, text_width, max_rows - 1),
                ),
                // A slow save leaves it open too: say why the next `enter` waits. No other
                // message shows here, so none can stand in for this one.
                _ if props.slow_write && max_rows > 1 => below(
                    status_lines(&fl!("tui-saving"), text_width, 1, Color::Yellow),
                    input_footer(props, input, text_width, max_rows - 1),
                ),
                _ => input_footer(props, input, text_width, max_rows),
            },
            Modal::Confirm(confirm) => plain(confirm.lines(text_width, max_rows)),
            _ => plain(match props.status {
                Some(Status { text, error, .. }) => {
                    let color = if *error { Color::Red } else { Color::Green };
                    status_lines(text, text_width, max_rows, color)
                }
                // The keys do nothing yet.
                None if !props.ready => Vec::new(),
                None if props.slow_write => {
                    status_lines(&fl!("tui-saving"), text_width, max_rows, Color::Yellow)
                }
                None => hints(width, max_rows, props.hints),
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
    // The row of buttons takes the rows the text leaves; if they do not all fit, there is
    // no row, and the explanation does not offer it.
    let mut footer = text_footer(props, input, input.prompt_with_row(), width, max_rows);
    let room = max_rows.saturating_sub(footer.lines.len());
    match chip_rows(&Chip::dates(), width, room) {
        Some(rows) => {
            let focus = input.chip_focus();
            let row = to_u16(footer.lines.len());
            for (i, placed) in rows.into_iter().enumerate() {
                let mut spans = vec![Span::raw(" ")];
                for (n, (column, chip)) in placed.into_iter().enumerate() {
                    if n > 0 {
                        spans.push(Span::raw(" "));
                    }
                    let label = format!(" {} ", chip.label());
                    let rect = Rect::new(to_u16(column), row + to_u16(i), to_u16(label.width()), 1);
                    spans.push(Span::styled(label, chip_style(props, focus == Some(&chip))));
                    footer.chips.push((rect, chip));
                }
                footer.lines.push(Line::from(spans));
            }
            if focus.is_some() {
                footer.cursor = None;
            }
            footer
        }
        None => text_footer(props, input, input.prompt(), width, max_rows),
    }
}

/// How a button of the row looks: a pill, or the selection's colors while it has the focus.
fn chip_style(props: &FooterProps, focused: bool) -> Style {
    if focused {
        return props.theme.selection();
    }
    let (bg, fg) = props.theme.quiet_pill(true);
    Style::new().bg(bg).fg(fg)
}

/// Places the buttons with their `labels` in rows `width` columns wide (after the margin),
/// a space apart, as (column, button) per row. `None` if they take more than `rows` rows.
fn chip_rows(chips: &[Chip], width: usize, rows: usize) -> Option<Vec<Vec<(usize, Chip)>>> {
    let mut placed: Vec<Vec<(usize, Chip)>> = Vec::new();
    let mut column = 1;
    for chip in chips {
        let size = chip.label().width() + 2;
        if size + 1 > width {
            return None;
        }
        let wraps = column + size > width;
        if placed.is_empty() || wraps {
            placed.push(Vec::new());
            column = 1;
        }
        placed.last_mut()?.push((column, chip.clone()));
        column += size + 1;
    }
    (placed.len() <= rows).then_some(placed)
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
        Color::Red
    } else {
        ACCENT
    };
    let prompt_style = Style::new().fg(prompt_color);
    let mut prompt = vec![Span::styled(name, prompt_style)];
    if let Some(target) = &target {
        let (bg, fg) = props.theme.quiet_pill(true);
        prompt.push(Span::raw(" "));
        prompt.extend(pill::pill(target, bg, fg, props.icons));
    }
    prompt.push(Span::styled(rest, prompt_style));
    let shown = input.field.lines(prompt, prompt_width, width, max_rows);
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
    };

    fn props<'a>(modal: &'a Modal, status: Option<&'a Status>) -> FooterProps<'a> {
        FooterProps {
            modal,
            status,
            slow_write: false,
            ready: true,
            hints: IDLE,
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
        assert_eq!(buf[(1, 0)].fg, Color::Red);
    }

    #[test]
    fn rows_stay_within_a_third_of_the_screen_and_five() {
        assert_eq!(max_rows(2), 1);
        assert_eq!(max_rows(9), 3);
        assert_eq!(max_rows(60), FOOTER_MAX_ROWS);
    }
}
