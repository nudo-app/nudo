//! Colors and styles of the TUI, the ones that depend on the terminal included. The choices
//! of colour come from the theme (`crate::theme`); this decides which one a terminal gets.

use std::sync::{Mutex, PoisonError};

use nudo_core::color::{text_color, tone_colors};
use nudo_core::config::Background;
use nudo_core::model::{Rgb, StageDef, StageTone};
use ratatui::style::{Color, Modifier, Style};

use crate::theme::{
    Loaded, Markdown, Palette, Styles, Surface, Syntax, Tones, ansi_index, color_rgb,
    default_styles, mix, nearest_256,
};

pub use crate::theme::GLOW_LEN;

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
    /// The colour of the text of the theme's own background, which is `background` then,
    /// painted over the terminal's.
    canvas_text: Option<(u8, u8, u8)>,
    /// Why `tui.background = theme` is not painted, when that is what was asked.
    unpainted: Option<Unpainted>,
}

/// Why the theme's background is not painted although the setting asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unpainted {
    /// The terminal does not show 24-bit colour, which an exact background needs.
    NoTruecolor,
    /// The theme has no `[background]`.
    NoOwn,
}

/// The `Styles` the app has drawn with, each once: a switch between themes takes the one it
/// had before instead of leaking a copy.
struct Interner(Mutex<Vec<&'static Styles>>);

impl Interner {
    const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    /// The copy of `styles` this has, or a leaked one (about 340 B) added to it.
    fn get(&self, styles: &Styles) -> &'static Styles {
        let mut known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(found) = known.iter().find(|k| ***k == *styles) {
            return found;
        }
        let leaked: &'static Styles = Box::leak(Box::new(*styles));
        known.push(leaked);
        leaked
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).len()
    }
}

static INTERNED: Interner = Interner::new();

/// `styles` with every colour of its palette, markdown, syntax and tones changed by `f`, so
/// that a role tone keeps following its palette colour. The surfaces stay as they are.
fn restyle(styles: &Styles, f: impl Fn(Color) -> Color) -> Styles {
    let style = |s: Style| Style {
        fg: s.fg.map(&f),
        bg: s.bg.map(&f),
        ..s
    };
    let p = styles.palette;
    Styles {
        palette: Palette {
            accent: f(p.accent),
            text: f(p.text),
            dim: f(p.dim),
            danger: f(p.danger),
            warning: f(p.warning),
            success: f(p.success),
            ..p
        },
        markdown: styles.markdown.map(style),
        syntax: styles.syntax.map(style),
        tones: styles.tones.map(&f),
        ..*styles
    }
}

/// `background` moved `amount` of the way toward white when it is dark, or toward black when
/// it is light.
fn gray_over((r, g, b): (u8, u8, u8), light: bool, amount: f32) -> Color {
    let target = if light { 0.0 } else { 255.0 };
    Color::Rgb(
        mix(r, target, amount),
        mix(g, target, amount),
        mix(b, target, amount),
    )
}

/// Where `darkgray` would be the terminal's ANSI 8, which some palettes put next to their own
/// background, the gray halfway from the known `background`.
fn known_dim(color: Color, background: (u8, u8, u8), light: bool) -> Color {
    match ansi_index(color) {
        Some(8) => gray_over(background, light, 0.5),
        _ => color,
    }
}

