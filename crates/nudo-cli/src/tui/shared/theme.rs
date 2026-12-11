//! Colors and styles of the TUI, the ones that depend on the terminal included. The choices
//! of colour come from the theme (`crate::theme`); this decides which one a terminal gets.

use std::time::Duration;

use nudo_core::color::text_color;
use nudo_core::model::{Rgb, Stage};
use ratatui::style::{Color, Modifier, Style};

use crate::theme::{
    Loaded, Markdown, StageLook, Styles, Surface, Syntax, color_rgb, default_styles, nearest_256,
};

pub use crate::theme::GLOW_LEN;

/// `c` moved `amount` (0 to 1) of the way toward `target`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "rounded and clamped to 0..=255 just before the cast"
)]
fn mix(c: u8, target: f32, amount: f32) -> u8 {
    let c = f32::from(c);
    (c + (target - c) * amount).round().clamp(0.0, 255.0) as u8
}

/// What the terminal looks like and can show, and the theme it is drawn with; the default
/// theme for a dark terminal with 256 colors by default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// The terminal has a light background, so the surfaces are drawn for it.
    light: bool,
    /// The terminal shows 24-bit color.
    truecolor: bool,
    /// The terminal's real background, when it told it.
    background: Option<(u8, u8, u8)>,
    /// The colors and styles, resolved for `light`.
    styles: &'static Styles,
}

impl Default for Theme {
    fn default() -> Self {
        Self::new(false, false)
    }
}

impl Theme {
    /// A theme for a terminal that did not tell its background.
    pub fn new(light: bool, truecolor: bool) -> Self {
        Self {
            light,
            truecolor,
            background: None,
            styles: default_styles(light),
        }
    }

    /// The terminal has a light background.
    pub fn is_light(self) -> bool {
        self.light
    }

    /// The same theme on a terminal whose background is `rgb`.
    pub fn with_background(self, rgb: (u8, u8, u8)) -> Self {
        Self {
            background: Some(rgb),
            ..self
        }
    }

    /// The same theme drawn with `styles`, resolved for its mode.
    pub fn with_styles(self, styles: &'static Styles) -> Self {
        Self { styles, ..self }
    }

    /// The same theme drawn with the styles of `loaded` for its mode. The styles are leaked
    /// (about 340 B) only when they differ from the current ones, so a reload that changes
    /// nothing costs nothing (ADR 0047).
    pub fn restyled(self, loaded: &Loaded) -> Self {
        let styles = loaded.styles(self.light);
        if styles == self.styles {
            return self;
        }
        self.with_styles(Box::leak(Box::new(*styles)))
    }

    #[cfg(test)]
    fn styles_ptr(self) -> *const Styles {
        self.styles
    }

    /// Asks the terminal for its colors, and the environment for how many it shows, with
    /// what it answered; a dark terminal when it did not tell.
    pub fn detect_terminal() -> (Self, TerminalAnswer) {
        let answer = Self::ask_terminal();
        let theme = match answer {
            TerminalAnswer::Colours(theme) => theme,
            TerminalAnswer::Silent | TerminalAnswer::Late | TerminalAnswer::Garbled => {
                Self::new(false, truecolor())
            }
        };
        (theme, answer)
    }

    /// What the terminal answers when asked for its colours.
    pub fn ask_terminal() -> TerminalAnswer {
        let mut options = terminal_colorsaurus::QueryOptions::default();
        // Terminals that cannot answer are told apart at once; this only bounds a slow link.
        options.timeout = Duration::from_millis(300);
        answer_of(terminal_colorsaurus::color_palette(options), truecolor())
    }

    /// Whether `other` sees the terminal the same way: its mode, its colours and its
    /// background.
    pub fn same_terminal(self, other: Self) -> bool {
        (self.light, self.truecolor, self.background)
            == (other.light, other.truecolor, other.background)
    }

