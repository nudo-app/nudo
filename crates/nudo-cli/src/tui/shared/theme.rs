//! Colors and styles of the TUI, the ones that depend on the terminal included.

use std::time::Duration;

use nudo_core::color::text_color;
use nudo_core::model::Rgb;
use ratatui::style::{Color, Modifier, Style};

pub const ACCENT: Color = Color::Cyan;
pub const DIM: Style = Style::new().fg(Color::DarkGray);
/// The terminal's own foreground, the one open task titles use: the text that stands out
/// most on a dark background and on a light one.
pub const TEXT: Style = Style::new().fg(Color::Reset);

/// Steps the logo's glow lasts.
pub const GLOW_LEN: usize = 5;
/// Glow of the pen and of the cells it just drew, brightest first, from the 256-color
/// palette; past it they settle in the accent. Light backgrounds get deep blues.
const GLOW_DARK: [u8; GLOW_LEN] = [231, 195, 159, 123, 87];
const GLOW_LIGHT: [u8; GLOW_LEN] = [17, 19, 21, 27, 33];

/// How far each surface moves from the terminal's background toward white (dark
/// backgrounds) or black (light ones), as a fraction of the way. The surfaces of a row
/// sit at least 0.06 apart, from the background up: done pill, selection, highlight,
/// faint pill, quiet pill.
const SELECTION: f32 = 0.14;
/// Code bands in the notes, never on a row.
const CODE: f32 = 0.08;
/// Further than the selection, which it sits next to.
const HIGHLIGHT: f32 = 0.20;
/// Pills that mark nothing urgent: well off every row background, the faint one less so.
const PILL: f32 = 0.34;
const PILL_FAINT: f32 = 0.26;
/// The pill of a completed task: the closest of the pills to the row background, a
/// notch below the selection on a selected row.
const PILL_DONE: f32 = 0.08;

/// What the terminal looks like and can show; dark with 256 colors by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Theme {
    /// The terminal has a light background, so the surfaces are drawn for it.
    light: bool,
    /// The terminal shows 24-bit color.
    truecolor: bool,
    /// The terminal's real background, when it told it.
    background: Option<(u8, u8, u8)>,
}

impl Theme {
    /// A theme for a terminal that did not tell its background.
    pub fn new(light: bool, truecolor: bool) -> Self {
        Self {
            light,
            truecolor,
            background: None,
        }
    }

    /// The same theme on a terminal whose background is `rgb`.
    pub fn with_background(self, rgb: (u8, u8, u8)) -> Self {
        Self {
            background: Some(rgb),
            ..self
        }
    }

    /// Asks the terminal for its colors, and the environment for how many it shows.
    pub fn detect() -> Self {
        let truecolor = std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit");
        let mut options = terminal_colorsaurus::QueryOptions::default();
        // Terminals that cannot answer are told apart at once; this only bounds a slow link.
        options.timeout = Duration::from_millis(300);
        match terminal_colorsaurus::color_palette(options) {
            Ok(palette) => {
                let light = palette.theme_mode() == terminal_colorsaurus::ThemeMode::Light;
                Self::new(light, truecolor).with_background(palette.background.scale_to_8bit())
            }
            Err(_) => Self::new(false, truecolor),
        }
    }

