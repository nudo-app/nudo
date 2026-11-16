//! The theme file as written: what a TOML file may say, before it is resolved for a mode.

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
    OnAlert,
}

/// The kind of value a [`Modal`] holds, for the error that says what was expected.
pub(super) trait Described {
    const WHAT: &'static str;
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
        "on_alert" => Ok(Colour::Palette(PaletteKey::OnAlert)),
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

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub(super) struct ThemeFile {
    pub palette: PaletteFile,
    pub surfaces: SurfacesFile,
    pub markdown: MarkdownFile,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PaletteFile {
    pub accent: Option<Modal<Colour>>,
    pub text: Option<Modal<Colour>>,
    pub dim: Option<Modal<Colour>>,
    pub danger: Option<Modal<Colour>>,
    pub warning: Option<Modal<Colour>>,
    pub success: Option<Modal<Colour>>,
    pub on_alert: Option<Modal<Colour>>,
    pub glow: Option<Modal<Glow>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SurfacesFile {
    pub selection: Option<SurfaceFile>,
    pub highlight: Option<SurfaceFile>,
    pub code: Option<SurfaceFile>,
    pub pill: Option<SurfaceFile>,
    pub pill_faint: Option<SurfaceFile>,
    pub pill_done: Option<SurfaceFile>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SurfaceFile {
    pub amount: Option<f32>,
    pub fallback: Option<Modal<Colour>>,
    pub fallback_256: Option<Modal<Colour>>,
    pub fallback_fg: Option<Modal<Colour>>,
}

#[derive(Debug, Default, Deserialize)]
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
}
