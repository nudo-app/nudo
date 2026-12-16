//! What the generator writes for a theme: the TOML of `<name>.toml`, from its manifest entry and
//! its sheet, mapped as ADR 0132 says.

use std::fmt::Write;

use nudo_core::color::apca_contrast;
use nudo_core::model::Rgb;
use serde::Deserialize;

use super::sheet::Sheet;
use crate::theme::{default_styles, mix, nearest_256, xterm_rgb};

/// The least APCA contrast (Lc) a colour of the text must have on the theme's background; the
/// same 45 the text of a label has.
pub(super) const TEXT_MIN: f64 = 45.0;

/// The least contrast of `dim`, which is for what matters less: completed tasks, hints.
pub(super) const DIM_MIN: f64 = 30.0;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Mode {
    Dark,
    Light,
}

/// A theme of `manifest.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    pub name: String,
    pub mode: Mode,
    pub repo: String,
    pub file: String,
    pub commit: String,
    pub spdx: String,
    pub holder: String,
    /// The sheet is a transcription of `file`, not a copy of it.
    pub transcribed: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    pub theme: Vec<Entry>,
}

/// `from` moved `amount` of the way toward `to`, channel by channel.
fn blend(from: Rgb, to: Rgb, amount: f32) -> Rgb {
    let (from, to) = (from.channels(), to.channels());
    let [r, g, b] = std::array::from_fn(|i| mix(from[i], f32::from(to[i]), amount));
    Rgb::new(r, g, b)
}

/// The contrast a colour of the theme must reach: `min`, or the contrast of the theme's own
/// text when that is lower (Solarized's is 39.5), since nothing is asked to be clearer than the
/// text itself.
pub(super) fn floor(sheet: &Sheet, min: f64) -> f64 {
    min.min(apca_contrast(sheet.foreground, sheet.background).abs())
}

/// `colour`, or, when its contrast on the theme's background falls short of [`floor`], the
/// least mix of the colour itself with white (on a dark background) or black (on a light one)
/// that reaches it, so it keeps its hue.
pub(super) fn legible(colour: Rgb, sheet: &Sheet, min: f64) -> Rgb {
    legible_on(colour, sheet, min, &[sheet.background])
}

/// The selection of a theme: its background moved by the default theme's amount for the mode.
pub(super) fn selection(sheet: &Sheet) -> Rgb {
    let light = is_light(sheet.background);
    let amount = default_styles(light).surfaces.selection.amount;
    blend(
        sheet.background,
        if light { Rgb::BLACK } else { Rgb::WHITE },
        amount,
    )
}

/// Like [`legible`], but the contrast must be reached on every one of `backgrounds`.
fn legible_on(colour: Rgb, sheet: &Sheet, min: f64, backgrounds: &[Rgb]) -> Rgb {
    let min = floor(sheet, min);
    let reaches = |c: Rgb| {
        backgrounds
            .iter()
            .all(|&background| apca_contrast(c, background).abs() >= min)
    };
    if reaches(colour) {
        return colour;
    }
    let target = if is_light(sheet.background) {
        Rgb::BLACK
    } else {
        Rgb::WHITE
    };
    (1u8..=20)
        .map(|step| blend(colour, target, f32::from(step) / 20.0))
        .find(|&c| reaches(c))
        .unwrap_or(target)
}

/// `code`, the colour of inline code: legible on the background and on the selection (the row
/// the cursor is on), by the least mix with white or black that reaches [`DIM_MIN`] there.
pub(super) fn code_legible(colour: Rgb, sheet: &Sheet) -> Rgb {
    let on_text = legible(colour, sheet, TEXT_MIN);
    legible_on(
        on_text,
        sheet,
        DIM_MIN,
        &[sheet.background, selection(sheet)],
    )
}

/// Whether a background is light: the mean of its channels is past the middle.
fn is_light(background: Rgb) -> bool {
    let [r, g, b] = background.channels().map(u32::from);
    r + g + b > 3 * 127
}

