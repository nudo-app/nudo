//! Asking the terminal for its colours and the environment for how many it shows. Shared by
//! the TUI, which draws with what the terminal answers (ADR 0141), and by the CLI, which
//! only needs to know whether the background is light or dark ([`crate::output::Style`]).

use std::time::Duration;

/// What the terminal answers when asked for its colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    /// Its mode and its real background.
    Colours {
        light: bool,
        background: (u8, u8, u8),
    },
    /// That it cannot tell: asking again would only make a program wait.
    Silent,
    /// Nothing in time, which a slow link also does.
    Late,
    /// Something else came first, such as a key pressed just then.
    Garbled,
}

/// What the terminal answers when asked for its colours, waiting at most 300 ms.
pub(crate) fn ask_terminal() -> Answer {
    let mut options = terminal_colorsaurus::QueryOptions::default();
    // Terminals that cannot answer are told apart at once; this only bounds a slow link.
    options.timeout = Duration::from_millis(300);
    answer_of(terminal_colorsaurus::color_palette(options))
}

/// What the terminal's answer to the question for its colours says: a timeout
/// is [`Answer::Late`], not silence, because the answer may only be slow (and
/// `UnsupportedTerminal` already tells the terminals that cannot answer, as the `DA1` that
/// comes after the question answers at once).
fn answer_of(
    result: Result<terminal_colorsaurus::ColorPalette, terminal_colorsaurus::Error>,
) -> Answer {
    use terminal_colorsaurus::Error;
    match result {
        Ok(palette) => Answer::Colours {
            light: palette.theme_mode() == terminal_colorsaurus::ThemeMode::Light,
            background: palette.background.scale_to_8bit(),
        },
        Err(Error::Timeout(_)) => Answer::Late,
        Err(Error::Parse(_)) => Answer::Garbled,
        Err(_) => Answer::Silent,
    }
}

/// Whether the environment says the terminal shows 24-bit colour.
pub(crate) fn truecolor() -> bool {
    std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timeout_is_a_late_answer_and_a_broken_terminal_is_silent() {
        use terminal_colorsaurus::Error;
        let answer = |error| answer_of(Err(error));
        assert_eq!(
            answer(Error::Timeout(Duration::from_millis(300))),
            Answer::Late
        );
        assert_eq!(answer(Error::Parse(b"x".to_vec())), Answer::Garbled);
        let io = std::io::Error::other("broken pipe");
        assert_eq!(answer(Error::Io(io)), Answer::Silent);
    }
}
