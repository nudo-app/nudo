//! The theme file as written: what a TOML file may say, before it is resolved for a mode.

use nudo_core::model::Rgb;
use ratatui::style::Color;
use serde::de::{self, DeserializeOwned};
use serde::{Deserialize, Deserializer};

/// A colour as written: a terminal colour, or the name of a `[palette]` entry (only where a
/// style may use one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Colour {
    Direct(Color),
    Palette(PaletteKey),
}

/// The entries of `[palette]` a style can name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum PaletteKey {
    Accent,
    Text,
    Dim,
    Danger,
    Warning,
    Success,
}

/// The kind of value a [`Modal`] holds, for the error that says what was expected.
pub(super) trait Described {
    const WHAT: &'static str;
}

impl Described for f32 {
    const WHAT: &'static str = "a fraction";
}

impl Described for Colour {
    const WHAT: &'static str = "a colour";
}

/// A value that may differ with the terminal's background: `x`, or `{ dark = x, light = y }`.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Modal<T> {
    Both(T),
    Pair { dark: T, light: T },
}

impl<T> Modal<T> {
    pub(super) fn pick(&self, light: bool) -> &T {
        match self {
            Self::Both(value) => value,
            Self::Pair { dark, light: l } => {
                if light {
                    l
                } else {
                    dark
                }
            }
        }
    }
}

impl<'de, T: DeserializeOwned + Described> Deserialize<'de> for Modal<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let expected = |detail: &dyn std::fmt::Display| {
            de::Error::custom(format!(
                "expected {} or {{ dark = ..., light = ... }}: {detail}",
                T::WHAT
            ))
        };
        let value = toml::Value::deserialize(deserializer)?;
        let is_pair = matches!(&value, toml::Value::Table(t) if t.contains_key("dark") || t.contains_key("light"));
        if !is_pair {
            return T::deserialize(value)
                .map(Self::Both)
                .map_err(|e| expected(&e));
        }
        let toml::Value::Table(mut table) = value else {
            unreachable!("a pair is a table");
        };
        let mut mode = |name: &str| {
            let value = table
                .remove(name)
                .ok_or_else(|| expected(&format!("`{name}` is missing")))?;
            T::deserialize(value).map_err(|e| expected(&e))
        };
        let (dark, light) = (mode("dark")?, mode("light")?);
        if let Some(extra) = table.keys().next() {
            return Err(expected(&format!("unknown key `{extra}`")));
        }
        Ok(Self::Pair { dark, light })
    }
}

impl<'de> Deserialize<'de> for Colour {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match toml::Value::deserialize(deserializer)? {
            toml::Value::String(name) => parse_colour(&name).map_err(de::Error::custom),
            toml::Value::Integer(index) => u8::try_from(index)
                .map(|i| Self::Direct(Color::Indexed(i)))
                .map_err(|_| de::Error::custom(format!("colour index {index} is not in 0..=255"))),
            other => Err(de::Error::custom(format!(
                "expected a colour (a name, an index or \"#rrggbb\"), found {}",
                other.type_str()
            ))),
        }
    }
}

fn parse_colour(name: &str) -> Result<Colour, String> {
    let direct = |color| Ok(Colour::Direct(color));
    match name.to_ascii_lowercase().as_str() {
        "reset" => direct(Color::Reset),
        "black" => direct(Color::Black),
        "red" => direct(Color::Red),
        "green" => direct(Color::Green),
        "yellow" => direct(Color::Yellow),
        "blue" => direct(Color::Blue),
        "magenta" => direct(Color::Magenta),
        "cyan" => direct(Color::Cyan),
        "gray" => direct(Color::Gray),
        "darkgray" => direct(Color::DarkGray),
        "lightred" => direct(Color::LightRed),
        "lightgreen" => direct(Color::LightGreen),
        "lightyellow" => direct(Color::LightYellow),
        "lightblue" => direct(Color::LightBlue),
        "lightmagenta" => direct(Color::LightMagenta),
        "lightcyan" => direct(Color::LightCyan),
        "white" => direct(Color::White),
        "accent" => Ok(Colour::Palette(PaletteKey::Accent)),
        "text" => Ok(Colour::Palette(PaletteKey::Text)),
        "dim" => Ok(Colour::Palette(PaletteKey::Dim)),
        "danger" => Ok(Colour::Palette(PaletteKey::Danger)),
        "warning" => Ok(Colour::Palette(PaletteKey::Warning)),
        "success" => Ok(Colour::Palette(PaletteKey::Success)),
        hex => parse_hex(hex).ok_or_else(|| format!("unknown colour `{name}`")),
    }
}