/// Like [`legible`] for `dim`, which is for what matters less and is allowed to be grey: the
/// least mix of the text and the background (from half and a half up) that reaches the floor.
pub(super) fn dim_legible(colour: Rgb, sheet: &Sheet, min: f64) -> Rgb {
    let min = floor(sheet, min);
    let reaches = |c: Rgb| apca_contrast(c, sheet.background).abs() >= min;
    if reaches(colour) {
        return colour;
    }
    (10u8..=20)
        .map(|step| blend(sheet.background, sheet.foreground, f32::from(step) / 20.0))
        .find(|&c| reaches(c))
        .unwrap_or(sheet.foreground)
}

fn header(entry: &Entry) -> String {
    let how = if entry.transcribed {
        "transcribed from"
    } else {
        "copied from"
    };
    format!(
        "# {name}: a {mode} theme for nudo, generated from its sheet in `src/{name}`, {how}\n\
         # `{file}` of https://github.com/{repo} at commit {commit}.\n\
         # {holder}. Licensed under {spdx}; see THEMES-LICENSES.md.\n\
         # Modified from the original: its colours are mapped onto nudo's keys, and one with too\n\
         # little contrast on the background is lightened or darkened, keeping its hue.\n\
         # Generated: `UPDATE_THEMES=1 cargo test -p nudo catalog` rewrites it.\n",
        name = entry.name,
        mode = if entry.mode == Mode::Light {
            "light"
        } else {
            "dark"
        },
        file = entry.file,
        repo = entry.repo,
        commit = entry.commit,
        holder = entry.holder,
        spdx = entry.spdx,
    )
}

/// The `[surfaces.*]` tables: the background moved by the default theme's amount for the mode.
fn surfaces(light: bool, sheet: &Sheet) -> String {
    let s = default_styles(light).surfaces;
    let target = if light { Rgb::BLACK } else { Rgb::WHITE };
    let mut out = String::new();
    for (name, surface) in s.named() {
        let fallback = blend(sheet.background, target, surface.amount);
        let index = if name == "selection" {
            selection_256(light, sheet)
        } else {
            nearest_256(fallback)
        };
        let _ = write!(
            out,
            "\n[surfaces.{name}]\nfallback = \"#{fallback}\"\nfallback_256 = {index}\n"
        );
    }
    out
}

/// The 256-colour index of a surface of the default theme, as the generator writes it.
fn surface_256(light: bool, sheet: &Sheet, name: &str) -> u8 {
    let target = if light { Rgb::BLACK } else { Rgb::WHITE };
    let surface = default_styles(light)
        .surfaces
        .named()
        .into_iter()
        .find_map(|(n, surface)| (n == name).then_some(surface))
        .unwrap_or_else(|| panic!("no surface {name}"));
    nearest_256(blend(sheet.background, target, surface.amount))
}

/// `fallback_256` of the selection: the nearest index to its colour, unless that is also the
/// popup's or the done pill's (the selected row would vanish in a picker and under a done
/// pill without 24-bit colour); then the nearest one that is further from the background
/// than both.
pub(super) fn selection_256(light: bool, sheet: &Sheet) -> u8 {
    let target = if light { Rgb::BLACK } else { Rgb::WHITE };
    let ideal = blend(
        sheet.background,
        target,
        default_styles(light).surfaces.selection.amount,
    );
    let taken = [
        surface_256(light, sheet, "popup"),
        surface_256(light, sheet, "pill_done"),
    ];
    let nearest = nearest_256(ideal);
    if !taken.contains(&nearest) {
        return nearest;
    }
    // Brightness grows away from a dark background and shrinks away from a light one.
    let away = |index: u8| {
        let [r, g, b] = xterm_rgb(index).channels().map(i32::from);
        let sum = r + g + b;
        if light { -sum } else { sum }
    };
    let beyond = taken.map(away).into_iter().max().unwrap_or(0);
    let dist = |index: u8| {
        let (a, b) = (xterm_rgb(index).channels(), ideal.channels());
        a.into_iter()
            .zip(b)
            .map(|(x, y)| u32::from(x.abs_diff(y)).pow(2))
            .sum::<u32>()
    };
    (16u8..=255)
        .filter(|&i| away(i) > beyond)
        .min_by_key(|&i| dist(i))
        .unwrap_or(nearest)
}