/// A colour drawn on the theme's own background: the 16 ANSI colours, which are the
/// terminal's and drawn for its background, become RGB from the theme's `tones`, a gray from
/// `canvas`, white or black. The rest stay.
fn on_canvas(color: Color, tones: &Tones, canvas: (u8, u8, u8), light: bool) -> Color {
    let Some(index) = ansi_index(color) else {
        return color;
    };
    let tone = match index {
        0 => return Color::Rgb(0, 0, 0),
        7 => return gray_over(canvas, light, 0.8),
        8 => return gray_over(canvas, light, 0.5),
        15 => return Color::Rgb(255, 255, 255),
        _ => StageTone::ANSI[usize::from(if index < 8 { index - 1 } else { index - 3 })],
    };
    // A tone that is itself a terminal colour (a user's theme) takes the xterm RGB of it.
    match color_rgb(tones.get(tone)).or_else(|| color_rgb(color)) {
        Some(rgb) => {
            let [r, g, b] = rgb.channels();
            Color::Rgb(r, g, b)
        }
        None => color,
    }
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
            canvas_text: None,
            unpainted: None,
        }
    }

    /// A theme drawn with `styles`, for output that is not the TUI (the CLI's Markdown).
    pub fn for_styles(styles: &Styles, light: bool, truecolor: bool) -> Self {
        Self {
            styles: INTERNED.get(styles),
            ..Self::new(light, truecolor)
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
    #[cfg(test)]
    pub fn with_styles(self, styles: &'static Styles) -> Self {
        Self { styles, ..self }
    }

    /// The theme for what `detected` says of the terminal, drawn with `loaded`.
    /// With `Background::Theme`, 24-bit colour and a theme that has a `[background]`, it is
    /// drawn on that background, in the mode its luminance gives, and with its text; else
    /// on the terminal's own, and [`Self::unpainted`] says why not.
    pub fn for_terminal(detected: Self, loaded: &Loaded, background: Background) -> Self {
        let styles = loaded.styles(detected.light);
        let styles = match detected.background {
            Some(rgb) => restyle(styles, |c| known_dim(c, rgb, detected.light)),
            None => *styles,
        };
        let terminal = Self {
            styles: INTERNED.get(&styles),
            ..detected
        };
        if background == Background::Terminal {
            return terminal;
        }
        if !detected.truecolor {
            return terminal.unpainted_for(Unpainted::NoTruecolor);
        }
        let Some(own) = loaded.background() else {
            return terminal.unpainted_for(Unpainted::NoOwn);
        };
        let light = own.is_light();
        let color = |rgb: Rgb| {
            let [r, g, b] = rgb.channels();
            (r, g, b)
        };
        let canvas = color(own.color);
        let styles = loaded.styles(light);
        let painted = restyle(styles, |c| on_canvas(c, &styles.tones, canvas, light));
        Self {
            light,
            background: Some(canvas),
            styles: INTERNED.get(&painted),
            canvas_text: Some(color(own.text)),
            ..detected
        }
    }

    fn unpainted_for(self, why: Unpainted) -> Self {
        Self {
            unpainted: Some(why),
            ..self
        }
    }

    /// The theme's background and text, to paint over the terminal's own.
    pub fn canvas(self) -> Option<(Color, Color)> {
        let paint = |(r, g, b)| Color::Rgb(r, g, b);
        let (background, text) = (self.background?, self.canvas_text?);
        Some((paint(background), paint(text)))
    }

    /// The theme's background as the terminal is told it, under the conditions of
    /// [`Theme::canvas`].
    pub fn canvas_rgb(self) -> Option<(u8, u8, u8)> {
        self.canvas_text?;
        self.background
    }

    /// Why the theme's background is not painted although `tui.background` asks for it.
    pub fn unpainted(self) -> Option<Unpainted> {
        self.unpainted
    }

    #[cfg(test)]
    fn styles_ptr(self) -> *const Styles {
        self.styles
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

    /// The colour of the links of the notes, which the factory button takes while the view is
    /// on; the accent if the theme gives the links none.
    pub fn link_color(self) -> Color {
        self.markdown()
            .link_text
            .fg
            .unwrap_or_else(|| self.accent())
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
        self.darkened_by(color, fg, 0.78)
    }

    /// `color` as [`Self::darkened`] has it but by a lighter share, for what the draft of a
    /// new task leaves around it: the list stays in sight.
    pub fn draft_dimmed(self, color: Color, fg: bool) -> Color {
        self.darkened_by(color, fg, 0.45)
    }

    /// `color` by `amount` of the way to the terminal's background.
    fn darkened_by(self, color: Color, fg: bool, amount: f32) -> Color {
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
        self.toward_background(rgb, amount)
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

    /// Background of the selected row of a list in a popup: the popup's own colour
    /// moved toward white (dark) or black (light) by the step that takes the list's selection
    /// off the background, so it stands out from the popup as that one does from the list.
    /// A popup whose colour has no RGB (a terminal colour of a user theme), or one where the
    /// 256 colours have no other colour that near, takes the list's.
    pub fn popup_selection_bg(self) -> Color {
        let popup = self.popup();
        let Some(rgb) = color_rgb(popup) else {
            return self.selection_bg();
        };
        let target = if self.light { 0.0 } else { 255.0 };
        let amount = self.styles.surfaces.selection.amount;
        let [r, g, b] = rgb.channels();
        let step = |c: u8| mix(c, target, amount);
        let selected = self.fit(Color::Rgb(step(r), step(g), step(b)));
        if selected == popup {
            return self.selection_bg();
        }
        selected
    }

    /// Background and weight of the selected row of a list in a popup.
    pub fn popup_selection(self) -> Style {
        Style::new()
            .bg(self.popup_selection_bg())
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
    /// with it, never the terminal's own `black` and `white`, which it turns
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

    /// The style of the mark and the name of a stage, and whether its mark blinks, from the
    /// project's definition of it (ADRs 0112 and 0137): the colour the theme gives its
    /// tone or, with no tone, its own, the light one on a light terminal when it has one. A
    /// stage with no definition (`Unknown`, or one the project no longer has) is drawn plain
    /// and steady. The colours stay in `mono`, like those of the labels.
    pub fn stage(self, def: Option<&StageDef>) -> (Style, bool) {
        let Some(def) = def else {
            return (Style::new(), false);
        };
        if let Some(tone) = def.tone {
            let color = self.tone_color(tone);
            return (Style::new().fg(color), def.blink);
        }
        let rgb = match def.color_light {
            Some(light) if self.light => light,
            _ => def.color,
        };
        (Style::new().fg(self.rgb_color(rgb)), def.blink)
    }

    /// The colour the theme gives `tone` on this terminal (ADR 0137).
    pub fn tone_color(self, tone: StageTone) -> Color {
        self.fit(self.styles.tones.get(tone))
    }

    /// The colour the theme gives `tone` as an [`Rgb`], whatever the terminal can show: its
    /// hex when the theme gives one, else the colour of the tone for this background.
    pub fn tone_rgb(self, tone: StageTone) -> Rgb {
        match self.styles.tones.get(tone) {
            Color::Rgb(r, g, b) => Rgb::new(r, g, b),
            _ => {
                let pair = tone_colors(tone);
                if self.light { pair.light } else { pair.dark }
            }
        }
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

/// What a terminal answers when asked for its colours (see `runtime/terminal_colours.rs`).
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

#[cfg(test)]
mod tests {
    use super::*;

    const SELECTION: f32 = 0.14;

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

    fn stage_def(extra: &serde_json::Value) -> StageDef {
        let mut def = serde_json::json!({ "id": "qa", "color": "ff0000" });
        def.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        serde_json::from_value(def).unwrap()
    }

    #[test]
    fn a_tone_is_an_rgb_of_the_theme_or_of_the_background() {
        let themed = load_theme("extends = \"default\"\n[tones]\nblue = \"#445566\"\n");
        let theme = Theme::for_terminal(Theme::new(false, false), &themed, Background::Terminal);
        // The hex of the theme, even where the terminal shows the nearest of 256.
        assert_eq!(theme.tone_rgb(StageTone::Blue), Rgb::new(0x44, 0x55, 0x66));
        let plain = Theme::new(false, true);
        let light = Theme::new(true, true);
        for tone in StageTone::ANSI {
            let pair = tone_colors(tone);
            assert_eq!(plain.tone_rgb(tone), pair.dark);
            assert_eq!(light.tone_rgb(tone), pair.light);
        }
    }

    #[test]
    fn a_role_stage_follows_the_theme_palette() {
        let red = load_theme("extends = \"default\"\n[palette]\naccent = \"#112233\"\n");
        let theme = Theme::for_terminal(Theme::new(false, true), &red, Background::Terminal);
        let planning = stage_def(&serde_json::json!({ "tone": "accent" }));
        assert_eq!(
            theme.stage(Some(&planning)).0.fg,
            Some(Color::Rgb(0x11, 0x22, 0x33))
        );
        // An ANSI tone is the theme's `[tones]` entry, which a theme can change.
        let themed = load_theme("extends = \"default\"\n[tones]\nblue = \"#445566\"\n");
        let theme = Theme::for_terminal(Theme::new(false, true), &themed, Background::Terminal);
        let open = stage_def(&serde_json::json!({ "tone": "blue" }));
        assert_eq!(
            theme.stage(Some(&open)).0.fg,
            Some(Color::Rgb(0x44, 0x55, 0x66))
        );
        // Without truecolor a hex tone is the nearest of the 256.
        let plain = Theme::for_terminal(Theme::new(false, false), &themed, Background::Terminal);
        assert!(matches!(
            plain.stage(Some(&open)).0.fg,
            Some(Color::Indexed(_))
        ));
    }

    #[test]
    fn a_theme_without_tones_paints_roles_with_its_own_palette() {
        let own = load_theme(
            "[palette]\naccent = \"#010203\"\ntext = \"reset\"\ndim = \"darkgray\"\ndanger = \"#040506\"\n\
             warning = \"#070809\"\nsuccess = \"#0a0b0c\"\nglow = [1, 2, 3, 4, 5]\n\
             [surfaces.selection]\namount = 0.1\nfallback_256 = 1\n\
             [surfaces.highlight]\namount = 0.1\nfallback_256 = 1\n\
             [surfaces.pill]\namount = 0.1\nfallback_256 = 1\n\
             [surfaces.pill_faint]\namount = 0.1\nfallback_256 = 1\n\
             [surfaces.pill_done]\namount = 0.1\nfallback_256 = 1\nfallback_fg = 1\n\
             [surfaces.separator]\namount = 0.1\nfallback_256 = 1\n\
             [surfaces.comment_selected]\namount = 0.1\nfallback_256 = 1\n\
             [markdown]\nheading = { bold = true }\nurl = { fg = 1 }\ntask_link = { fg = 1 }\n\
             link_text = { fg = 1 }\nlink_url = { fg = 1 }\nrule = { fg = 1 }\nquote = { fg = 1 }\n\
             list_marker = { fg = 1 }\nhtml = { fg = 1 }\nchecklist_done = { fg = 1 }\n\
             table_border = { fg = 1 }\ntable_header = { bold = true }\ncode = { fg = 1 }\n",
        );
        let theme = Theme::for_terminal(Theme::new(false, true), &own, Background::Terminal);
        for (tone, rgb) in [
            ("accent", (1, 2, 3)),
            ("danger", (4, 5, 6)),
            ("warning", (7, 8, 9)),
            ("success", (10, 11, 12)),
        ] {
            let def = stage_def(&serde_json::json!({ "tone": tone }));
            let (r, g, b) = rgb;
            assert_eq!(
                theme.stage(Some(&def)).0.fg,
                Some(Color::Rgb(r, g, b)),
                "{tone}"
            );
        }
    }

    #[test]
    fn mono_keeps_stage_colours() {
        let mono = crate::theme::load(None, crate::theme::Source::Name("mono")).unwrap();
        let theme = Theme::for_terminal(Theme::new(false, true), &mono, Background::Terminal);
        for (tone, hex) in [
            ("accent", (0x5f, 0xff, 0xff)),
            ("danger", (0xff, 0x87, 0x87)),
            ("warning", (0xff, 0xff, 0x00)),
            ("success", (0x00, 0xd7, 0x5f)),
        ] {
            let def = stage_def(&serde_json::json!({ "tone": tone }));
            let (r, g, b) = hex;
            assert_eq!(
                theme.stage(Some(&def)).0.fg,
                Some(Color::Rgb(r, g, b)),
                "{tone}"
            );
        }
        let light = Theme::for_terminal(Theme::new(true, true), &mono, Background::Terminal);
        let def = stage_def(&serde_json::json!({ "tone": "accent" }));
        assert_eq!(
            light.stage(Some(&def)).0.fg,
            Some(Color::Rgb(0, 0x87, 0x87))
        );
    }

    #[test]
    fn a_hex_stage_ignores_the_theme() {
        let red = load_theme(
            "extends = \"default\"\n[palette]\naccent = \"red\"\n[tones]\nblue = \"#445566\"\n",
        );
        let theme = Theme::for_terminal(Theme::new(false, true), &red, Background::Terminal);
        let def = stage_def(&serde_json::json!({ "color": "123456", "color_light": "654321" }));
        assert_eq!(
            theme.stage(Some(&def)).0.fg,
            Some(Color::Rgb(0x12, 0x34, 0x56))
        );
        let light = Theme::for_terminal(Theme::new(true, true), &red, Background::Terminal);
        assert_eq!(
            light.stage(Some(&def)).0.fg,
            Some(Color::Rgb(0x65, 0x43, 0x21))
        );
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
            Color::Rgb(67, 68, 73)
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
                (
                    theme.selection_bg(),
                    if light { 0.12..=0.16 } else { 0.14..=0.18 },
                ),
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
                    assert!(
                        f - n >= 0.035,
                        "{:?} is too close to {:?}",
                        pair[1],
                        pair[0]
                    );
                }
            }
        }
    }

    #[test]
    fn the_selection_stands_out_from_the_background() {
        for (light, bg) in [(false, DARK), (true, LIGHT)] {
            let theme = Theme::new(light, true).with_background(bg);
            for share in shares(light, bg, theme.selection_bg()) {
                assert!(share >= if light { 0.12 } else { 0.08 }, "{share}");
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
    fn the_selection_differs_from_the_popup() {
        for (light, bg) in [(false, DARK), (true, LIGHT)] {
            let theme = Theme::new(light, true).with_background(bg);
            let popup = shares(light, bg, theme.popup());
            let selection = shares(light, bg, theme.selection_bg());
            // Rounding to whole channel values costs up to half a percent.
            let gap = if light { 0.0 } else { 0.035 };
            for (p, s) in popup.into_iter().zip(selection) {
                assert!(s - p >= gap, "selection {s} too close to the popup {p}");
            }
        }
        for light in [false, true] {
            let theme = Theme::new(light, false);
            assert_ne!(theme.selection_bg(), theme.popup());
        }
    }

    /// How far `to` is from `from`, as a share of the way from `from` toward white (dark) or
    /// black (light), channel by channel.
    fn step(light: bool, from: Color, to: Color) -> [f32; 3] {
        let (from, to) = (color_rgb(from).unwrap(), color_rgb(to).unwrap());
        let (from, to) = (from.channels(), to.channels());
        std::array::from_fn(|i| {
            let room = if light { from[i] } else { 255 - from[i] };
            let moved = to[i].abs_diff(from[i]);
            f32::from(moved) / f32::from(room.max(1))
        })
    }

    #[test]
    fn the_selection_of_a_popup_stands_out_from_it_as_the_list_s_from_the_background() {
        use crate::theme::{Source, list, load};
        for entry in list(None).unwrap() {
            let loaded = load(None, Source::Name(&entry.name)).unwrap();
            for light in [false, true] {
                let bg = if light { LIGHT } else { DARK };
                let told = Theme::new(light, true).with_background(bg);
                for background in Background::ALL {
                    let theme = Theme::for_terminal(told, &loaded, background);
                    let (popup, selected) = (theme.popup(), theme.popup_selection_bg());
                    let amount = theme.styles.surfaces.selection.amount;
                    for share in step(theme.light, popup, selected) {
                        // Rounding to whole channel values costs up to half a point.
                        assert!(share >= amount - 0.02, "{}: {share}", entry.name);
                    }
                }
            }
        }
    }

    #[test]
    fn without_a_background_the_selection_of_a_popup_still_differs_from_it() {
        use crate::theme::{Source, list, load};
        for entry in list(None).unwrap() {
            let loaded = load(None, Source::Name(&entry.name)).unwrap();
            // From the fixed colours, in 256 colours too.
            for (light, truecolor) in [(false, true), (false, false), (true, true), (true, false)] {
                let detected = Theme::new(light, truecolor);
                let theme = Theme::for_terminal(detected, &loaded, Background::Terminal);
                assert_ne!(theme.popup_selection_bg(), theme.popup(), "{}", entry.name);
            }
        }
    }

    #[test]
    fn a_popup_of_a_terminal_colour_takes_the_list_s_selection() {
        let named = load_theme(
            "extends = \"default\"\n[surfaces.popup]\namount = 0.1\nfallback_256 = \"darkgray\"\n",
        );
        let theme = Theme::for_terminal(Theme::new(false, false), &named, Background::Terminal);
        assert_eq!(theme.popup(), Color::DarkGray);
        // `DarkGray` has xterm's RGB, so it still moves off it.
        assert_ne!(theme.popup_selection_bg(), theme.popup());
        let reset = load_theme(
            "extends = \"default\"\n[surfaces.popup]\namount = 0.1\nfallback_256 = \"reset\"\n",
        );
        let theme = Theme::for_terminal(Theme::new(false, false), &reset, Background::Terminal);
        assert_eq!(theme.popup_selection_bg(), theme.selection_bg());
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
                let theme = Theme::for_terminal(
                    Theme::new(light, truecolor),
                    &loaded,
                    Background::Terminal,
                );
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

    fn load_theme(text: &str) -> Loaded {
        let dir = std::env::temp_dir().join(format!("nudo-restyle-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("t.toml"), text).unwrap();
        let loaded = crate::theme::load(Some(&dir), crate::theme::Source::Name("t")).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        loaded
    }

    const OWN: &str =
        "extends = \"default\"\n[background]\ncolor = \"#1e1e2e\"\ntext = \"#cdd6f4\"\n";
    const OWN_LIGHT: &str =
        "extends = \"default\"\n[background]\ncolor = \"#eff1f5\"\ntext = \"#4c4f69\"\n";

    #[test]
    fn the_terminals_background_keeps_what_the_terminal_told() {
        let red = load_theme("extends = \"default\"\n[palette]\naccent = \"red\"\n");
        let theme = Theme::new(true, true).with_background((1, 2, 3));
        let drawn = Theme::for_terminal(theme, &red, Background::Terminal);
        assert_eq!(drawn.accent(), Color::Red);
        assert!(drawn.light);
        assert!(drawn.truecolor);
        assert_eq!(drawn.background, Some((1, 2, 3)));
        assert_eq!((drawn.canvas(), drawn.unpainted()), (None, None));
        // The same styles again: the same copy.
        let again = Theme::for_terminal(theme, &red.clone(), Background::Terminal);
        assert!(std::ptr::eq(again.styles_ptr(), drawn.styles_ptr()));
    }

    #[test]
    fn the_themes_background_replaces_the_terminals_with_truecolor() {
        let own = load_theme(OWN);
        // A light terminal: the theme's dark background wins, with its mode and its text.
        let detected = Theme::new(true, true).with_background((250, 250, 250));
        let theme = Theme::for_terminal(detected, &own, Background::Theme);
        assert!(!theme.is_light());
        assert_eq!(theme.background, Some((0x1e, 0x1e, 0x2e)));
        assert_eq!(
            theme.canvas(),
            Some((Color::Rgb(0x1e, 0x1e, 0x2e), Color::Rgb(0xcd, 0xd6, 0xf4)))
        );
        assert_eq!(theme.unpainted(), None);
        assert_eq!(theme.styles.surfaces, own.styles(false).surfaces);
        assert_eq!(theme.styles.palette.dim, Color::Rgb(0x8f, 0x8f, 0x97));
        // Surfaces are moved off the theme's background, not the terminal's.
        assert_ne!(theme.popup(), detected.popup());
        // A light background gives the light mode, even on a dark terminal.
        let light = load_theme(OWN_LIGHT);
        let theme = Theme::for_terminal(Theme::new(false, true), &light, Background::Theme);
        assert!(theme.is_light());
    }

    #[test]
    fn the_theme_background_is_ignored_without_truecolor_or_a_background_of_its_own() {
        let own = load_theme(OWN);
        let terminal = Theme::new(false, false).with_background((5, 5, 5));
        let theme = Theme::for_terminal(terminal, &own, Background::Theme);
        assert_eq!(theme.canvas(), None);
        assert_eq!(theme.unpainted(), Some(Unpainted::NoTruecolor));
        assert_eq!(theme.background, Some((5, 5, 5)));
        let none = load_theme("extends = \"default\"\n");
        let terminal = Theme::new(false, true).with_background((5, 5, 5));
        let theme = Theme::for_terminal(terminal, &none, Background::Theme);
        assert_eq!(theme.canvas(), None);
        assert_eq!(theme.unpainted(), Some(Unpainted::NoOwn));
        assert_eq!(theme.background, Some((5, 5, 5)));
        // Neither is a note when the terminal's background was asked for.
        let theme = Theme::for_terminal(terminal, &none, Background::Terminal);
        assert_eq!(theme.unpainted(), None);
    }

    #[test]
    fn a_background_without_text_gets_black_or_white_by_contrast() {
        let own = load_theme("extends = \"default\"\n[background]\ncolor = \"#101010\"\n");
        let theme = Theme::for_terminal(Theme::new(false, true), &own, Background::Theme);
        assert_eq!(
            theme.canvas(),
            Some((Color::Rgb(16, 16, 16), Color::Rgb(255, 255, 255)))
        );
    }

    /// The APCA contrast of `color` on `background`.
    fn contrast(color: Color, background: (u8, u8, u8)) -> f64 {
        let (r, g, b) = background;
        let text = color_rgb(color).unwrap_or_else(|| panic!("{color:?} has no RGB"));
        nudo_core::color::apca_contrast(text, Rgb::new(r, g, b)).abs()
    }

    #[test]
    fn darkgray_is_halfway_from_the_terminal_s_known_background() {
        let default = load_theme("extends = \"default\"\n");
        for bg in [
            (0, 0, 0),
            (0x1e, 0x1e, 0x1e),
            (0x28, 0x2c, 0x34),
            (0x00, 0x2b, 0x36),
            (0x15, 0x20, 0x26),
            (255, 255, 255),
            (0xfd, 0xf6, 0xe3),
        ] {
            let light = bg.0 > 128;
            let detected = Theme::new(light, true).with_background(bg);
            let theme = Theme::for_terminal(detected, &default, Background::Terminal);
            let dim = contrast(theme.dim_color(), bg);
            assert!(dim >= 30.0, "{bg:?}: {dim}");
            assert!(dim < contrast(theme.soft_text(), bg), "{bg:?}");
            // Markdown that says `fg = "dim"` takes it too.
            assert_eq!(theme.markdown().rule.fg, Some(theme.dim_color()));
            // The other terminal colours stay the terminal's.
            assert_eq!(theme.danger(), Color::Red);
        }
        let on_black = Theme::new(false, true).with_background((0, 0, 0));
        let theme = Theme::for_terminal(on_black, &default, Background::Terminal);
        assert_eq!(theme.dim_color(), Color::Rgb(128, 128, 128));
        let unknown = Theme::for_terminal(Theme::new(false, true), &default, Background::Terminal);
        assert_eq!(unknown.dim_color(), Color::DarkGray);
    }

    #[test]
    fn darkgray_without_truecolor_is_the_nearest_of_the_256() {
        let default = load_theme("extends = \"default\"\n");
        let detected = Theme::new(false, false).with_background((0, 0, 0));
        let theme = Theme::for_terminal(detected, &default, Background::Terminal);
        assert!(matches!(theme.dim_color(), Color::Indexed(i) if i >= 16));
    }

    /// The colours of the text `styles` draws: its palette, the markdown and syntax that set
    /// one, and the stages' tones.
    fn text_colours(styles: &Styles) -> Vec<Color> {
        let p = styles.palette;
        let (m, s) = (styles.markdown, styles.syntax);
        let styled = [
            m.heading, m.rule, m.code, s.comment, s.keyword, s.function, s.string, s.number,
            s.r#type,
        ];
        let mut colours = vec![p.accent, p.dim, p.danger, p.warning, p.success];
        colours.extend(styled.iter().filter_map(|style| style.fg));
        // The stages' tones, the roles that follow the palette among them.
        let roles = [
            StageTone::Accent,
            StageTone::Success,
            StageTone::Warning,
            StageTone::Danger,
        ];
        let tones = StageTone::PICKABLE.into_iter().chain(roles);
        colours.extend(tones.map(|tone| styles.tones.get(tone)));
        colours
    }

    /// `name` drawn on its own background, if it has one, in the mode `light` asks for.
    fn painted(name: &str, light: bool) -> Option<(Theme, (u8, u8, u8))> {
        use crate::theme::{Source, load};
        let loaded = load(None, Source::Name(name)).unwrap();
        let theme = Theme::for_terminal(Theme::new(light, true), &loaded, Background::Theme);
        Some((theme, theme.canvas_rgb()?))
    }

    #[test]
    fn a_painted_theme_draws_no_terminal_colour_and_reads_on_its_background() {
        let names = crate::theme::list(None)
            .unwrap()
            .into_iter()
            .map(|e| e.name);
        for name in names {
            for (theme, bg) in [false, true].into_iter().filter_map(|l| painted(&name, l)) {
                for colour in text_colours(theme.styles) {
                    assert_eq!(ansi_index(colour), None, "{name}: {colour:?}");
                }
                assert!(
                    contrast(theme.styles.palette.dim, bg) >= 30.0,
                    "{name}: dim"
                );
            }
        }
    }

    #[test]
    fn the_default_theme_s_terminal_colours_read_on_its_background() {
        // The catalogue's own RGB colours are its sheet's (ADR 0132); `default`'s come from
        // the terminal's names, which the painting turns into its tones.
        for (theme, bg) in [false, true]
            .into_iter()
            .filter_map(|l| painted("default", l))
        {
            let p = theme.styles.palette;
            for (role, colour) in [("danger", p.danger), ("warning", p.warning)] {
                let lc = contrast(colour, bg);
                assert!(lc >= 45.0, "{role} {lc}");
            }
        }
    }

    #[test]
    fn the_interner_returns_one_copy_per_distinct_styles() {
        let interner = Interner::new();
        let (a, b) = (default_styles(false), default_styles(true));
        let first = interner.get(a);
        assert!(std::ptr::eq(first, interner.get(a)));
        assert_eq!(interner.len(), 1);
        let second = interner.get(b);
        assert!(!std::ptr::eq(first, second));
        for _ in 0..5 {
            interner.get(a);
            interner.get(b);
        }
        assert_eq!(interner.len(), 2);
    }

    #[test]
    fn switching_between_themes_takes_the_copies_it_had() {
        let (own, light) = (load_theme(OWN), load_theme(OWN_LIGHT));
        let theme = Theme::new(false, true);
        // The interner is shared with every test, so its size says nothing here: the
        // copies of a switch are the same ones every time.
        let switch = || {
            let mut copies = Vec::new();
            for loaded in [&own, &light] {
                for background in Background::ALL {
                    copies.push(Theme::for_terminal(theme, loaded, background).styles_ptr());
                }
            }
            copies
        };
        let first = switch();
        for _ in 0..10 {
            assert_eq!(switch(), first);
        }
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
    fn the_draft_dims_less_than_a_popup_and_more_than_nothing() {
        let theme = Theme::new(false, true).with_background((0, 0, 0));
        let color = Color::Rgb(200, 100, 50);
        let dimmed = theme.draft_dimmed(color, true);
        assert_eq!(dimmed, Color::Rgb(110, 55, 28));
        assert_ne!(dimmed, color);
        assert_ne!(dimmed, theme.darkened(color, true));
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
        // The default popup's fixed colors are 0.12 off these.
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
        // With the terminal's background, 0.12 of the way toward white on a dark one and
        // toward black on a light one.
        let told = Theme::new(false, true).with_background((0, 0, 0));
        assert_eq!(told.popup(), Color::Rgb(31, 31, 31));
        let told = Theme::new(true, true).with_background((250, 250, 250));
        assert_eq!(told.popup(), Color::Rgb(220, 220, 220));
        // Without it, the theme's fixed colors.
        assert_eq!(Theme::new(false, true).popup(), Color::Rgb(58, 59, 64));
        assert_eq!(Theme::new(true, true).popup(), Color::Rgb(220, 220, 220));
        assert_eq!(Theme::new(false, false).popup(), Color::Indexed(237));
    }
}