/// `#rrggbb` as a colour.
fn parse_hex(text: &str) -> Option<Colour> {
    let digits = text.strip_prefix('#').filter(|d| d.len() == 6)?;
    let channel = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    Some(Colour::Direct(Color::Rgb(
        channel(0)?,
        channel(2)?,
        channel(4)?,
    )))
}

/// The glow of the logo: five indices of the 256-colour palette.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(transparent)]
pub(super) struct Glow(pub [u8; super::GLOW_LEN]);

impl Described for Glow {
    const WHAT: &'static str = "five colour indices";
}

/// A style as written.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct StyleSpec {
    pub fg: Option<Colour>,
    pub bg: Option<Colour>,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub underlined: bool,
}

impl Described for StyleSpec {
    const WHAT: &'static str = "a style";
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub(super) struct ThemeFile {
    /// The name of the theme this one builds on.
    pub extends: Option<String>,
    pub palette: PaletteFile,
    /// The background the theme was drawn on (ADR 0132), which `tui.background = "theme"`
    /// paints (ADR 0133).
    pub background: Option<BackgroundFile>,
    pub surfaces: SurfacesFile,
    pub markdown: MarkdownFile,
    pub syntax: SyntaxFile,
    pub tones: TonesFile,
    /// The stages are a project's now (ADR 0112): a theme that still has the table is read and
    /// the table is ignored.
    #[allow(dead_code, reason = "read only to be ignored")]
    pub stages: Option<serde::de::IgnoredAny>,
}

/// A colour written as `"#rrggbb"`, and nothing else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hex(pub Rgb);

impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        match parse_hex(&text) {
            Some(Colour::Direct(Color::Rgb(r, g, b))) => Ok(Self(Rgb::new(r, g, b))),
            _ => Err(de::Error::custom(format!(
                "expected a colour as \"#rrggbb\", found `{text}`"
            ))),
        }
    }
}

