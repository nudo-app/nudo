//! Colors and styles of the TUI, the ones that depend on the terminal included.

use std::time::Duration;

use ratatui::style::{Color, Modifier, Style};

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

    /// Background of the selected row, barely off the terminal's own: the bar marks the
    /// row. Terminals without 24-bit color (macOS Terminal) misread an RGB one, so they
    /// get the nearest of the 256-color palette.
    pub fn selection_bg(&self) -> Color {
        match (self.light, self.truecolor) {
            (false, true) => Color::Rgb(42, 46, 54),
            (false, false) => Color::Indexed(236),
            (true, true) => Color::Rgb(236, 238, 242),
            (true, false) => Color::Indexed(255),
        }
    }

    /// Background and weight of a selected row.
    pub fn selection(&self) -> Style {
        Style::new()
            .bg(self.selection_bg())
            .add_modifier(Modifier::BOLD)
    }

    /// Background of a row whose task just changed elsewhere: a tint that stands out from
    /// the terminal's own and from the selection's. The selected row keeps the latter.
    pub fn highlight(&self) -> Style {
        Style::new().bg(match (self.light, self.truecolor) {
            (false, true) => Color::Rgb(28, 62, 78),
            (false, false) => Color::Indexed(23),
            (true, true) => Color::Rgb(255, 240, 190),
            (true, false) => Color::Indexed(229),
        })
    }

    /// Bar in the first column of a selected row.
    pub fn selection_bar(&self) -> Color {
        self.fixed(87, 31)
    }

    /// Title of the selected open task.
    pub fn selected_fg(&self) -> Color {
        self.fixed(231, 16)
    }

    /// Project of the selected task, and any other secondary text on its row.
    pub fn selected_meta_fg(&self) -> Color {
        self.fixed(250, 238)
    }

    /// Overdue date of the selected task.
    pub fn selected_overdue_fg(&self) -> Color {
        self.fixed(217, 124)
    }

    /// Title of the selected completed task: still faded, but readable on the selection.
    pub fn selected_done_fg(&self) -> Color {
        self.fixed(250, 239)
    }

    /// Check of the selected completed task.
    pub fn selected_check_fg(&self) -> Color {
        self.fixed(157, 22)
    }

    /// Notes marker of the selected open task.
    pub fn selected_notes_fg(&self) -> Color {
        self.fixed(159, 24)
    }

    /// A fixed entry of the 256-color palette, so that what is drawn on the selection
    /// keeps its contrast whatever the terminal's own colors are.
    fn fixed(&self, dark: u8, light: u8) -> Color {
        Color::Indexed(if self.light { light } else { dark })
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
            (false, true, Color::Rgb(42, 46, 54)),
            (false, false, Color::Indexed(236)),
            (true, true, Color::Rgb(236, 238, 242)),
            (true, false, Color::Indexed(255)),
        ] {
            assert_eq!(Theme::new(light, truecolor).selection_bg(), bg);
        }
    }

    #[test]
    fn the_highlight_differs_from_the_selection() {
        for (light, truecolor) in [(false, true), (false, false), (true, true), (true, false)] {
            let theme = Theme::new(light, truecolor);
            assert_ne!(theme.highlight().bg, Some(theme.selection_bg()));
        }
    }

    #[test]
    fn light_and_dark_backgrounds_get_their_own_colors() {
        let (dark, light) = (Theme::new(false, false), Theme::new(true, false));
        assert_ne!(dark.selection_bar(), light.selection_bar());
        assert_ne!(dark.selected_fg(), light.selected_fg());
        assert_ne!(dark.selected_meta_fg(), light.selected_meta_fg());
        assert_ne!(dark.selected_overdue_fg(), light.selected_overdue_fg());
        assert_ne!(dark.selected_done_fg(), light.selected_done_fg());
        assert_ne!(dark.selected_check_fg(), light.selected_check_fg());
        assert_ne!(dark.selected_notes_fg(), light.selected_notes_fg());
        assert_ne!(dark.highlight(), light.highlight());
        assert_ne!(dark.glow(), light.glow());
        assert_ne!(dark.code_style(), light.code_style());
    }
}