/// The `[tones]` table: the sheet's ANSI colours 1 to 6 and 9 to 14, as legible as the text.
/// The roles are left to the default theme, which names the palette.
fn tones(sheet: &Sheet) -> String {
    let mut out = String::from("\n[tones]\n");
    for (key, index) in [
        ("red", 1),
        ("green", 2),
        ("yellow", 3),
        ("blue", 4),
        ("magenta", 5),
        ("cyan", 6),
        ("bright_red", 9),
        ("bright_green", 10),
        ("bright_yellow", 11),
        ("bright_blue", 12),
        ("bright_magenta", 13),
        ("bright_cyan", 14),
    ] {
        let colour = legible(sheet.palette[index], sheet, TEXT_MIN);
        let _ = writeln!(out, "{key} = \"#{colour}\"");
    }
    out
}

/// The text of `<name>.toml`.
pub(super) fn theme_toml(entry: &Entry, sheet: &Sheet) -> String {
    let light = entry.mode == Mode::Light;
    let text = |i: usize| legible(sheet.palette[i], sheet, TEXT_MIN);
    // The cyan glow, since every catalog accent is ANSI 6: the default theme's is the logo's
    // lime now (ADR 0171).
    let glow: [u8; 5] = if light {
        [17, 19, 21, 27, 33]
    } else {
        [231, 195, 159, 123, 87]
    };
    let mut out = header(entry);
    let _ = write!(
        out,
        "extends = \"default\"\n\n[background]\ncolor = \"#{}\"\ntext = \"#{}\"\n\n\
         [palette]\naccent = \"#{}\"\ndim = \"#{}\"\ndanger = \"#{}\"\nwarning = \"#{}\"\n\
         success = \"#{}\"\nglow = {glow:?}\n",
        sheet.background,
        sheet.foreground,
        text(6),
        dim_legible(sheet.palette[8], sheet, DIM_MIN),
        text(1),
        text(3),
        text(2),
    );
    out.push_str(&tones(sheet));
    out.push_str(&surfaces(light, sheet));
    let _ = write!(
        out,
        "\n[markdown]\nurl = {{ fg = \"#{link}\", underlined = true }}\n\
         task_link = {{ fg = \"#{link}\", underlined = true }}\nlink_text = {{ fg = \"#{link}\" }}\n\
         code = {{ fg = \"#{}\" }}\n\n[syntax]\nkeyword = {{ fg = \"#{}\" }}\n\
         string = {{ fg = \"#{}\" }}\nnumber = {{ fg = \"#{}\" }}\ntype = {{ fg = \"#{}\" }}\n\
         operator = {{ fg = \"#{}\" }}\n",
        code_legible(sheet.palette[13], sheet),
        text(4),
        text(2),
        text(3),
        text(5),
        text(9),
        link = text(12),
    );
    out
}

#[test]
fn a_colour_that_reaches_the_minimum_is_kept() {
    let sheet = solarized_like();
    let bright = Rgb::new(0xff, 0xff, 0xff);
    assert_eq!(legible(bright, &sheet, TEXT_MIN), bright);
    // Nothing is asked to be clearer than the text itself.
    assert_eq!(legible(sheet.foreground, &sheet, 200.0), sheet.foreground);
}

fn solarized_like() -> Sheet {
    Sheet {
        palette: [Rgb::BLACK; 16],
        background: Rgb::new(0, 0x2b, 0x36),
        foreground: Rgb::new(0xfd, 0xf6, 0xe3),
    }
}

/// The hue of a colour in degrees, or `None` when it is a grey.
fn hue(colour: Rgb) -> Option<f64> {
    let [red, green, blue] = colour.channels().map(i32::from);
    let (max, min) = (red.max(green).max(blue), red.min(green).min(blue));
    if max - min < 5 {
        return None;
    }
    let span = f64::from(max - min);
    let sector = if max == red {
        (f64::from(green - blue) / span).rem_euclid(6.0)
    } else if max == green {
        f64::from(blue - red) / span + 2.0
    } else {
        f64::from(red - green) / span + 4.0
    };
    Some(sector * 60.0)
}