    /// A surface `amount` (0 to 1) of the way from the terminal's background toward white
    /// on a dark one, or toward black on a light one, so it keeps the theme's tint. `None`
    /// when the terminal did not tell its background or does not show 24-bit color.
    pub fn surface(self, amount: f32) -> Option<Color> {
        let (r, g, b) = self.background.filter(|_| self.truecolor)?;
        let target = if self.light { 0.0 } else { 255.0 };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "rounded and clamped to 0..=255 just before the cast"
        )]
        let mix = |c: u8| {
            let c = f32::from(c);
            (c + (target - c) * amount).round().clamp(0.0, 255.0) as u8
        };
        Some(Color::Rgb(mix(r), mix(g), mix(b)))
    }

    /// Background of the selected row, clearly off the terminal's own yet close enough
    /// that the faint gray of a completed title still reads on it. Without the real
    /// background, fixed colors; terminals without 24-bit color (macOS Terminal) misread
    /// an RGB one, so they get the nearest of the 256-color palette.
    pub fn selection_bg(self) -> Color {
        self.surface(SELECTION)
            .unwrap_or(match (self.light, self.truecolor) {
                (false, true) => Color::Rgb(58, 63, 74),
                (false, false) => Color::Indexed(238),
                (true, true) => Color::Rgb(218, 222, 230),
                (true, false) => Color::Indexed(252),
            })
    }

    /// Background and weight of a selected row.
    pub fn selection(self) -> Style {
        Style::new()
            .bg(self.selection_bg())
            .add_modifier(Modifier::BOLD)
    }

    /// Background of a row whose task just changed elsewhere: further off the terminal's
    /// own than the selection's. The selected row keeps the latter.
    pub fn highlight(self) -> Style {
        Style::new().bg(self
            .surface(HIGHLIGHT)
            .unwrap_or(match (self.light, self.truecolor) {
                (false, true) => Color::Rgb(28, 62, 78),
                (false, false) => Color::Indexed(23),
                (true, true) => Color::Rgb(255, 240, 190),
                (true, false) => Color::Indexed(229),
            }))
    }

    /// Background and text of a pill that marks nothing urgent, as a `(bg, fg)` pair;
    /// `faint` for one that matters even less. A shade off the terminal's background
    /// under its own text when it told its background, else ANSI grays.
    pub fn quiet_pill(self, faint: bool) -> (Color, Color) {
        match (self.surface(if faint { PILL_FAINT } else { PILL }), faint) {
            (Some(bg), _) => (bg, Color::Reset),
            (None, false) => (Color::Gray, Color::Black),
            (None, true) => (Color::DarkGray, Color::White),
        }
    }

    /// Background and text of the project pill of a completed task, as a `(bg, fg)` pair:
    /// fainter than any quiet pill, under the faint gray of the rest of a completed row.
    /// Just off the terminal's background when it told it, else fixed colors of the
    /// 256-color palette, apart from the selection's and the highlight's.
    pub fn done_pill(self) -> (Color, Color) {
        match self.surface(PILL_DONE) {
            Some(bg) => (bg, Color::DarkGray),
            None if self.light => (Color::Indexed(254), Color::Indexed(245)),
            None => (Color::Indexed(236), Color::Indexed(244)),
        }
    }

    /// Background and text of the pill of a label of color `color`, as a `(bg, fg)` pair:
    /// the label's own color under black or white, whichever reads better on it
    /// ([`text_color`]). Terminals without 24-bit color get the nearest colors of the
    /// 256-color palette.
    pub fn label_pill(self, color: Rgb) -> (Color, Color) {
        let to_color = |rgb: Rgb| {
            if self.truecolor {
                let [r, g, b] = rgb.channels();
                Color::Rgb(r, g, b)
            } else {
                Color::Indexed(nearest_256(rgb))
            }
        };
        (to_color(color), to_color(text_color(color)))
    }

    pub fn glow(self) -> [u8; GLOW_LEN] {
        if self.light { GLOW_LIGHT } else { GLOW_DARK }
    }

    /// Code in the notes: the terminal's own text on a band a shade off its background.
    pub fn code_style(self) -> Style {
        Style::new().bg(self.surface(CODE).unwrap_or(Color::Indexed(if self.light {
            254
        } else {
            236
        })))
    }
}

