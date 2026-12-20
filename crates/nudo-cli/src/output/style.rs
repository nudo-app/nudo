//! The colours of the CLI's text output: a [`Style`] paints text by role (`accent`,
//! `danger`, `warning`, `success`, `stage`) with the colours of the configured theme
//! (`tui.theme`), in the light or the dark variant that suits the terminal's background.
//!
//! It is hand-written ANSI, not ratatui: the output is line based, goes to pipes and the
//! scrollback and has no fixed width. Without a terminal, with `NO_COLOR` or with
//! `--json`, a style paints nothing and every method returns its text as it is.

use std::io::IsTerminal;

use nudo_core::model::{Label, StageDef, StageTone};
use nudo_core::text::escape_line;
use ratatui::style::Color;

use crate::client_settings::Config;
use crate::terminal_colours::{self, Answer};
use crate::theme::{self, Styles};

/// Symbols the commands put before a line. Plain Unicode, so they need no colour to be read.
#[allow(dead_code, reason = "used by the commands that follow in this series")]
pub(crate) mod symbols {
    /// Done, or went well.
    pub(crate) const CHECK: &str = "✓";
    /// Moved up, or became more urgent.
    pub(crate) const UP: &str = "↑";
    /// Failed, or was removed.
    pub(crate) const CROSS: &str = "✗";
}

/// What a style paints with.
#[derive(Clone, Copy, Debug)]
struct Colours {
    styles: Styles,
    /// The terminal shows 24-bit colour; otherwise the nearest of the 256.
    truecolor: bool,
    /// The terminal has a light background, so a stage's own light colour applies.
    light: bool,
}

/// Paints text for a terminal, or leaves it as it is.
#[derive(Clone, Debug)]
pub struct Style {
    colours: Option<Colours>,
}

impl Style {
    /// The style of this run: coloured with the theme the config names when stdout is a
    /// terminal, there is no `NO_COLOR` and the output is not `--json`; plain otherwise.
    ///
    /// Only when it is going to paint, it asks the terminal for its background (at most
    /// 300 ms) to take the theme's light or dark variant; a terminal that does not answer
    /// gets the dark one.
    pub fn detect(config: &Config, json: bool) -> Self {
        Self::detect_with(config, json, true)
    }

    /// [`Style::detect`] without asking the terminal, which always gets the dark variant:
    /// for the TUI, which asks by itself and owns the terminal.
    pub fn detect_without_asking(config: &Config, json: bool) -> Self {
        Self::detect_with(config, json, false)
    }

    /// The style of what goes to stderr (errors), which can come before the config loads or
    /// when it does not parse: coloured when stderr is a terminal, there is no `NO_COLOR` and the
    /// output is not `--json`,
    /// with the theme `config` names or, without one, the default theme. It never asks the
    /// terminal for its background, so a failure does not wait for it: the dark variant.
    pub(crate) fn detect_stderr(config: Option<&Config>, json: bool) -> Self {
        let no_color = std::env::var_os("NO_COLOR").is_some();
        Self::resolve(
            config,
            paints(std::io::stderr().is_terminal(), no_color, json),
            false,
        )
    }

    fn detect_with(config: &Config, json: bool, ask: bool) -> Self {
        let no_color = std::env::var_os("NO_COLOR").is_some();
        Self::resolve(
            Some(config),
            paints(std::io::stdout().is_terminal(), no_color, json),
            ask,
        )
    }

    /// The style for a stream that `paint`s or not, with the theme of `config` if there is one.
    fn resolve(config: Option<&Config>, paint: bool, ask: bool) -> Self {
        if !paint {
            return Self { colours: None };
        }
        let light = ask
            && matches!(
                terminal_colours::ask_terminal(),
                Answer::Colours { light: true, .. }
            );
        let dir = theme::user_dir();
        // A theme that does not load is the TUI's to report; here the default one stands in.
        let styles = config
            .and_then(|config| {
                theme::load(dir.as_deref(), theme::Source::Name(config.tui_theme())).ok()
            })
            .map_or_else(
                || *theme::default_styles(light),
                |loaded| *loaded.styles(light),
            );
        let mut style = Self::themed(&styles, terminal_colours::truecolor());
        if let Some(colours) = style.colours.as_mut() {
            colours.light = light;
        }
        style
    }

