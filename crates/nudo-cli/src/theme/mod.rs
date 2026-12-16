//! The colours and styles of the TUI as a theme (ADR 0045): the format of the theme file, its
//! parser, its resolution for a light or a dark terminal and the embedded default theme.
//! Nothing outside this module and `tui::shared::theme` names a colour; each label's own
//! colour is the one exception, since it is data, not theme.

mod catalog;
mod file;
mod list;
mod load;
mod resolve;

use std::sync::OnceLock;

use nudo_core::model::{Rgb, StageTone};
use ratatui::style::{Color, Style};

use file::ThemeFile;
pub use list::{Entry, list};
pub use load::{Canvas, Loaded, Source, load, user_dir};

/// The embedded default theme.
pub(crate) const DEFAULT: &str = include_str!("default.toml");

/// The embedded themes written by hand.
const BASE: &[(&str, &str)] = &[("default", DEFAULT), ("mono", include_str!("mono.toml"))];

/// The embedded themes, by name and text: `default` and `mono`, then the catalog's (ADR 0132).
fn embedded() -> impl Iterator<Item = (&'static str, &'static str)> + Clone {
    BASE.iter().chain(catalog::CATALOG).copied()
}

/// Steps the logo's glow lasts.
pub const GLOW_LEN: usize = 5;

/// A theme resolved for a light or a dark terminal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Styles {
    pub palette: Palette,
    pub surfaces: Surfaces,
    pub markdown: Markdown,
    pub syntax: Syntax,
    pub tones: Tones,
}

/// The colour of each tone a stage can have (ADR 0137, 0146): the 18 pickable ones in the
/// order of [`StageTone::PICKABLE`], then the roles `accent`, `success`, `warning` and `danger`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tones([Color; 22]);

impl Tones {
    /// The same tones, each colour changed by `f`.
    pub fn map(self, f: impl Fn(Color) -> Color) -> Self {
        Self(self.0.map(f))
    }

    /// The colour of `tone`.
    pub fn get(&self, tone: StageTone) -> Color {
        let index = match tone {
            StageTone::Red => 0,
            StageTone::Green => 1,
            StageTone::Yellow => 2,
            StageTone::Blue => 3,
            StageTone::Magenta => 4,
            StageTone::Cyan => 5,
            StageTone::Orange => 6,
            StageTone::Lime => 7,
            StageTone::Teal => 8,
            StageTone::Azure => 9,
            StageTone::Violet => 10,
            StageTone::Pink => 11,
            StageTone::BrightRed => 12,
            StageTone::BrightGreen => 13,
            StageTone::BrightYellow => 14,
            StageTone::BrightBlue => 15,
            StageTone::BrightMagenta => 16,
            StageTone::BrightCyan => 17,
            StageTone::Accent => 18,
            StageTone::Success => 19,
            StageTone::Warning => 20,
            StageTone::Danger => 21,
        };
        self.0[index]
    }
}

/// The colours the TUI is drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub accent: Color,
    /// The terminal's own foreground by default, the one open task titles use.
    pub text: Color,
    pub dim: Color,
    pub danger: Color,
    pub warning: Color,
    pub success: Color,
    /// Glow of the logo's pen, brightest first, as indices of the 256-colour palette.
    pub glow: [u8; GLOW_LEN],
}

/// A background a shade off the terminal's own, and what stands in for it when the terminal
/// did not tell its background or does not show 24-bit colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// How far it moves from the terminal's background toward white (dark backgrounds) or
    /// black (light ones), as a fraction of the way.
    pub amount: f32,
    /// With 24-bit colour but no background to move from.
    pub fallback: Option<Color>,
    /// Without 24-bit colour; also used with it when there is no `fallback`.
    pub fallback_256: Option<Color>,
    /// The text of a pill without a surface.
    pub fallback_fg: Option<Color>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surfaces {
    pub selection: Surface,
    pub highlight: Surface,
    pub pill: Surface,
    pub pill_faint: Surface,
    pub pill_done: Surface,
    /// The dashed rule between tasks in the comfortable density: a colour, not a background.
    pub separator: Surface,
    /// The background of the highlighted comment in the detail.
    pub comment_selected: Surface,
    /// The background of the popups and of the footer's band.
    pub popup: Surface,
}

