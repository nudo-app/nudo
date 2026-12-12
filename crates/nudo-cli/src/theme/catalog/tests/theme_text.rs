//! What the generator writes for a theme: the TOML of `<name>.toml`, from its manifest entry and
//! its sheet, mapped as ADR 0132 says.

use std::fmt::Write;

use nudo_core::color::apca_contrast;
use nudo_core::model::Rgb;
use serde::Deserialize;

use super::sheet::Sheet;
use crate::theme::{default_styles, mix, nearest_256};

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
/// least mix of the text and the background (from half and a half up) that reaches it.
pub(super) fn legible(colour: Rgb, sheet: &Sheet, min: f64) -> Rgb {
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
         # little contrast on the background is replaced by a mix of the text and the background.\n\
         # Generated: `UPDATE_THEMES=1 cargo test -p nudo-cli catalog` rewrites it.\n",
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

/// The `[surfaces.*]` tables: the selection is the sheet's, the others are the background
/// moved by the default theme's amount for the mode.
fn surfaces(light: bool, sheet: &Sheet) -> String {
    let s = default_styles(light).surfaces;
    let target = if light { Rgb::BLACK } else { Rgb::WHITE };
    let mut out = String::new();
    for (name, surface) in [
        ("selection", s.selection),
        ("highlight", s.highlight),
        ("pill", s.pill),
        ("pill_faint", s.pill_faint),
        ("pill_done", s.pill_done),
        ("separator", s.separator),
        ("comment_selected", s.comment_selected),
        ("popup", s.popup),
    ] {
        let fallback = if name == "selection" {
            sheet.selection
        } else {
            blend(sheet.background, target, surface.amount)
        };
        let _ = write!(
            out,
            "\n[surfaces.{name}]\nfallback = \"#{fallback}\"\nfallback_256 = {}\n",
            nearest_256(fallback)
        );
    }
    out
}

/// The text of `<name>.toml`.
pub(super) fn theme_toml(entry: &Entry, sheet: &Sheet) -> String {
    let light = entry.mode == Mode::Light;
    let text = |i: usize| legible(sheet.palette[i], sheet, TEXT_MIN);
    let glow = default_styles(light).palette.glow;
    let mut out = header(entry);
    let _ = write!(
        out,
        "extends = \"default\"\n\n[background]\ncolor = \"#{}\"\ntext = \"#{}\"\n\n\
         [palette]\naccent = \"#{}\"\ndim = \"#{}\"\ndanger = \"#{}\"\nwarning = \"#{}\"\n\
         success = \"#{}\"\nglow = {glow:?}\n",
        sheet.background,
        sheet.foreground,
        text(6),
        legible(sheet.palette[8], sheet, DIM_MIN),
        text(1),
        text(3),
        text(2),
    );
    out.push_str(&surfaces(light, sheet));
    let _ = write!(
        out,
        "\n[markdown]\nurl = {{ fg = \"#{link}\", underlined = true }}\n\
         task_link = {{ fg = \"#{link}\", underlined = true }}\nlink_text = {{ fg = \"#{link}\" }}\n\
         code = {{ fg = \"#{}\" }}\n\n[syntax]\nkeyword = {{ fg = \"#{}\" }}\n\
         string = {{ fg = \"#{}\" }}\nnumber = {{ fg = \"#{}\" }}\ntype = {{ fg = \"#{}\" }}\n\
         operator = {{ fg = \"#{}\" }}\n",
        text(13),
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
fn a_colour_that_reaches_the_minimum_is_kept_and_one_that_does_not_is_mixed() {
    let sheet = Sheet {
        palette: [Rgb::BLACK; 16],
        background: Rgb::new(0, 0x2b, 0x36),
        foreground: Rgb::new(0xfd, 0xf6, 0xe3),
        selection: Rgb::new(0, 0x2b, 0x36),
    };
    let bright = Rgb::new(0xff, 0xff, 0xff);
    assert_eq!(legible(bright, &sheet, TEXT_MIN), bright);
    // The background itself has no contrast: it becomes a mix of the text and itself.
    let mixed = legible(sheet.background, &sheet, TEXT_MIN);
    assert_ne!(mixed, sheet.background);
    assert!(apca_contrast(mixed, sheet.background).abs() >= TEXT_MIN);
    // Nothing is asked to be clearer than the text itself.
    assert_eq!(legible(sheet.foreground, &sheet, 200.0), sheet.foreground);
}