fn hue_distance(a: f64, b: f64) -> f64 {
    let d = (a - b).abs();
    d.min(360.0 - d)
}

#[test]
fn a_short_colour_is_mixed_toward_white_or_black_keeping_its_hue() {
    let dark = solarized_like();
    let red = Rgb::new(0x80, 0x10, 0x10);
    let lifted = legible(red, &dark, TEXT_MIN);
    assert_ne!(lifted, red);
    assert!(apca_contrast(lifted, dark.background).abs() >= floor(&dark, TEXT_MIN));
    assert!(lifted.channels().iter().all(|&c| c >= 0x10));
    assert!(hue_distance(hue(red).unwrap(), hue(lifted).unwrap()) < 5.0);

    let light = Sheet {
        background: Rgb::new(0xfd, 0xf6, 0xe3),
        foreground: Rgb::new(0x20, 0x20, 0x20),
        ..solarized_like()
    };
    let pale = Rgb::new(0xff, 0xe0, 0x90);
    let darkened = legible(pale, &light, TEXT_MIN);
    assert_ne!(darkened, pale);
    assert!(apca_contrast(darkened, light.background).abs() >= floor(&light, TEXT_MIN));
    assert!(
        darkened
            .channels()
            .iter()
            .zip(pale.channels())
            .all(|(d, p)| *d <= p)
    );
    assert!(hue_distance(hue(pale).unwrap(), hue(darkened).unwrap()) < 5.0);
}

#[test]
fn every_catalog_role_keeps_the_hue_of_its_sheet() {
    for entry in super::manifest() {
        let sheet = super::sheet_of(&entry);
        // danger, warning, success, accent
        for i in [1, 3, 2, 6] {
            let (from, to) = (
                sheet.palette[i],
                legible(sheet.palette[i], &sheet, TEXT_MIN),
            );
            if let (Some(a), Some(b)) = (hue(from), hue(to)) {
                assert!(
                    hue_distance(a, b) < 8.0,
                    "{}: colour {i} {from} became {to}",
                    entry.name
                );
            }
            assert_eq!(
                hue(from).is_some(),
                hue(to).is_some(),
                "{}: {i}",
                entry.name
            );
        }
    }
}

#[test]
fn the_stage_roles_and_tones_of_a_theme_are_distinct() {
    for entry in super::manifest() {
        let sheet = super::sheet_of(&entry);
        // danger, warning, success, accent, then blue and magenta.
        let colours: Vec<Rgb> = [1, 3, 2, 6, 4, 5]
            .iter()
            .map(|&i| legible(sheet.palette[i], &sheet, TEXT_MIN))
            .collect();
        for (i, a) in colours.iter().enumerate() {
            for b in &colours[i + 1..] {
                assert_ne!(a, b, "{}: {colours:?}", entry.name);
            }
        }
    }
}

#[test]
fn the_written_tones_of_a_theme_keep_its_roles_and_blue_and_magenta_distinct() {
    use crate::theme::{Source, load};
    use nudo_core::model::StageTone;
    for entry in super::manifest() {
        let loaded = load(None, Source::Name(&entry.name)).unwrap();
        let styles = loaded.styles(entry.mode == Mode::Light);
        let tones = [
            StageTone::Danger,
            StageTone::Warning,
            StageTone::Success,
            StageTone::Accent,
            StageTone::Blue,
            StageTone::Magenta,
        ]
        .map(|tone| styles.tones.get(tone));
        for (i, a) in tones.iter().enumerate() {
            for b in &tones[i + 1..] {
                assert_ne!(a, b, "{}: {tones:?}", entry.name);
            }
        }
        // The roles follow the palette; the ANSI tones are the sheet's, as legible as text.
        assert_eq!(styles.tones.get(StageTone::Accent), styles.palette.accent);
        assert_eq!(styles.tones.get(StageTone::Danger), styles.palette.danger);
    }
}