/// The levels of each channel in the 6×6×6 color cube of the 256-color palette (16–231).
const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// The color of the 256-color palette closest to `rgb`: the nearest of the color cube
/// (16–231) or of the gray ramp (232–255), by squared distance. The first 16 are left
/// out, since every terminal shows them its own way.
fn nearest_256(rgb: Rgb) -> u8 {
    let [r, g, b] = rgb.channels();
    let distance = |c: [u8; 3]| -> u32 {
        [(r, c[0]), (g, c[1]), (b, c[2])]
            .into_iter()
            .map(|(a, b)| u32::from(a.abs_diff(b)).pow(2))
            .sum()
    };
    let level = |channel: u8| {
        (0u8..6)
            .min_by_key(|&i| channel.abs_diff(CUBE_LEVELS[usize::from(i)]))
            .unwrap_or(0)
    };
    let (ri, gi, bi) = (level(r), level(g), level(b));
    let cube = [ri, gi, bi].map(|i| CUBE_LEVELS[usize::from(i)]);
    let cube_index = 16 + 36 * ri + 6 * gi + bi;
    let gray = (0u8..24)
        .min_by_key(|&i| {
            let level = 8 + 10 * i;
            distance([level; 3])
        })
        .unwrap_or(0);
    if distance([8 + 10 * gray; 3]) < distance(cube) {
        232 + gray
    } else {
        cube_index
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_pill_keeps_its_color_with_truecolor() {
        let theme = Theme::new(false, true);
        let (bg, fg) = theme.label_pill(Rgb::new(0xb6, 0x02, 0x05));
        assert_eq!(bg, Color::Rgb(0xb6, 0x02, 0x05));
        assert_eq!(fg, Color::Rgb(0xff, 0xff, 0xff));
        let (bg, fg) = theme.label_pill(Rgb::new(0xfb, 0xca, 0x04));
        assert_eq!(bg, Color::Rgb(0xfb, 0xca, 0x04));
        assert_eq!(fg, Color::Rgb(0, 0, 0));
    }

    #[test]
    fn without_truecolor_a_label_pill_takes_the_nearest_of_256_colors() {
        let theme = Theme::new(true, false);
        assert_eq!(
            theme.label_pill(Rgb::new(0xb6, 0x02, 0x05)),
            (Color::Indexed(124), Color::Indexed(231))
        );
        assert_eq!(
            theme.label_pill(Rgb::new(0xfb, 0xca, 0x04)),
            (Color::Indexed(220), Color::Indexed(16))
        );
        // Exact cube and ramp colors map to themselves.
        assert_eq!(nearest_256(Rgb::new(0, 0x5f, 0x87)), 16 + 6 + 2);
        assert_eq!(nearest_256(Rgb::new(0x80, 0x80, 0x80)), 244);
        assert_eq!(nearest_256(Rgb::BLACK), 16);
        assert_eq!(nearest_256(Rgb::WHITE), 231);
        // A gray between the cube's levels goes to the ramp.
        assert_eq!(nearest_256(Rgb::new(0x30, 0x30, 0x30)), 236);
    }

    const DARK: (u8, u8, u8) = (30, 30, 46);
    const LIGHT: (u8, u8, u8) = (250, 248, 240);

    fn rgb(color: Option<Color>) -> (u8, u8, u8) {
        match color {
            Some(Color::Rgb(r, g, b)) => (r, g, b),
            other => panic!("not an RGB color: {other:?}"),
        }
    }

    #[test]
    fn without_truecolor_the_selection_keeps_the_fixed_palette() {
        for light in [false, true] {
            let fixed = Color::Indexed(if light { 252 } else { 238 });
            assert_eq!(Theme::new(light, false).selection_bg(), fixed);
            let told = Theme::new(light, false).with_background(if light { LIGHT } else { DARK });
            assert_eq!(told.selection_bg(), fixed);
            assert_eq!(told.surface(SELECTION), None);
        }
    }

    #[test]
    fn truecolor_without_an_answer_keeps_the_fixed_colors() {
        assert_eq!(
            Theme::new(false, true).selection_bg(),
            Color::Rgb(58, 63, 74)
        );
        assert_eq!(
            Theme::new(true, true).selection_bg(),
            Color::Rgb(218, 222, 230)
        );
        assert_eq!(Theme::new(false, true).surface(SELECTION), None);
    }

    /// The share of the way from `bg` toward white (dark) or black (light) that each
    /// channel of `surface` moved.
    fn shares(light: bool, bg: (u8, u8, u8), surface: Color) -> [f32; 3] {
        let (r, g, b) = rgb(Some(surface));
        [(r, bg.0), (g, bg.1), (b, bg.2)].map(|(c, from)| {
            let (moved, room) = if light {
                assert!(c <= from, "{surface:?} is not darker than {bg:?}");
                (from - c, from)
            } else {
                assert!(c >= from, "{surface:?} is not lighter than {bg:?}");
                (c - from, 255 - from)
            };
            f32::from(moved) / f32::from(room)
        })
    }

    #[test]
    fn each_surface_moves_its_own_share_off_the_background() {
        for (light, bg) in [(false, DARK), (true, LIGHT)] {
            let theme = Theme::new(light, true).with_background(bg);
            let surfaces = [
                (theme.selection_bg(), 0.12..=0.16),
                (theme.highlight().bg.unwrap(), 0.18..=0.22),
                (theme.code_style().bg.unwrap(), 0.06..=0.10),
            ];
            for (surface, range) in surfaces {
                for share in shares(light, bg, surface) {
                    assert!(range.contains(&share), "{surface:?}: {share}");
                }
            }
        }
    }

    #[test]
    fn the_surfaces_of_a_row_keep_their_order() {
        for (light, bg) in [(false, DARK), (true, LIGHT)] {
            let theme = Theme::new(light, true).with_background(bg);
            let row = [
                theme.done_pill().0,
                theme.selection_bg(),
                theme.highlight().bg.unwrap(),
                theme.quiet_pill(true).0,
                theme.quiet_pill(false).0,
            ];
            for pair in row.windows(2) {
                let (near, far) = (shares(light, bg, pair[0]), shares(light, bg, pair[1]));
                for (n, f) in near.into_iter().zip(far) {
                    assert!(f - n >= 0.04, "{:?} is too close to {:?}", pair[1], pair[0]);
                }
            }
        }
    }

    #[test]
    fn the_selection_stands_out_from_the_background() {
        for (light, bg) in [(false, DARK), (true, LIGHT)] {
            let theme = Theme::new(light, true).with_background(bg);
            for share in shares(light, bg, theme.selection_bg()) {
                assert!(share >= 0.12, "{share}");
            }
        }
        for (light, truecolor) in [(false, true), (false, false), (true, true), (true, false)] {
            let theme = Theme::new(light, truecolor);
            let selection = theme.selection_bg();
            assert_ne!(selection, Color::Reset);
            assert_ne!(selection, theme.done_pill().0);
            assert_ne!(Some(selection), theme.code_style().bg);
        }
    }

    #[test]
    fn a_surface_keeps_the_background_tint() {
        let theme = Theme::new(false, true).with_background((20, 30, 60));
        let (r, g, b) = rgb(theme.surface(SELECTION));
        assert!(r < g && g < b, "({r}, {g}, {b})");
        let theme = Theme::new(true, true).with_background((200, 220, 255));
        let (r, g, b) = rgb(theme.surface(SELECTION));
        assert!(r < g && g < b, "({r}, {g}, {b})");
    }

    #[test]
    fn the_highlight_differs_from_the_selection() {
        for (light, truecolor) in [(false, true), (false, false), (true, true), (true, false)] {
            let theme = Theme::new(light, truecolor);
            let bg = if light { LIGHT } else { DARK };
            for theme in [theme, theme.with_background(bg)] {
                assert_ne!(theme.highlight().bg, Some(theme.selection_bg()));
            }
        }
    }

    #[test]
    fn quiet_pills_stand_out_from_every_row_background() {
        for (light, truecolor) in [(false, true), (false, false), (true, true), (true, false)] {
            let theme = Theme::new(light, truecolor);
            let bg = if light { LIGHT } else { DARK };
            for theme in [theme, theme.with_background(bg)] {
                let (strong, faint) = (theme.quiet_pill(false).0, theme.quiet_pill(true).0);
                assert_ne!(strong, faint);
                for pill in [strong, faint] {
                    assert_ne!(pill, theme.selection_bg());
                    assert_ne!(Some(pill), theme.highlight().bg);
                    assert_ne!(pill, Color::Reset);
                }
            }
        }
    }

    #[test]
    fn done_pills_are_fainter_than_quiet_ones() {
        for (light, truecolor) in [(false, true), (false, false), (true, true), (true, false)] {
            let theme = Theme::new(light, truecolor);
            let bg = if light { LIGHT } else { DARK };
            for theme in [theme, theme.with_background(bg)] {
                let (pill, text) = theme.done_pill();
                assert_ne!(pill, theme.quiet_pill(true).0);
                assert_ne!(pill, theme.selection_bg());
                assert_ne!(Some(pill), theme.highlight().bg);
                assert_ne!(pill, Color::Reset);
                assert_ne!(text, Color::Reset);
            }
        }
    }

    #[test]
    fn a_done_pill_sits_closer_to_the_background_than_a_faint_one() {
        for (light, bg) in [(false, DARK), (true, LIGHT)] {
            let theme = Theme::new(light, true).with_background(bg);
            let done = rgb(Some(theme.done_pill().0));
            let faint = rgb(Some(theme.quiet_pill(true).0));
            let off =
                |c: (u8, u8, u8)| [c.0.abs_diff(bg.0), c.1.abs_diff(bg.1), c.2.abs_diff(bg.2)];
            for (d, f) in off(done).into_iter().zip(off(faint)) {
                assert!(d < f, "{done:?} is not closer to {bg:?} than {faint:?}");
            }
        }
    }

    #[test]
    fn light_and_dark_backgrounds_get_their_own_colors() {
        let (dark, light) = (Theme::new(false, false), Theme::new(true, false));
        assert_ne!(dark.highlight(), light.highlight());
        assert_ne!(dark.glow(), light.glow());
        assert_ne!(dark.code_style(), light.code_style());
        assert_ne!(dark.done_pill(), light.done_pill());
    }
}