    /// A color of the theme as this terminal shows it: a hex color of a theme becomes the
    /// nearest of the 256-color palette where there is no 24-bit color.
    fn fit(self, color: Color) -> Color {
        match color {
            Color::Rgb(r, g, b) if !self.truecolor => {
                Color::Indexed(nearest_256(Rgb::new(r, g, b)))
            }
            other => other,
        }
    }

    fn fit_style(self, style: Style) -> Style {
        Style {
            fg: style.fg.map(|c| self.fit(c)),
            bg: style.bg.map(|c| self.fit(c)),
            ..style
        }
    }

    /// Borders, keys, links and what is current.
    pub fn accent(self) -> Color {
        self.fit(self.styles.palette.accent)
    }

    /// Secondary text: completed tasks, hints, separators.
    pub fn dim_color(self) -> Color {
        self.fit(self.styles.palette.dim)
    }

    /// [`Self::dim_color`] as a style.
    pub fn dim(self) -> Style {
        Style::new().fg(self.dim_color())
    }

    /// The text that stands out most: the terminal's own foreground unless the theme says
    /// otherwise.
    pub fn text(self) -> Style {
        Style::new().fg(self.fit(self.styles.palette.text))
    }

    /// Text a little softer than [`Self::text`], such as a due date: most of the way from
    /// the background to the foreground, or [`Self::dim_color`] when the background is not
    /// known.
    pub fn soft_text(self) -> Color {
        self.surface(0.7).unwrap_or_else(|| self.dim_color())
    }

    /// Text that stands out more than the title: white on a dark terminal, black on a
    /// light one, such as the marks of a task with notes or comments.
    pub fn bright_text(self) -> Color {
        self.text_on(self.terminal_background())
    }

    /// Overdue, errors, offline.
    pub fn danger(self) -> Color {
        self.fit(self.styles.palette.danger)
    }

    /// What draws attention: due today, saving, search, a new version.
    pub fn warning(self) -> Color {
        self.fit(self.styles.palette.warning)
    }

    pub fn success(self) -> Color {
        self.fit(self.styles.palette.success)
    }

