//! Asking the terminal for its colours and the environment for how many it shows: the
//! outside world the theme itself does not touch (ADR 0141).

use std::time::Duration;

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
    let mut options = terminal_colorsaurus::QueryOptions::default();
    // Terminals that cannot answer are told apart at once; this only bounds a slow link.
    options.timeout = Duration::from_millis(300);
    answer_of(terminal_colorsaurus::color_palette(options), truecolor())
}

/// What the terminal's answer to the question for its colours says (ADR 0110): a timeout
/// is [`TerminalAnswer::Late`], not silence, because the answer may only be slow (and
/// `UnsupportedTerminal` already tells the terminals that cannot answer, as the `DA1` that
/// comes after the question answers at once).
fn answer_of(
    result: Result<terminal_colorsaurus::ColorPalette, terminal_colorsaurus::Error>,
    truecolor: bool,
) -> TerminalAnswer {
    use terminal_colorsaurus::Error;
    match result {
        Ok(palette) => {
            let light = palette.theme_mode() == terminal_colorsaurus::ThemeMode::Light;
            let theme = Theme::new(light, truecolor);
            TerminalAnswer::Colours(theme.with_background(palette.background.scale_to_8bit()))
        }
        Err(Error::Timeout(_)) => TerminalAnswer::Late,
        Err(Error::Parse(_)) => TerminalAnswer::Garbled,
        Err(_) => TerminalAnswer::Silent,
    }
}

/// Whether the environment says the terminal shows 24-bit colour.
fn truecolor() -> bool {
    std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timeout_is_a_late_answer_and_a_broken_terminal_is_silent() {
        use terminal_colorsaurus::Error;
        let answer = |error| answer_of(Err(error), true);
        assert_eq!(
            answer(Error::Timeout(Duration::from_millis(300))),
            TerminalAnswer::Late
        );
        assert_eq!(answer(Error::Parse(b"x".to_vec())), TerminalAnswer::Garbled);
        let io = std::io::Error::other("broken pipe");
        assert_eq!(answer(Error::Io(io)), TerminalAnswer::Silent);
    }
}
