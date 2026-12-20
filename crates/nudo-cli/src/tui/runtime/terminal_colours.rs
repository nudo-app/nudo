//! Asking the terminal for its colours and the environment for how many it shows: the
//! outside world the theme itself does not touch (ADR 0141).

use crate::terminal_colours::{self as shared, truecolor};
use crate::tui::shared::theme::{TerminalAnswer, Theme};

/// Asks the terminal for its colors, and the environment for how many it shows, with
/// what it answered; a dark terminal when it did not tell.
pub(in crate::tui) fn detect_terminal() -> (Theme, TerminalAnswer) {
    let answer = ask_terminal();
    let theme = match answer {
        TerminalAnswer::Colours(theme) => theme,
        TerminalAnswer::Silent | TerminalAnswer::Late | TerminalAnswer::Garbled => {
            Theme::new(false, truecolor())
        }
    };
    (theme, answer)
}

/// What the terminal answers when asked for its colours.
pub(in crate::tui) fn ask_terminal() -> TerminalAnswer {
    match shared::ask_terminal() {
        shared::Answer::Colours { light, background } => {
            TerminalAnswer::Colours(Theme::new(light, truecolor()).with_background(background))
        }
        shared::Answer::Silent => TerminalAnswer::Silent,
        shared::Answer::Late => TerminalAnswer::Late,
        shared::Answer::Garbled => TerminalAnswer::Garbled,
    }
}