impl Surfaces {
    /// Every surface with the name of its `[surfaces.<name>]` table. It destructures the
    /// struct, so a new surface does not compile until it is added here.
    #[cfg(test)]
    pub(crate) fn named(&self) -> [(&'static str, Surface); 8] {
        let Self {
            selection,
            highlight,
            pill,
            pill_faint,
            pill_done,
            separator,
            comment_selected,
            popup,
        } = *self;
        [
            ("selection", selection),
            ("highlight", highlight),
            ("pill", pill),
            ("pill_faint", pill_faint),
            ("pill_done", pill_done),
            ("separator", separator),
            ("comment_selected", comment_selected),
            ("popup", popup),
        ]
    }
}

/// The styles of the markdown of notes and comments, and of its tables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Markdown {
    pub heading: Style,
    pub url: Style,
    pub task_link: Style,
    pub link_text: Style,
    pub link_url: Style,
    pub rule: Style,
    pub quote: Style,
    pub list_marker: Style,
    pub html: Style,
    pub checklist_done: Style,
    pub table_border: Style,
    pub table_header: Style,
    /// The code of the notes, inline or in a block: a colour of its own, with no
    /// background.
    pub code: Style,
}

/// The styles of the tokens of the code blocks that name a language (ADR 0056). A key the
/// theme leaves out is `markdown.code`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Syntax {
    pub comment: Style,
    pub keyword: Style,
    pub function: Style,
    pub variable: Style,
    pub string: Style,
    pub number: Style,
    pub r#type: Style,
    pub operator: Style,
    pub punctuation: Style,
}

impl Syntax {
    /// The same styles, each one changed by `f`.
    pub fn map(self, f: impl Fn(Style) -> Style) -> Self {
        Self {
            comment: f(self.comment),
            keyword: f(self.keyword),
            function: f(self.function),
            variable: f(self.variable),
            string: f(self.string),
            number: f(self.number),
            r#type: f(self.r#type),
            operator: f(self.operator),
            punctuation: f(self.punctuation),
        }
    }
}

impl Markdown {
    /// The same styles, each one changed by `f`.
    pub fn map(self, f: impl Fn(Style) -> Style) -> Self {
        Self {
            heading: f(self.heading),
            url: f(self.url),
            task_link: f(self.task_link),
            link_text: f(self.link_text),
            link_url: f(self.link_url),
            rule: f(self.rule),
            quote: f(self.quote),
            list_marker: f(self.list_marker),
            html: f(self.html),
            checklist_done: f(self.checklist_done),
            table_border: f(self.table_border),
            table_header: f(self.table_header),
            code: f(self.code),
        }
    }
}

/// Parses the text of a theme file.
fn parse(text: &str) -> Result<ThemeFile, toml::de::Error> {
    toml::from_str(text)
}

/// The embedded default theme for a light or a dark terminal, parsed once.
pub fn default_styles(light: bool) -> &'static Styles {
    static DARK: OnceLock<Styles> = OnceLock::new();
    static LIGHT: OnceLock<Styles> = OnceLock::new();
    let cell = if light { &LIGHT } else { &DARK };
    cell.get_or_init(|| {
        let file = parse(DEFAULT).unwrap_or_else(|e| panic!("default theme: {e}"));
        resolve::resolve(&file, light).unwrap_or_else(|e| panic!("default theme: {e}"))
    })
}

/// `c` moved `amount` (0 to 1) of the way toward `target`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "rounded and clamped to 0..=255 just before the cast"
)]
pub(crate) fn mix(c: u8, target: f32, amount: f32) -> u8 {
    let c = f32::from(c);
    (c + (target - c) * amount).round().clamp(0.0, 255.0) as u8
}

/// The levels of each channel in the 6×6×6 color cube of the 256-color palette (16–231).
const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// The color a terminal shows for `index` in the 256-color palette, as far as it is known:
/// the standard xterm values for the first 16, which terminals do show their own way, and
/// the exact ones of the color cube and the gray ramp.
fn xterm_rgb(index: u8) -> Rgb {
    const BASE: [[u8; 3]; 16] = [
        [0, 0, 0],
        [205, 0, 0],
        [0, 205, 0],
        [205, 205, 0],
        [0, 0, 238],
        [205, 0, 205],
        [0, 205, 205],
        [229, 229, 229],
        [127, 127, 127],
        [255, 0, 0],
        [0, 255, 0],
        [255, 255, 0],
        [92, 92, 255],
        [255, 0, 255],
        [0, 255, 255],
        [255, 255, 255],
    ];
    let [r, g, b] = match index {
        0..=15 => BASE[usize::from(index)],
        16..=231 => {
            let cube = index - 16;
            [cube / 36, cube / 6 % 6, cube % 6].map(|i| CUBE_LEVELS[usize::from(i)])
        }
        232..=255 => [8 + 10 * (index - 232); 3],
    };
    Rgb::new(r, g, b)
}

