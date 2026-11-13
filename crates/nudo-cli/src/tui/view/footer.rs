//! The bottom rows: the open input or question, a message, or the key hints.

use std::borrow::Cow;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use super::hints::hints;
use crate::tui::app::{HintContext, Input, Modal, Status};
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
}

impl Widget for Footer {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(self.lines).render(area, buf);
    }
}

/// An input with `lines` above it, laid out in the rows they leave it.
fn below(mut lines: Vec<Line<'static>>, mut footer: Footer) -> Footer {
    lines.append(&mut footer.lines);
    Footer {
        lines,
        cursor: footer.cursor.map(|(column, row)| (column, row + 1)),
        input: footer.input,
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
    let (name, hint) = input.prompt();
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