    /// The styles of the markdown of notes and comments.
    pub fn markdown(self) -> Markdown {
        self.styles.markdown.map(|style| self.fit_style(style))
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

    /// The terminal's background, or the theme's guess at it when the terminal did not tell
    /// it: the background its popup surface's fixed color is `amount` off, which is the one
    /// the theme was drawn for. A theme whose fixed color is not known as RGB (or whose
    /// amount is the whole way) leaves a usual one for the mode.
    fn background_guess(self) -> (u8, u8, u8) {
        if let Some(background) = self.background {
            return background;
        }
        let popup = &self.styles.surfaces.popup;
        let fixed = popup.fallback.or(popup.fallback_256).and_then(color_rgb);
        match fixed {
            Some(rgb) if popup.amount < 1.0 => {
                let target = if self.light { 0.0 } else { 255.0 };
                // `mix` the other way: the color it moved from to land on `c`.
                let from = |c: u8| mix(c, target, popup.amount / (popup.amount - 1.0));
                let [r, g, b] = rgb.channels();
                (from(r), from(g), from(b))
            }
            _ if self.light => (250, 250, 250),
            _ => (30, 32, 38),
        }
    }

    /// Background of the popups and of the footer's band: a shade off the terminal's.
    pub fn popup(self) -> Color {
        self.background_of(&self.styles.surfaces.popup)
    }

    /// `color` most of the way to the terminal's background, for what a popup covers, by a
    /// fixed share. The terminal's own text color, which is not known, becomes the faint
    /// one; its own background stays. Without the terminal's background, the theme's guess
    /// at it stands in (see [`Self::background_guess`]).
    pub fn darkened(self, color: Color, fg: bool) -> Color {
        const AMOUNT: f32 = 0.78;
        // Only the terminal's own colors have no RGB. Its text color is not known: the faint
        // one stands in for it. Its background stays.
        let rgb = match color_rgb(color) {
            Some(rgb) => rgb,
            None if fg => match color_rgb(self.styles.palette.dim) {
                Some(rgb) => rgb,
                None => return self.styles.palette.dim,
            },
            None => return color,
        };
        self.toward_background(rgb, AMOUNT)
    }

    /// The color of a heatmap cell at `level` (1 to 4): the accent moved toward the background,
    /// less the higher the level. A terminal color that has no RGB stays as the accent.
    pub fn heat(self, level: u8) -> Color {
        let amount = match level {
            0 | 1 => 0.75,
            2 => 0.5,
            3 => 0.25,
            _ => 0.0,
        };
        let Some(rgb) = color_rgb(self.styles.palette.accent) else {
            return self.accent();
        };
        self.toward_background(rgb, amount)
    }

    /// The accent half way to the background: the bars of the past, with the current one in
    /// the accent. A terminal color that has no RGB stays as the accent.
    pub fn faded_accent(self) -> Color {
        let Some(rgb) = color_rgb(self.styles.palette.accent) else {
            return self.accent();
        };
        self.toward_background(rgb, 0.5)
    }

    /// `rgb` moved `amount` of the way toward the background, as this terminal shows it.
    fn toward_background(self, rgb: Rgb, amount: f32) -> Color {
        let (br, bgc, bb) = self.background_guess();
        let [r, g, b] = rgb.channels();
        let to = |c: u8, t: u8| mix(c, f32::from(t), amount);
        self.fit(Color::Rgb(to(r, br), to(g, bgc), to(b, bb)))
    }

    /// The background of `surface`: moved off the terminal's own when it told its
    /// background, else the theme's fixed colors; terminals without 24-bit color
    /// (macOS Terminal) misread an RGB one, so they get the 256-color ones.
    fn background_of(self, surface: &Surface) -> Color {
        let fixed = || {
            let rgb = surface.fallback.filter(|_| self.truecolor);
            rgb.or(surface.fallback_256).or(surface.fallback)
        };
        self.surface(surface.amount)
            .or_else(|| fixed().map(|c| self.fit(c)))
            .unwrap_or_default()
    }

    /// Background of the selected row, clearly off the terminal's own yet close enough
    /// that the faint gray of a completed title still reads on it.
    pub fn selection_bg(self) -> Color {
        self.background_of(&self.styles.surfaces.selection)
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
        Style::new().bg(self.background_of(&self.styles.surfaces.highlight))
    }

    /// Background of the highlighted comment in the detail: the faintest of the surfaces,
    /// since it lies under the comment's text.
    pub fn comment_selected(self) -> Color {
        self.background_of(&self.styles.surfaces.comment_selected)
    }

    /// Background and text of a pill on `surface`, as a `(bg, fg)` pair: a shade off the
    /// terminal's background under `text` when it told its background, else the theme's
    /// fixed colors.
    fn pill_on(self, surface: &Surface, text: Color) -> (Color, Color) {
        let bg = self.background_of(surface);
        match self.surface(surface.amount) {
            Some(_) => (bg, self.fit(text)),
            None => (bg, self.fit(surface.fallback_fg.unwrap_or_default())),
        }
    }

    /// The text of a pill over `bg`: black or white, whichever has the larger APCA contrast
    /// with it (ADR 0075), never the terminal's own `black` and `white`, which it turns
    /// into greys. Pure RGB in truecolor, else indices 16 and 231 of the 256-color palette.
    /// A background that is the terminal's own (`Reset`) reads as black or white by mode.
    pub fn pill_text(self, bg: Color) -> Color {
        // Without a colour of its own, the background is the terminal's.
        self.text_on(color_rgb(bg).unwrap_or(self.terminal_background()))
    }

    /// The terminal's own background, by mode.
    fn terminal_background(self) -> Rgb {
        if self.light { Rgb::WHITE } else { Rgb::BLACK }
    }

    /// Black or white over `rgb`, as [`Self::pill_text`] picks it.
    fn text_on(self, rgb: Rgb) -> Color {
        let black = text_color(rgb) == Rgb::BLACK;
        match (self.truecolor, black) {
            (true, true) => Color::Rgb(0, 0, 0),
            (true, false) => Color::Rgb(255, 255, 255),
            (false, true) => Color::Indexed(16),
            (false, false) => Color::Indexed(231),
        }
    }

    /// Background and text of a pill that marks nothing urgent, as a `(bg, fg)` pair;
    /// `faint` for one that matters even less.
    pub fn quiet_pill(self, faint: bool) -> (Color, Color) {
        let surfaces = &self.styles.surfaces;
        let surface = if faint {
            &surfaces.pill_faint
        } else {
            &surfaces.pill
        };
        let bg = self.background_of(surface);
        (bg, self.pill_text(bg))
    }

    /// Background and text of the project pill of a completed task, as a `(bg, fg)` pair:
    /// fainter than any quiet pill, under the faint gray of the rest of a completed row.
    pub fn done_pill(self) -> (Color, Color) {
        self.pill_on(&self.styles.surfaces.pill_done, self.styles.palette.dim)
    }

    /// Colour of the dashed rule between tasks in the comfortable density: faint against
    /// the terminal's background.
    pub fn separator(self) -> Color {
        self.background_of(&self.styles.surfaces.separator)
    }

    /// Background and text of the pill of a label of color `color`, as a `(bg, fg)` pair:
    /// the label's own color under black or white, whichever reads better on it
    /// ([`text_color`]). Terminals without 24-bit color get the nearest colors of the
    /// 256-color palette.
    pub fn label_pill(self, color: Rgb) -> (Color, Color) {
        (self.rgb_color(color), self.rgb_color(text_color(color)))
    }

    /// `rgb` as a color: itself with 24-bit color, else the nearest of the 256-color palette.
    pub fn rgb_color(self, rgb: Rgb) -> Color {
        if self.truecolor {
            let [r, g, b] = rgb.channels();
            Color::Rgb(r, g, b)
        } else {
            Color::Indexed(nearest_256(rgb))
        }
    }

    /// Background and text of the pill of a label that has no color: the fixed colors of
    /// the faint quiet pill, on any terminal.
    pub fn plain_label_pill(self) -> (Color, Color) {
        let faint = &self.styles.surfaces.pill_faint;
        let bg = self.fit(faint.fallback_256.or(faint.fallback).unwrap_or_default());
        (bg, self.pill_text(bg))
    }

    /// The styles of the tokens of the code blocks that name a language.
    pub fn syntax(self) -> Syntax {
        self.styles.syntax.map(|style| self.fit_style(style))
    }

    /// The look of a stage in the theme; `Unknown` has none.
    fn stage_look(self, stage: Stage) -> Option<StageLook> {
        let stages = self.styles.stages;
        Some(match stage {
            Stage::Open => stages.open,
            Stage::Refinement => stages.refinement,
            Stage::Ready => stages.ready,
            Stage::Wip => stages.wip,
            Stage::OnReview => stages.on_review,
            Stage::Ci => stages.ci,
            Stage::NeedsInput => stages.needs_input,
            Stage::Unknown => return None,
        })
    }

    /// The style of the mark and the name of a stage; `Unknown` has none.
    pub fn stage(self, stage: Stage) -> Style {
        self.stage_look(stage)
            .map_or_else(Style::new, |look| self.fit_style(look.style))
    }

    /// Whether the mark of a task in this stage blinks, as the theme says (ADRs 0073 and 0106);
    /// `Unknown` does not.
    pub fn stage_blinks(self, stage: Stage) -> bool {
        self.stage_look(stage).is_some_and(|look| look.blink)
    }

    /// The glow of the logo's pen, brightest first.
    pub fn glow(self) -> [Color; GLOW_LEN] {
        self.styles.palette.glow.map(Color::Indexed)
    }

    /// Code in the notes: the style the theme gives it. The default theme gives it a
    /// colour and no background.
    pub fn code_style(self) -> Style {
        self.fit_style(self.styles.markdown.code)
    }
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

/// What a terminal answers when asked for its colours (see [`Theme::ask_terminal`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TerminalAnswer {
    /// Its mode and background.
    Colours(Theme),
    /// That it cannot tell: asking again would only make the TUI wait.
    Silent,
    /// Nothing in time, which a slow link also does: asking again is fine, less often, and
    /// whatever comes later is not a key (`runtime/late_reply.rs`).
    Late,
    /// Something else came first, such as a key pressed just then.
    Garbled,
}

/// Whether the environment says the terminal shows 24-bit colour.
fn truecolor() -> bool {
    std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SELECTION: f32 = 0.14;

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

    #[test]
    fn a_hex_colour_of_a_theme_is_the_nearest_of_the_256_without_truecolor() {
        let mut styles = *default_styles(false);
        styles.palette.accent = Color::Rgb(0, 0x5f, 0x87);
        styles.markdown.heading = Style::new().fg(Color::Rgb(0x80, 0x80, 0x80));
        styles.syntax.keyword = Style::new().fg(Color::Rgb(0x80, 0x80, 0x80));
        let styles: &'static Styles = Box::leak(Box::new(styles));
        let plain = Theme::new(false, false).with_styles(styles);
        assert_eq!(plain.accent(), Color::Indexed(16 + 6 + 2));
        assert_eq!(plain.markdown().heading.fg, Some(Color::Indexed(244)));
        assert_eq!(plain.syntax().keyword.fg, Some(Color::Indexed(244)));
        let truecolor = Theme::new(false, true).with_styles(styles);
        assert_eq!(truecolor.accent(), Color::Rgb(0, 0x5f, 0x87));
    }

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
    fn a_color_is_itself_with_truecolor_and_the_nearest_of_256_without() {
        let rgb = Rgb::new(0xb6, 0x02, 0x05);
        assert_eq!(
            Theme::new(false, true).rgb_color(rgb),
            Color::Rgb(0xb6, 2, 5)
        );
        assert_eq!(Theme::new(false, false).rgb_color(rgb), Color::Indexed(124));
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
    fn success_is_a_fixed_green_of_the_256_without_truecolor() {
        assert_eq!(Theme::new(false, false).success(), Color::Indexed(41));
        assert_eq!(Theme::new(true, false).success(), Color::Indexed(34));
        assert_eq!(Theme::new(false, true).success(), Color::Rgb(0, 0xd7, 0x5f));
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
        assert_ne!(dark.done_pill(), light.done_pill());
    }

    #[test]
    fn a_label_without_color_keeps_the_fixed_colors_of_the_faint_pill() {
        for theme in [
            Theme::new(false, false),
            Theme::new(false, true).with_background(DARK),
        ] {
            let (bg, fg) = theme.plain_label_pill();
            assert_eq!(bg, Color::DarkGray);
            assert_eq!(fg, theme.pill_text(bg));
        }
    }

    #[test]
    fn pill_text_is_pure_black_or_white_by_apca() {
        let black = |truecolor| {
            if truecolor {
                Color::Rgb(0, 0, 0)
            } else {
                Color::Indexed(16)
            }
        };
        let white = |truecolor| {
            if truecolor {
                Color::Rgb(255, 255, 255)
            } else {
                Color::Indexed(231)
            }
        };
        for truecolor in [true, false] {
            let theme = Theme::new(false, truecolor);
            let cases = [
                // Hex colours: the orange takes white (WCAG 2 would say black), the yellow black.
                (Color::Rgb(0xd9, 0x3f, 0x0b), white(truecolor)),
                (Color::Rgb(0xfb, 0xca, 0x04), black(truecolor)),
                // Indices of the cube and the ramp.
                (Color::Indexed(226), black(truecolor)),
                (Color::Indexed(196), white(truecolor)),
                (Color::Indexed(160), white(truecolor)),
                (Color::Indexed(136), white(truecolor)),
                (Color::Indexed(75), black(truecolor)),
                (Color::Indexed(26), white(truecolor)),
                (Color::Indexed(236), white(truecolor)),
                (Color::Indexed(254), black(truecolor)),
            ];
            for (bg, expected) in cases {
                assert_eq!(theme.pill_text(bg), expected, "{bg:?} {truecolor}");
            }
        }
    }

    #[test]
    fn pill_text_knows_the_16_named_colours_and_their_indices() {
        let theme = Theme::new(false, true);
        let (black, white) = (Color::Rgb(0, 0, 0), Color::Rgb(255, 255, 255));
        // The standard xterm table, as an estimate: name, index, text.
        let table = [
            (Color::Black, 0, white),
            (Color::Red, 1, white),
            (Color::Green, 2, black),
            (Color::Yellow, 3, black),
            (Color::Blue, 4, white),
            (Color::Magenta, 5, white),
            (Color::Cyan, 6, black),
            (Color::Gray, 7, black),
            (Color::DarkGray, 8, white),
            (Color::LightRed, 9, white),
            (Color::LightGreen, 10, black),
            (Color::LightYellow, 11, black),
            (Color::LightBlue, 12, white),
            (Color::LightMagenta, 13, white),
            (Color::LightCyan, 14, black),
            (Color::White, 15, black),
        ];
        for (named, index, expected) in table {
            assert_eq!(theme.pill_text(named), expected, "{named:?}");
            assert_eq!(theme.pill_text(Color::Indexed(index)), expected, "{index}");
        }
    }

    fn is_pure_black_or_white(color: Color) -> bool {
        match color {
            Color::Rgb(r, g, b) => r == g && g == b && (r == 0 || r == 255),
            Color::Indexed(index) => index == 16 || index == 231,
            _ => false,
        }
    }

    #[test]
    fn the_date_pills_of_every_theme_have_pure_black_or_white_text() {
        use crate::theme::{Source, load};
        for name in ["default", "mono"] {
            let loaded = load(None, Source::Name(name)).unwrap();
            for (light, truecolor) in [(false, true), (false, false), (true, true), (true, false)] {
                let theme = Theme::new(light, truecolor).restyled(&loaded);
                for bg in [theme.danger(), theme.warning()] {
                    let text = theme.pill_text(bg);
                    assert!(
                        is_pure_black_or_white(text),
                        "{name} {light} {bg:?}: {text:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn pill_text_on_the_terminals_own_background_follows_the_mode() {
        assert_eq!(
            Theme::new(false, true).pill_text(Color::Reset),
            Color::Rgb(255, 255, 255)
        );
        assert_eq!(
            Theme::new(true, true).pill_text(Color::Reset),
            Color::Rgb(0, 0, 0)
        );
        assert_eq!(
            Theme::new(false, false).pill_text(Color::Reset),
            Color::Indexed(231)
        );
        assert_eq!(
            Theme::new(true, false).pill_text(Color::Reset),
            Color::Indexed(16)
        );
    }

    #[test]
    fn restyling_keeps_what_the_terminal_told_and_leaks_only_when_the_styles_change() {
        let load = |text: &str| {
            let dir = std::env::temp_dir().join(format!("nudo-restyle-{}", uuid::Uuid::now_v7()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("t.toml"), text).unwrap();
            let loaded = crate::theme::load(Some(&dir), crate::theme::Source::Name("t")).unwrap();
            std::fs::remove_dir_all(&dir).unwrap();
            loaded
        };
        let red = load("extends = \"default\"\n[palette]\naccent = \"red\"\n");
        let theme = Theme::new(true, true).with_background((1, 2, 3));
        let restyled = theme.restyled(&red);
        assert_eq!(restyled.accent(), Color::Red);
        assert!(restyled.light);
        assert!(restyled.truecolor);
        assert_eq!(restyled.background, Some((1, 2, 3)));
        // The same styles again: nothing new is leaked.
        let again = restyled.restyled(&red.clone());
        assert!(std::ptr::eq(again.styles_ptr(), restyled.styles_ptr()));
        // The default theme loaded is what the theme already draws with.
        let default = crate::theme::load(None, crate::theme::Source::Name("default")).unwrap();
        let base = Theme::new(false, false);
        assert!(std::ptr::eq(
            base.restyled(&default).styles_ptr(),
            base.styles_ptr()
        ));
    }

    #[test]
    fn darkened_moves_a_color_most_of_the_way_to_the_terminal_s_background() {
        let theme = Theme::new(false, true).with_background((0, 0, 0));
        assert_eq!(
            theme.darkened(Color::Rgb(200, 100, 50), true),
            Color::Rgb(44, 22, 11)
        );
        assert_eq!(
            theme.darkened(Color::Rgb(200, 100, 50), false),
            Color::Rgb(44, 22, 11)
        );
        // Toward a light background on a light terminal.
        let light = Theme::new(true, true).with_background((250, 250, 250));
        assert_eq!(
            light.darkened(Color::Rgb(0, 0, 0), true),
            Color::Rgb(195, 195, 195)
        );
    }

    #[test]
    fn darkened_turns_the_terminal_s_own_text_faint_and_keeps_its_background() {
        let theme = Theme::new(false, true).with_background((0, 0, 0));
        assert_eq!(
            theme.darkened(Color::Reset, true),
            theme.darkened(theme.styles.palette.dim, true)
        );
        assert_eq!(theme.darkened(Color::Reset, false), Color::Reset);
    }

    #[test]
    fn darkened_knows_the_rgb_of_an_indexed_color() {
        let theme = Theme::new(false, true).with_background((0, 0, 0));
        // 196 is pure red in the color cube.
        assert_eq!(
            theme.darkened(Color::Indexed(196), false),
            Color::Rgb(56, 0, 0)
        );
        assert_eq!(theme.darkened(Color::Red, true), Color::Rgb(45, 0, 0));
    }

    #[test]
    fn darkened_without_truecolor_is_the_nearest_of_the_256() {
        let theme = Theme::new(false, false).with_background((0, 0, 0));
        assert_eq!(
            theme.darkened(Color::Rgb(200, 100, 50), true),
            Color::Indexed(nearest_256(Rgb::new(44, 22, 11)))
        );
    }

    #[test]
    fn without_the_terminal_s_background_darkened_goes_to_the_theme_s_guess() {
        // The default popup's fixed colors are 0.06 off these.
        assert_eq!(Theme::new(false, true).background_guess(), (31, 32, 38));
        assert_eq!(Theme::new(true, true).background_guess(), (250, 250, 250));
        let theme = Theme::new(false, true);
        assert_eq!(
            theme.darkened(Color::Rgb(255, 255, 255), false),
            Color::Rgb(80, 81, 86)
        );
        // What the terminal told wins.
        let told = Theme::new(false, true).with_background(DARK);
        assert_eq!(told.background_guess(), DARK);
    }

    #[test]
    fn heat_goes_from_a_faint_accent_to_the_accent_itself() {
        let theme = Theme::new(false, true).with_background((0, 0, 0));
        let accent = color_rgb(theme.styles.palette.accent).unwrap().channels();
        assert_eq!(theme.heat(4), Color::Rgb(accent[0], accent[1], accent[2]));
        let level = |n: u8| match theme.heat(n) {
            Color::Rgb(r, g, b) => u32::from(r) + u32::from(g) + u32::from(b),
            other => panic!("{other:?}"),
        };
        assert!(level(1) < level(2) && level(2) < level(3) && level(3) < level(4));
        // Without 24-bit color it is one of the 256.
        assert!(matches!(
            Theme::new(false, false).heat(2),
            Color::Indexed(_)
        ));
    }

    #[test]
    fn the_popup_surface_is_the_theme_s() {
        // With the terminal's background, 0.06 of the way toward white.
        let told = Theme::new(false, true).with_background((0, 0, 0));
        assert_eq!(told.popup(), Color::Rgb(15, 15, 15));
        // Without it, the theme's fixed colors.
        assert_eq!(Theme::new(false, true).popup(), Color::Rgb(44, 45, 51));
        assert_eq!(Theme::new(true, true).popup(), Color::Rgb(235, 235, 235));
        assert_eq!(Theme::new(false, false).popup(), Color::Indexed(236));
    }
}