/// `[background]`: the background of the terminal the theme was drawn for, and the colour of
/// the text on it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct BackgroundFile {
    pub color: Option<Hex>,
    pub text: Option<Hex>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PaletteFile {
    pub accent: Option<Modal<Colour>>,
    pub text: Option<Modal<Colour>>,
    pub dim: Option<Modal<Colour>>,
    pub danger: Option<Modal<Colour>>,
    pub warning: Option<Modal<Colour>>,
    pub success: Option<Modal<Colour>>,
    /// Accepted and ignored: the text of a pill is black or white by contrast (ADR 0075),
    /// and themes written before that still set this.
    pub on_alert: Option<Modal<Colour>>,
    pub glow: Option<Modal<Glow>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SurfacesFile {
    pub selection: Option<SurfaceFile>,
    pub highlight: Option<SurfaceFile>,
    pub pill: Option<SurfaceFile>,
    pub pill_faint: Option<SurfaceFile>,
    pub pill_done: Option<SurfaceFile>,
    pub separator: Option<SurfaceFile>,
    pub comment_selected: Option<SurfaceFile>,
    pub popup: Option<SurfaceFile>,
    /// Accepted and ignored: the byline of a comment is no longer on a band (ADR 0077), and
    /// themes written before that still set this.
    pub comment_header: Option<SurfaceFile>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SurfaceFile {
    pub amount: Option<Modal<f32>>,
    pub fallback: Option<Modal<Colour>>,
    pub fallback_256: Option<Modal<Colour>>,
    pub fallback_fg: Option<Modal<Colour>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MarkdownFile {
    pub heading: Option<Modal<StyleSpec>>,
    pub url: Option<Modal<StyleSpec>>,
    pub task_link: Option<Modal<StyleSpec>>,
    pub link_text: Option<Modal<StyleSpec>>,
    pub link_url: Option<Modal<StyleSpec>>,
    pub rule: Option<Modal<StyleSpec>>,
    pub quote: Option<Modal<StyleSpec>>,
    pub list_marker: Option<Modal<StyleSpec>>,
    pub html: Option<Modal<StyleSpec>>,
    pub checklist_done: Option<Modal<StyleSpec>>,
    pub table_border: Option<Modal<StyleSpec>>,
    pub table_header: Option<Modal<StyleSpec>>,
    pub code: Option<Modal<StyleSpec>>,
}

/// The styles of the tokens of the code blocks that name a language; every key is optional.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SyntaxFile {
    pub comment: Option<Modal<StyleSpec>>,
    pub keyword: Option<Modal<StyleSpec>>,
    pub function: Option<Modal<StyleSpec>>,
    pub variable: Option<Modal<StyleSpec>>,
    pub string: Option<Modal<StyleSpec>>,
    pub number: Option<Modal<StyleSpec>>,
    #[serde(rename = "type")]
    pub r#type: Option<Modal<StyleSpec>>,
    pub operator: Option<Modal<StyleSpec>>,
    pub punctuation: Option<Modal<StyleSpec>>,
}

/// `[tones]`: the colour of each tone a stage can have (ADR 0137), an ANSI one, a mixed one
/// (ADR 0146) or a role of the theme. A key may name a `[palette]` colour (`accent = "accent"`), which then follows the
/// theme's own.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TonesFile {
    pub red: Option<Modal<Colour>>,
    pub green: Option<Modal<Colour>>,
    pub yellow: Option<Modal<Colour>>,
    pub blue: Option<Modal<Colour>>,
    pub magenta: Option<Modal<Colour>>,
    pub cyan: Option<Modal<Colour>>,
    pub orange: Option<Modal<Colour>>,
    pub lime: Option<Modal<Colour>>,
    pub teal: Option<Modal<Colour>>,
    pub azure: Option<Modal<Colour>>,
    pub violet: Option<Modal<Colour>>,
    pub pink: Option<Modal<Colour>>,
    pub bright_red: Option<Modal<Colour>>,
    pub bright_green: Option<Modal<Colour>>,
    pub bright_yellow: Option<Modal<Colour>>,
    pub bright_blue: Option<Modal<Colour>>,
    pub bright_magenta: Option<Modal<Colour>>,
    pub bright_cyan: Option<Modal<Colour>>,
    pub accent: Option<Modal<Colour>>,
    pub success: Option<Modal<Colour>>,
    pub warning: Option<Modal<Colour>>,
    pub danger: Option<Modal<Colour>>,
}

/// `child`'s value for every key it sets, `parent`'s for the rest.
macro_rules! overlay {
    ($parent:ident, $child:ident, $table:ident { $($key:ident),* $(,)? }) => {
        $table { $($key: $child.$key.or($parent.$key)),* }
    };
}

impl TonesFile {
    /// `parent`'s tones with every key `child` sets laid over them.
    fn under(p: Self, c: Self) -> Self {
        overlay!(
            p,
            c,
            TonesFile {
                red,
                green,
                yellow,
                blue,
                magenta,
                cyan,
                orange,
                lime,
                teal,
                azure,
                violet,
                pink,
                bright_red,
                bright_green,
                bright_yellow,
                bright_blue,
                bright_magenta,
                bright_cyan,
                accent,
                success,
                warning,
                danger
            }
        )
    }
}

impl ThemeFile {
    /// This theme with every key `child` sets laid over it. A key is a colour, a style or a
    /// field of a surface; a value, a `{ dark, light }` pair included, replaces the parent's whole.
    pub(super) fn under(self, child: Self) -> Self {
        let (p, c) = (self.palette, child.palette);
        let palette = overlay!(
            p,
            c,
            PaletteFile {
                accent,
                text,
                dim,
                danger,
                warning,
                success,
                on_alert,
                glow
            }
        );
        let (p, c) = (self.markdown, child.markdown);
        let markdown = overlay!(
            p,
            c,
            MarkdownFile {
                heading,
                url,
                task_link,
                link_text,
                link_url,
                rule,
                quote,
                list_marker,
                html,
                checklist_done,
                table_border,
                table_header,
                code
            }
        );
        let (p, c) = (self.syntax, child.syntax);
        let syntax = overlay!(
            p,
            c,
            SyntaxFile {
                comment,
                keyword,
                function,
                variable,
                string,
                number,
                r#type,
                operator,
                punctuation
            }
        );
        let tones = TonesFile::under(self.tones, child.tones);
        let (p, c) = (self.surfaces, child.surfaces);
        let surfaces = SurfacesFile {
            selection: SurfaceFile::under(p.selection, c.selection),
            highlight: SurfaceFile::under(p.highlight, c.highlight),
            pill: SurfaceFile::under(p.pill, c.pill),
            pill_faint: SurfaceFile::under(p.pill_faint, c.pill_faint),
            pill_done: SurfaceFile::under(p.pill_done, c.pill_done),
            separator: SurfaceFile::under(p.separator, c.separator),
            comment_selected: SurfaceFile::under(p.comment_selected, c.comment_selected),
            popup: SurfaceFile::under(p.popup, c.popup),
            comment_header: SurfaceFile::under(p.comment_header, c.comment_header),
        };
        let background = match (self.background, child.background) {
            (Some(p), Some(c)) => Some(overlay!(p, c, BackgroundFile { color, text })),
            (p, c) => c.or(p),
        };
        Self {
            extends: None,
            palette,
            background,
            surfaces,
            markdown,
            syntax,
            tones,
            stages: None,
        }
    }
}

impl SurfaceFile {
    fn under(parent: Option<Self>, child: Option<Self>) -> Option<Self> {
        match (parent, child) {
            (Some(p), Some(c)) => Some(overlay!(
                p,
                c,
                SurfaceFile {
                    amount,
                    fallback,
                    fallback_256,
                    fallback_fg
                }
            )),
            (p, c) => c.or(p),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colours(text: &str) -> Result<Modal<Colour>, toml::de::Error> {
        #[derive(Deserialize)]
        struct Wrap {
            v: Modal<Colour>,
        }
        toml::from_str::<Wrap>(text).map(|w| w.v)
    }

    #[test]
    fn a_colour_is_a_name_an_index_or_a_hex() {
        let one = |text: &str| *colours(text).unwrap().pick(false);
        assert_eq!(one("v = 'cyan'"), Colour::Direct(Color::Cyan));
        assert_eq!(one("v = 'DarkGray'"), Colour::Direct(Color::DarkGray));
        assert_eq!(one("v = 'reset'"), Colour::Direct(Color::Reset));
        assert_eq!(one("v = 238"), Colour::Direct(Color::Indexed(238)));
        assert_eq!(
            one("v = '#3a3f4a'"),
            Colour::Direct(Color::Rgb(0x3a, 0x3f, 0x4a))
        );
        assert_eq!(one("v = 'dim'"), Colour::Palette(PaletteKey::Dim));
    }

    #[test]
    fn a_pair_picks_its_mode() {
        let pair = colours("v = { dark = 'red', light = 'blue' }").unwrap();
        assert_eq!(*pair.pick(false), Colour::Direct(Color::Red));
        assert_eq!(*pair.pick(true), Colour::Direct(Color::Blue));
    }

    #[test]
    fn a_bad_value_says_what_was_expected() {
        for text in [
            "v = 'nope'",
            "v = 256",
            "v = true",
            "v = { dark = 'red' }",
            "v = { dark = 'red', light = 'blue', other = 1 }",
            "v = '#12345'",
        ] {
            let error = colours(text).unwrap_err().to_string();
            assert!(
                error.contains("expected a colour or { dark"),
                "{text}: {error}"
            );
        }
    }

    #[test]
    fn a_theme_that_still_has_stages_is_read_and_they_are_ignored() {
        let file: ThemeFile =
            toml::from_str("[stages]\nwip = { fg = 75, blink = true }\nci = 3\nanything = 'goes'")
                .unwrap();
        assert!(file.stages.is_some());
    }
}
