//! Colors and styles of the TUI, the ones that depend on the terminal included.

use std::time::Duration;

use ratatui::style::{Color, Style};

pub const ACCENT: Color = Color::Cyan;
pub const DIM: Style = Style::new().fg(Color::DarkGray);

/// Steps the logo's glow lasts.
pub const GLOW_LEN: usize = 5;
/// Glow of the pen and of the cells it just drew, brightest first, from the 256-color
/// palette; past it they settle in the accent. Light backgrounds get deep blues.
const GLOW_DARK: [u8; GLOW_LEN] = [231, 195, 159, 123, 87];
const GLOW_LIGHT: [u8; GLOW_LEN] = [17, 19, 21, 27, 33];

/// What the terminal looks like and can show; dark with 256 colors by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Theme {
    /// The terminal has a light background, so the selection is drawn for it.
    light: bool,
    /// The terminal shows 24-bit color.
    truecolor: bool,
}

impl Theme {
    pub fn new(light: bool, truecolor: bool) -> Self {
        Theme { light, truecolor }
    }

    /// Asks the terminal for its background, and the environment for its colors.
    pub fn detect() -> Self {
        let truecolor = std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit");
        Theme::new(light_background(), truecolor)
    }

    /// Background of the selected row, a shade off the terminal's own. Terminals without
    /// 24-bit color (macOS Terminal) misread an RGB one, so they get the nearest of the
    /// 256-color palette.
    pub fn selection_bg(&self) -> Color {
        match (self.light, self.truecolor) {
            (false, true) => Color::Rgb(58, 64, 92),
            (false, false) => Color::Indexed(238),
            (true, true) => Color::Rgb(204, 212, 238),
            (true, false) => Color::Indexed(252),
        }
    }

    /// Title of the selected open task: fixed entries of the 256-color palette, so it
    /// looks the same in every terminal, lighter on dark backgrounds.
    pub fn selected_fg(&self) -> Color {
        if self.light {
            Color::Indexed(62)
        } else {
            Color::Indexed(105)
        }
    }

    /// Title of the selected completed task: still faded, but readable on the selection.
    pub fn selected_done_fg(&self) -> Color {
        if self.light {
            Color::Indexed(242)
        } else {
            Color::Indexed(248)
        }
    }

    pub fn glow(&self) -> [u8; GLOW_LEN] {
        if self.light { GLOW_LIGHT } else { GLOW_DARK }
    }

    /// Code in the notes, on a background a shade off the terminal's own.
    pub fn code_style(&self) -> Style {
        if self.light {
            Style::new().fg(Color::Indexed(130)).bg(Color::Indexed(254))
        } else {
            Style::new().fg(Color::Indexed(216)).bg(Color::Indexed(236))
        }
    }
}

/// Asks the terminal for its background color; dark when it does not answer.
fn light_background() -> bool {
    let mut options = terminal_colorsaurus::QueryOptions::default();
    // Terminals that cannot answer are told apart at once; this only bounds a slow link.
    options.timeout = Duration::from_millis(300);
    matches!(
        terminal_colorsaurus::theme_mode(options),
        Ok(terminal_colorsaurus::ThemeMode::Light)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_selection_follows_the_background_and_the_colors_available() {
        for (light, truecolor, bg) in [
            (false, true, Color::Rgb(58, 64, 92)),
            (false, false, Color::Indexed(238)),
            (true, true, Color::Rgb(204, 212, 238)),
            (true, false, Color::Indexed(252)),
        ] {
            assert_eq!(Theme::new(light, truecolor).selection_bg(), bg);
        }
    }

    #[test]
    fn light_and_dark_backgrounds_get_their_own_colors() {
        let (dark, light) = (Theme::new(false, false), Theme::new(true, false));
        assert_ne!(dark.selected_fg(), light.selected_fg());
        assert_ne!(dark.selected_done_fg(), light.selected_done_fg());
        assert_ne!(dark.glow(), light.glow());
        assert_ne!(dark.code_style(), light.code_style());
    }
}