/// The RGB a color is shown as, as far as it is known: the exact one of `Rgb` and of the
/// indices of the color cube and the gray ramp, the standard xterm one of the 16 named colors
/// and of the first 16 indices. `None` for `Reset`, which is the terminal's own.
pub fn color_rgb(color: Color) -> Option<Rgb> {
    match color {
        Color::Reset => None,
        Color::Rgb(r, g, b) => Some(Rgb::new(r, g, b)),
        Color::Indexed(index) => Some(xterm_rgb(index)),
        named => ansi_index(named).map(xterm_rgb),
    }
}

/// The index (0 to 15) of one of the 16 colours the terminal shows its own way, named or
/// indexed; `None` for any other.
pub fn ansi_index(color: Color) -> Option<u8> {
    Some(match color {
        Color::Black => 0,
        Color::Red => 1,
        Color::Green => 2,
        Color::Yellow => 3,
        Color::Blue => 4,
        Color::Magenta => 5,
        Color::Cyan => 6,
        Color::Gray => 7,
        Color::DarkGray => 8,
        Color::LightRed => 9,
        Color::LightGreen => 10,
        Color::LightYellow => 11,
        Color::LightBlue => 12,
        Color::LightMagenta => 13,
        Color::LightCyan => 14,
        Color::White => 15,
        Color::Indexed(index) if index < 16 => index,
        _ => return None,
    })
}