    /// A style that paints with `styles`, in 24-bit colour when `truecolor` and otherwise
    /// in the 256-colour palette. Tests pass a fixed palette, never the terminal's.
    pub(crate) fn themed(styles: &Styles, truecolor: bool) -> Self {
        Self {
            colours: Some(Colours {
                styles: *styles,
                truecolor,
                light: false,
            }),
        }
    }

    /// A style that paints nothing: the one of a value that is given its style later.
    pub(crate) fn unpainted() -> Self {
        Self { colours: None }
    }

    /// No colours, for tests that compare text.
    #[cfg(test)]
    pub(crate) fn plain() -> Self {
        Self::unpainted()
    }

    /// The default dark theme in 256 colours, for tests of what the output looked like
    /// before it had a theme.
    #[cfg(test)]
    pub(crate) fn coloured() -> Self {
        Self::themed(theme::default_styles(false), false)
    }

    /// Whether this style paints.
    pub(crate) fn is_colour(&self) -> bool {
        self.colours.is_some()
    }

    pub(super) fn paint(&self, ansi: &str, text: &str) -> String {
        if self.colours.is_some() {
            format!("\x1b[{ansi}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    pub fn bold(&self, text: &str) -> String {
        self.paint("1", text)
    }

    pub fn dim(&self, text: &str) -> String {
        self.paint("2", text)
    }

    /// `text` in the theme's accent colour.
    #[allow(dead_code, reason = "used by the commands that follow in this series")]
    pub(crate) fn accent(&self, text: &str) -> String {
        self.role(text, |s| s.palette.accent)
    }

    /// `text` in the colour of what went wrong or is overdue.
    #[allow(dead_code, reason = "used by the commands that follow in this series")]
    pub(crate) fn danger(&self, text: &str) -> String {
        self.role(text, |s| s.palette.danger)
    }

    /// `text` in the colour of what needs a look, such as a due date of today.
    #[allow(dead_code, reason = "used by the commands that follow in this series")]
    pub(crate) fn warning(&self, text: &str) -> String {
        self.role(text, |s| s.palette.warning)
    }

    /// `text` in the colour of what is done or went well.
    #[allow(dead_code, reason = "used by the commands that follow in this series")]
    pub(crate) fn success(&self, text: &str) -> String {
        self.role(text, |s| s.palette.success)
    }

    /// `text` in the colour of a stage's `tone`.
    #[allow(dead_code, reason = "used by the commands that follow in this series")]
    pub(crate) fn stage(&self, tone: StageTone, text: &str) -> String {
        self.role(text, |s| s.tones.get(tone))
    }

    /// `text` in the colour a project's stage `def` has: that of its tone in the theme or,
    /// with no tone, its own (the light one on a light terminal when it has one). Unpainted
    /// for a stage with no definition.
    pub(crate) fn stage_def(&self, def: Option<&StageDef>, text: &str) -> String {
        let (Some(def), Some(colours)) = (def, self.colours) else {
            return text.to_string();
        };
        if let Some(tone) = def.tone {
            return self.stage(tone, text);
        }
        let rgb = match def.color_light {
            Some(light) if colours.light => light,
            _ => def.color,
        };
        let [r, g, b] = rgb.channels();
        let ansi = if colours.truecolor {
            format!("38;2;{r};{g};{b}")
        } else {
            format!("38;5;{}", theme::nearest_256(rgb))
        };
        self.paint(&ansi, text)
    }

    /// `text` in the colour `pick` takes from the theme: unpainted when the style does not
    /// paint or the colour is the terminal's own (`Reset`).
    fn role(&self, text: &str, pick: impl FnOnce(&Styles) -> Color) -> String {
        let Some(colours) = self.colours else {
            return text.to_string();
        };
        match foreground(pick(&colours.styles), colours.truecolor) {
            Some(ansi) => self.paint(&ansi, text),
            None => text.to_string(),
        }
    }

    /// The SGR parameters that set `color` as the foreground, or as the background with
    /// `background`; `None` without colour, or for the terminal's own (`Reset`).
    pub(crate) fn colour_params(&self, color: Color, background: bool) -> Option<String> {
        let colours = self.colours?;
        let fg = foreground(color, colours.truecolor)?;
        Some(if !background {
            fg
        } else if let Some(rest) = fg.strip_prefix("38;") {
            format!("48;{rest}")
        } else {
            // A named colour: 30-37 and 90-97 become 40-47 and 100-107.
            fg.parse::<u8>().map_or(fg, |n| (n + 10).to_string())
        })
    }

    /// `md` as Markdown lines no wider than `width`, with the colours of this style's theme;
    /// `None` when the style does not paint.
    pub(crate) fn markdown(
        &self,
        md: &str,
        width: usize,
    ) -> Option<Vec<ratatui::text::Line<'static>>> {
        let colours = self.colours?;
        Some(crate::tui::markdown_lines(
            md,
            width,
            &colours.styles,
            colours.light,
            colours.truecolor,
        ))
    }

    /// `line`, a confirmation that a command changed something, with a ✓ before it when this
    /// style paints; as it is otherwise, so the plain text of a pipe or a script never changes.
    pub(crate) fn confirm(&self, line: &str) -> String {
        if self.is_colour() {
            format!("{} {line}", self.success(symbols::CHECK))
        } else {
            line.to_string()
        }
    }

    /// `line`, which says an update is available, with a ↑ before it when this style paints.
    pub(crate) fn update_available(&self, line: &str) -> String {
        if self.is_colour() {
            format!("{} {line}", self.warning(symbols::UP))
        } else {
            line.to_string()
        }
    }

    /// The mark of a completed task: the default theme's dark `success`, in the 256-colour
    /// palette. The commands that already use it keep that colour until they take the
    /// configured one with [`Style::success`]. Unpainted if the theme's colour has no RGB value.
    pub(crate) fn done(&self, text: &str) -> String {
        if !self.is_colour() {
            return text.to_string();
        }
        let success = theme::default_styles(false).palette.success;
        match theme::color_rgb(success) {
            Some(rgb) => self.paint(&format!("38;5;{}", theme::nearest_256(rgb)), text),
            None => text.to_string(),
        }
    }

    /// A label's name as a pill in its color, with the text color that contrasts with it;
    /// in brackets without colors. Both take the name's width plus two.
    pub(super) fn label(&self, label: &Label) -> String {
        let name = escape_line(&label.name);
        if !self.is_colour() {
            return format!("[{name}]");
        }
        let [r, g, b] = label.color.channels();
        let [fr, fg, fb] = nudo_core::color::text_color(label.color).channels();
        self.paint(
            &format!("38;2;{fr};{fg};{fb};48;2;{r};{g};{b}"),
            &format!(" {name} "),
        )
    }
}

/// Whether stdout gets colour: a terminal, no `NO_COLOR` and no `--json`.
fn paints(stdout_is_terminal: bool, no_color: bool, json: bool) -> bool {
    stdout_is_terminal && !no_color && !json
}

/// The SGR parameters that set `color` as the foreground: the terminal's own palette for
/// the 16 named colours, 24-bit RGB with `truecolor` and the nearest of the 256 otherwise.
/// `None` for `Reset`, the terminal's own colour.
fn foreground(color: Color, truecolor: bool) -> Option<String> {
    if let Some(index) = theme::ansi_index(color) {
        return Some(if index < 8 {
            format!("{}", 30 + index)
        } else {
            format!("{}", 90 + index - 8)
        });
    }
    let rgb = theme::color_rgb(color)?;
    let [r, g, b] = rgb.channels();
    Some(if truecolor {
        format!("38;2;{r};{g};{b}")
    } else {
        format!("38;5;{}", theme::nearest_256(rgb))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dark(truecolor: bool) -> Style {
        Style::themed(theme::default_styles(false), truecolor)
    }

    #[test]
    fn a_plain_style_returns_every_text_as_it_is() {
        let style = Style::plain();
        for text in [
            style.bold("a"),
            style.dim("a"),
            style.accent("a"),
            style.danger("a"),
            style.warning("a"),
            style.success("a"),
            style.stage(StageTone::Blue, "a"),
        ] {
            assert_eq!(text, "a");
        }
    }

    #[test]
    fn colour_needs_a_terminal_and_neither_no_color_nor_json() {
        assert!(paints(true, false, false));
        assert!(!paints(false, false, false));
        assert!(!paints(true, true, false));
        assert!(!paints(true, false, true));
    }

    #[test]
    fn the_roles_paint_in_256_colours_without_truecolor() {
        insta::assert_snapshot!(roles(&dark(false)));
    }

    #[test]
    fn the_roles_paint_in_24_bit_colour_with_truecolor() {
        insta::assert_snapshot!(roles(&dark(true)));
    }

    #[test]
    fn the_light_variant_has_its_own_colours() {
        let light = Style::themed(theme::default_styles(true), true);
        assert_ne!(light.accent("a"), dark(true).accent("a"));
        insta::assert_snapshot!(roles(&light));
    }

    #[test]
    fn the_colour_of_the_terminal_itself_is_not_painted() {
        assert_eq!(foreground(Color::Reset, true), None);
        assert_eq!(foreground(Color::Red, true).as_deref(), Some("31"));
        assert_eq!(foreground(Color::LightBlue, false).as_deref(), Some("94"));
        assert_eq!(
            foreground(Color::Rgb(1, 2, 3), true).as_deref(),
            Some("38;2;1;2;3")
        );
    }

    #[test]
    fn the_done_mark_is_the_dark_success_of_the_default_theme() {
        assert_eq!(Style::coloured().done("◉"), "\x1b[38;5;41m◉\x1b[0m");
        assert_eq!(Style::plain().done("◉"), "◉");
    }

    #[test]
    fn a_confirmation_gets_a_check_only_when_painting() {
        assert_eq!(
            Style::plain().confirm("Deleted ab12 title"),
            "Deleted ab12 title"
        );
        assert_eq!(
            dark(false).confirm("Deleted ab12 title"),
            "\x1b[38;5;41m✓\x1b[0m Deleted ab12 title"
        );
        assert_eq!(Style::plain().update_available("v2 is out"), "v2 is out");
        assert_eq!(
            dark(false).update_available("v2 is out"),
            format!("{} v2 is out", dark(false).warning("↑"))
        );
    }

    #[test]
    fn a_stream_paints_only_when_it_is_a_terminal_and_needs_no_config() {
        assert!(!Style::resolve(None, false, false).is_colour());
        // Without a config the default theme stands in.
        let style = Style::resolve(None, true, false);
        assert!(style.is_colour());
        assert!(style.danger("a").starts_with("\x1b["));
    }

    /// Each role and symbol on its own line, the sample the review of this part prints.
    fn roles(style: &Style) -> String {
        [
            style.bold("bold"),
            style.dim("dim"),
            style.accent("accent"),
            style.danger(&format!("{} danger", symbols::CROSS)),
            style.warning(&format!("{} warning", symbols::UP)),
            style.success(&format!("{} success", symbols::CHECK)),
            style.stage(StageTone::Blue, "stage blue"),
            style.stage(StageTone::Orange, "stage orange"),
        ]
        .join("\n")
        .replace('\x1b', "␛")
    }
}