/// The color of the 256-color palette closest to `rgb`: the nearest of the color cube
/// (16–231) or of the gray ramp (232–255), by squared distance. The first 16 are left
/// out, since every terminal shows them its own way.
pub fn nearest_256(rgb: Rgb) -> u8 {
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
    use ratatui::style::Modifier;

    #[test]
    fn a_standalone_theme_without_the_popup_surface_takes_the_default_one() {
        let section = "[surfaces.popup]\namount = 0.12\nfallback = { dark = \"#3a3b40\", light = \"#dcdcdc\" }\nfallback_256 = { dark = 237, light = 253 }\n";
        assert!(
            DEFAULT.contains(section),
            "the default theme sets the popup surface"
        );
        let older = DEFAULT.replace(section, "");
        let file = parse(&older).expect("the default theme without the popup surface parses");
        for light in [false, true] {
            let styles = resolve::resolve(&file, light).expect("it still resolves");
            assert_eq!(
                styles.surfaces.popup.amount,
                default_styles(light).surfaces.popup.amount
            );
        }
    }

    #[test]
    fn the_skill_carries_the_default_theme_as_it_is() {
        assert_eq!(
            include_str!("../../../../skills/nudo/default-theme.toml"),
            DEFAULT,
            "copy crates/nudo-cli/src/theme/default.toml to skills/nudo/default-theme.toml"
        );
    }

    /// The surfaces of the default theme, written out as [`expected`] does.
    fn expected_surfaces(light: bool) -> Surfaces {
        fn pick<T>(light: bool, dark: T, lt: T) -> T {
            if light { lt } else { dark }
        }
        let surface = |amount, fallback, fallback_256, fallback_fg| Surface {
            amount,
            fallback,
            fallback_256,
            fallback_fg,
        };
        let idx = |d, l| Some(Color::Indexed(pick(light, d, l)));
        Surfaces {
            selection: surface(
                pick(light, 0.16, 0.14),
                Some(pick(
                    light,
                    Color::Rgb(67, 68, 73),
                    Color::Rgb(218, 222, 230),
                )),
                idx(238, 252),
                None,
            ),
            highlight: surface(
                0.20,
                Some(pick(
                    light,
                    Color::Rgb(28, 62, 78),
                    Color::Rgb(255, 240, 190),
                )),
                idx(23, 229),
                None,
            ),
            pill: surface(0.34, None, Some(Color::Gray), None),
            pill_faint: surface(0.26, None, Some(Color::DarkGray), None),
            pill_done: surface(pick(light, 0.06, 0.08), None, idx(236, 254), idx(244, 245)),
            separator: surface(0.18, None, idx(238, 252), None),
            comment_selected: surface(
                0.04,
                Some(pick(
                    light,
                    Color::Rgb(44, 48, 56),
                    Color::Rgb(232, 235, 240),
                )),
                idx(237, 254),
                None,
            ),
            popup: surface(
                0.12,
                Some(pick(
                    light,
                    Color::Rgb(58, 59, 64),
                    Color::Rgb(220, 220, 220),
                )),
                idx(237, 253),
                None,
            ),
        }
    }

    /// Today's values, written out, so a change to `default.toml` is a visible change.
    fn expected(light: bool) -> Styles {
        fn pick<T>(light: bool, dark: T, lt: T) -> T {
            if light { lt } else { dark }
        }
        let dim = Color::DarkGray;
        let accent = pick(
            light,
            Color::Rgb(0xbb, 0xdd, 0x3a),
            Color::Rgb(0x5f, 0x7a, 0x00),
        );
        let link = pick(
            light,
            Color::Rgb(0x02, 0xd7, 0xce),
            Color::Rgb(0x00, 0x80, 0x7a),
        );
        let code = Style::new().fg(pick(
            light,
            Color::Rgb(177, 185, 249),
            Color::Rgb(87, 105, 247),
        ));
        let success = pick(light, Color::Rgb(0, 0xd7, 0x5f), Color::Rgb(0, 0xaf, 0));
        Styles {
            palette: Palette {
                accent,
                text: Color::Reset,
                dim,
                danger: Color::Red,
                warning: Color::Yellow,
                success,
                glow: pick(light, [231, 230, 229, 192, 149], [22, 28, 34, 70, 64]),
            },
            surfaces: expected_surfaces(light),
            markdown: Markdown {
                heading: Style::new().fg(accent).add_modifier(Modifier::BOLD),
                url: Style::new().fg(link).add_modifier(Modifier::UNDERLINED),
                task_link: Style::new().fg(link).add_modifier(Modifier::UNDERLINED),
                link_text: Style::new().fg(link),
                link_url: Style::new().fg(dim).add_modifier(Modifier::UNDERLINED),
                rule: Style::new().fg(dim),
                quote: Style::new().fg(dim),
                list_marker: Style::new().fg(dim),
                html: Style::new().fg(dim),
                checklist_done: Style::new().fg(pick(
                    light,
                    Color::Rgb(0, 0xd7, 0x5f),
                    Color::Rgb(0, 0xaf, 0),
                )),
                table_border: Style::new().fg(dim),
                table_header: Style::new().add_modifier(Modifier::BOLD),
                code,
            },
            syntax: Syntax {
                comment: Style::new().fg(dim),
                keyword: Style::new().fg(Color::Blue),
                function: Style::new().fg(accent),
                // Left out of the theme: drawn as `markdown.code`.
                variable: code,
                string: Style::new().fg(Color::Green),
                number: Style::new().fg(Color::Yellow),
                r#type: Style::new().fg(Color::LightMagenta),
                operator: Style::new().fg(Color::LightRed),
                punctuation: code,
            },
            tones: expected_tones(light),
        }
    }

    /// The 18 pairs of the core, then the four roles, which are the palette's own.
    fn expected_tones(light: bool) -> Tones {
        let colours = nudo_core::color::TONE_COLORS.map(|pair| {
            let [r, g, b] = if light { pair.light } else { pair.dark }.channels();
            Color::Rgb(r, g, b)
        });
        let palette = [
            if light {
                Color::Rgb(0x5f, 0x7a, 0x00)
            } else {
                Color::Rgb(0xbb, 0xdd, 0x3a)
            },
            if light {
                Color::Rgb(0, 0xaf, 0)
            } else {
                Color::Rgb(0, 0xd7, 0x5f)
            },
            Color::Yellow,
            Color::Red,
        ];
        Tones(std::array::from_fn(|i| {
            if i < 18 { colours[i] } else { palette[i - 18] }
        }))
    }

    #[test]
    fn default_tones_are_the_core_pairs() {
        for light in [false, true] {
            let tones = default_styles(light).tones;
            for (tone, pair) in StageTone::PICKABLE
                .into_iter()
                .zip(nudo_core::color::TONE_COLORS)
            {
                let [r, g, b] = if light { pair.light } else { pair.dark }.channels();
                assert_eq!(
                    tones.get(tone),
                    Color::Rgb(r, g, b),
                    "{tone} light: {light}"
                );
            }
            // A role is the colour of the palette, so a theme's own palette is followed.
            let palette = default_styles(light).palette;
            assert_eq!(tones.get(StageTone::Accent), palette.accent);
            assert_eq!(tones.get(StageTone::Success), palette.success);
            assert_eq!(tones.get(StageTone::Warning), palette.warning);
            assert_eq!(tones.get(StageTone::Danger), palette.danger);
        }
    }

    #[test]
    fn the_default_theme_gives_todays_values() {
        for light in [false, true] {
            assert_eq!(*default_styles(light), expected(light), "light: {light}");
        }
    }

    #[test]
    fn the_embedded_theme_is_complete_and_strict() {
        // Every key is set: resolving would fail otherwise.
        let file = parse(DEFAULT).unwrap();
        assert!(resolve::resolve(&file, false).is_ok());
        let typo = DEFAULT.replace("\naccent = ", "\nacent = ");
        let error = parse(&typo).unwrap_err().to_string();
        assert!(error.contains("unknown field `acent`"), "{error}");
        let missing = parse("[palette]\naccent = \"cyan\"").unwrap();
        let error = resolve::resolve(&missing, false).unwrap_err();
        assert!(error.contains("palette.text"), "{error}");
    }

    #[test]
    fn a_syntax_key_the_theme_leaves_out_is_the_code_style() {
        let bare = DEFAULT.split("[syntax]").next().unwrap();
        let styles = resolve::resolve(&parse(bare).unwrap(), false).unwrap();
        assert_eq!(styles.syntax.keyword, styles.markdown.code);
        assert_eq!(styles.syntax.comment, styles.markdown.code);
    }

    #[test]
    fn the_syntax_table_is_closed() {
        let error = parse("[syntax]\nkeyword = { fg = \"red\" }\nkeywrd = { fg = \"red\" }\n")
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown field `keywrd`"), "{error}");
    }

    #[test]
    fn a_theme_with_the_old_code_band_does_not_load() {
        // The band of the code is gone: the code has a colour of its own (ADR 0055).
        let text = "extends = \"default\"\n[surfaces.code]\namount = 0.08\n";
        let error = parse(text).unwrap_err().to_string();
        assert!(error.contains("unknown field `code`"), "{error}");
    }

    #[test]
    fn a_style_can_name_a_palette_colour_and_a_pair() {
        let text = DEFAULT.replace(
            "rule = { fg = \"dim\" }",
            "rule = { dark = { fg = \"danger\" }, light = { fg = 4, italic = true } }",
        );
        let file = parse(&text).unwrap();
        let dark = resolve::resolve(&file, false).unwrap();
        let light = resolve::resolve(&file, true).unwrap();
        assert_eq!(dark.markdown.rule, Style::new().fg(Color::Red));
        assert_eq!(
            light.markdown.rule,
            Style::new()
                .fg(Color::Indexed(4))
                .add_modifier(Modifier::ITALIC)
        );
    }

    #[test]
    fn a_palette_entry_cannot_name_another() {
        let text = DEFAULT.replace(
            "success = { dark = \"#00d75f\", light = \"#00af00\" }",
            "success = \"dim\"",
        );
        let error = resolve::resolve(&parse(&text).unwrap(), false).unwrap_err();
        assert!(error.contains("palette.success"), "{error}");
    }

    #[test]
    fn a_surface_needs_a_fallback() {
        let text = DEFAULT.replace("fallback_256 = \"gray\"\n", "");
        let error = resolve::resolve(&parse(&text).unwrap(), false).unwrap_err();
        assert!(error.contains("surfaces.pill"), "{error}");
    }

    #[test]
    fn every_surface_but_the_popup_is_required_by_its_key() {
        let file = parse(DEFAULT).unwrap();
        let resolved = resolve::resolve(&file, false).unwrap();
        for (name, _) in resolved.surfaces.named() {
            if name == "popup" {
                continue;
            }
            let header = format!("[surfaces.{name}]\n");
            let start = DEFAULT
                .find(&header)
                .unwrap_or_else(|| panic!("{name} table"));
            let end = DEFAULT[start..]
                .find("\n\n")
                .map_or(DEFAULT.len(), |at| start + at + 2);
            let without = format!("{}{}", &DEFAULT[..start], &DEFAULT[end..]);
            let error = match parse(&without) {
                Ok(file) => resolve::resolve(&file, false).unwrap_err(),
                Err(e) => e.to_string(),
            };
            assert!(
                error.contains(&format!("surfaces.{name}")),
                "{name}: {error}"
            );
        }
    }
}
