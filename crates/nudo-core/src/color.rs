//! Label colors (ADR 0029): the palette a label created in nudo takes its color from, and
//! the text color that reads on any [`Rgb`], by APCA contrast. A label's color can be any
//! [`Rgb`] (one synced from a forge, say), so the text color is always computed, never
//! stored. Stages (ADR 0112) have a palette of their own, in pairs for a dark and a light
//! terminal, one per tone (ADR 0137).

use crate::model::{Rgb, StageDef, StageTone};

/// The colors a new label gets, in the order they are handed out: strong ones first, then
/// light ones. Taken from the GitHub label picker.
pub const PALETTE: [Rgb; 12] = [
    Rgb::new(0xb6, 0x02, 0x05),
    Rgb::new(0xd9, 0x3f, 0x0b),
    Rgb::new(0xfb, 0xca, 0x04),
    Rgb::new(0x0e, 0x8a, 0x16),
    Rgb::new(0x00, 0x6b, 0x75),
    Rgb::new(0x1d, 0x76, 0xdb),
    Rgb::new(0x53, 0x19, 0xe7),
    Rgb::new(0xe9, 0x96, 0x95),
    Rgb::new(0xfe, 0xf2, 0xc0),
    Rgb::new(0xc2, 0xe0, 0xc6),
    Rgb::new(0xc5, 0xde, 0xf5),
    Rgb::new(0xd4, 0xc5, 0xf9),
];

/// Twelve more colours for the picker of a label, after the theme's tones and [`PALETTE`]:
/// a blue, two pale tints, greys and warm tones. None repeats another or one of [`PALETTE`].
pub const EXTRA_LABEL_COLORS: [Rgb; 12] = [
    Rgb::new(0x00, 0x52, 0xcc),
    Rgb::new(0xf9, 0xd0, 0xc4),
    Rgb::new(0xbf, 0xda, 0xdc),
    Rgb::new(0xbf, 0xd4, 0xf2),
    Rgb::new(0xed, 0xed, 0xed),
    Rgb::new(0xb0, 0xb0, 0xb0),
    Rgb::new(0x6e, 0x6e, 0x6e),
    Rgb::new(0x2d, 0x2d, 0x2d),
    Rgb::new(0x79, 0x55, 0x48),
    Rgb::new(0xd7, 0xcc, 0xc8),
    Rgb::new(0xff, 0x6f, 0x00),
    Rgb::new(0x8b, 0xc3, 0x4a),
];

/// The colours of a stage: `dark` is written to its `color` and `light` to its `color_light`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageColors {
    pub dark: Rgb,
    pub light: Rgb,
}

const fn pair(dark: (u8, u8, u8), light: (u8, u8, u8)) -> StageColors {
    StageColors {
        dark: Rgb::new(dark.0, dark.1, dark.2),
        light: Rgb::new(light.0, light.1, light.2),
    }
}

/// The colours of the 18 pickable tones ([`StageTone::PICKABLE`], in that order), in the
/// order they are handed out to new stages: the six normal ones, the six mixed ones, then the
/// bright ones. Every channel is a value of the xterm colour cube, so a terminal without
/// truecolor shows them exactly. The dark colour has an APCA contrast of at least 50 on
/// black, and the light one on white.
pub const TONE_COLORS: [StageColors; 18] = [
    pair((0xff, 0x87, 0x87), (0xd7, 0x00, 0x00)),
    pair((0x00, 0xd7, 0x5f), (0x00, 0xaf, 0x00)),
    pair((0xff, 0xff, 0x00), (0xaf, 0x87, 0x00)),
    pair((0x5f, 0xaf, 0xff), (0x00, 0x5f, 0xd7)),
    pair((0xff, 0x87, 0xd7), (0xaf, 0x00, 0x87)),
    pair((0x5f, 0xff, 0xff), (0x00, 0x87, 0x87)),
    pair((0xff, 0xaf, 0x5f), (0xaf, 0x5f, 0x00)),
    pair((0x87, 0xd7, 0x5f), (0x5f, 0x87, 0x00)),
    pair((0x5f, 0xd7, 0xaf), (0x00, 0x87, 0x5f)),
    pair((0x5f, 0xd7, 0xff), (0x00, 0x5f, 0xaf)),
    pair((0xd7, 0x87, 0xff), (0x5f, 0x5f, 0xaf)),
    pair((0xff, 0x87, 0xaf), (0xaf, 0x00, 0x5f)),
    pair((0xff, 0xaf, 0xaf), (0xaf, 0x00, 0x00)),
    pair((0x87, 0xff, 0x87), (0x00, 0x87, 0x00)),
    pair((0xff, 0xff, 0x87), (0x87, 0x5f, 0x00)),
    pair((0x87, 0xaf, 0xff), (0x00, 0x00, 0xd7)),
    pair((0xff, 0x5f, 0xff), (0x87, 0x00, 0x87)),
    pair((0x87, 0xff, 0xff), (0x00, 0xaf, 0xaf)),
];

/// Eighteen more pairs for the picker of a stage, after [`TONE_COLORS`]: pastels with their
/// deep counterparts, vivid ones, and neutrals and earth tones. They follow no theme: a
/// stage that takes one stores both colours and no tone (ADR 0166). Every channel is a value
/// of the xterm colour cube or grey ramp, none repeats another or a pair of [`TONE_COLORS`],
/// and, as there, the dark colour has an APCA contrast of at least 50 on black and the light
/// one on white.
pub const EXTRA_STAGE_COLORS: [StageColors; 18] = [
    pair((0xff, 0xd7, 0xd7), (0x87, 0x00, 0x00)),
    pair((0xff, 0xd7, 0xaf), (0xaf, 0x5f, 0x5f)),
    pair((0xff, 0xff, 0xd7), (0x5f, 0x5f, 0x00)),
    pair((0xd7, 0xff, 0xd7), (0x00, 0x5f, 0x00)),
    pair((0xd7, 0xff, 0xff), (0x00, 0x5f, 0x5f)),
    pair((0xd7, 0xd7, 0xff), (0x5f, 0x00, 0xaf)),
    pair((0xff, 0x87, 0x5f), (0xd7, 0x00, 0x5f)),
    pair((0xff, 0xd7, 0x5f), (0x87, 0x5f, 0x5f)),
    pair((0xaf, 0xff, 0x5f), (0x5f, 0x87, 0x5f)),
    pair((0x5f, 0xff, 0xaf), (0x00, 0xaf, 0x5f)),
    pair((0xaf, 0xaf, 0xff), (0x5f, 0x00, 0xd7)),
    pair((0xff, 0x5f, 0xd7), (0xd7, 0x00, 0xaf)),
    pair((0xee, 0xee, 0xee), (0x26, 0x26, 0x26)),
    pair((0xc6, 0xc6, 0xc6), (0x44, 0x44, 0x44)),
    pair((0xa8, 0xa8, 0xa8), (0x58, 0x58, 0x58)),
    pair((0xd7, 0xd7, 0xaf), (0x5f, 0x5f, 0x5f)),
    pair((0xd7, 0xaf, 0x87), (0xaf, 0x87, 0x5f)),
    pair((0xd7, 0xaf, 0x5f), (0x5f, 0x00, 0x00)),
];

/// The ANSI tone that stands for `tone` where the theme is not known: the tone itself, or
/// for a role the colour of the default theme (accent is cyan, danger red, warning yellow
/// and success green).
pub const fn role_fallback(tone: StageTone) -> StageTone {
    match tone {
        StageTone::Accent => StageTone::Cyan,
        StageTone::Danger => StageTone::Red,
        StageTone::Warning => StageTone::Yellow,
        StageTone::Success => StageTone::Green,
        other => other,
    }
}

/// The fallback colours of `tone`: the pair of its ANSI tone, or of the ANSI equivalent of
/// a role ([`role_fallback`]).
pub const fn tone_colors(tone: StageTone) -> StageColors {
    let index = match role_fallback(tone) {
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
        // The roles were replaced above.
        StageTone::BrightCyan
        | StageTone::Accent
        | StageTone::Success
        | StageTone::Warning
        | StageTone::Danger => 17,
    };
    TONE_COLORS[index]
}

/// The screen luminance of a color, from 0 (black) to 1 (white), as APCA 0.0.98G defines
/// it: a plain 2.4 gamma, weighted by the sRGB primaries, with the soft clamp near black.
fn luminance(color: Rgb) -> f64 {
    const BLACK_THRESHOLD: f64 = 0.022;
    const BLACK_CLAMP: f64 = 1.414;
    let [r, g, b] = color.channels();
    let linear = |channel: u8| (f64::from(channel) / 255.0).powf(2.4);
    let y = 0.072_175f64.mul_add(
        linear(b),
        0.212_672_9f64.mul_add(linear(r), 0.715_152_2 * linear(g)),
    );
    if y < BLACK_THRESHOLD {
        y + (BLACK_THRESHOLD - y).powf(BLACK_CLAMP)
    } else {
        y
    }
}

/// The APCA lightness contrast (Lc, 0.0.98G) of `text` on `background`: from about 0 (no
/// contrast) to 106 for dark text on a light background, and down to about -108 for light
/// text on a dark one. Unlike a ratio, it depends on which of the two is the text.
pub fn apca_contrast(text: Rgb, background: Rgb) -> f64 {
    const DELTA_Y_MIN: f64 = 0.0005;
    const SCALE: f64 = 1.14;
    const LOW_CLIP: f64 = 0.1;
    const OFFSET: f64 = 0.027;
    let (text, background) = (luminance(text), luminance(background));
    if (background - text).abs() < DELTA_Y_MIN {
        return 0.0;
    }
    if background > text {
        let sapc = (background.powf(0.56) - text.powf(0.57)) * SCALE;
        if sapc < LOW_CLIP {
            0.0
        } else {
            (sapc - OFFSET) * 100.0
        }
    } else {
        let sapc = (background.powf(0.65) - text.powf(0.62)) * SCALE;
        if sapc > -LOW_CLIP {
            0.0
        } else {
            (sapc + OFFSET) * 100.0
        }
    }
}

/// The text color for a label of color `background`: black or white, whichever has the
/// larger APCA contrast with it (black on a tie). A synced color gets one too.
pub fn text_color(background: Rgb) -> Rgb {
    if apca_contrast(Rgb::BLACK, background) >= -apca_contrast(Rgb::WHITE, background) {
        Rgb::BLACK
    } else {
        Rgb::WHITE
    }
}

/// The color for a new label in a project whose labels have the colors `used`: the first
/// [`PALETTE`] color none of them has, or else the one fewest of them have, the first in
/// the palette on a tie. Colors outside the palette count for nothing.
pub fn pick_color(used: &[Rgb]) -> Rgb {
    PALETTE
        .into_iter()
        .min_by_key(|color| used.iter().filter(|u| *u == color).count())
        .expect("the palette is not empty")
}

/// The ANSI tone a new stage in a project with the stages `used` gets: the first of
/// [`StageTone::PICKABLE`] that none of them has, or else the one fewest have, the first on a
/// tie. Never a role. A stage counts for the ANSI equivalent of its tone, or for the tone
/// its dark colour is when it has none; a colour of its own counts for nothing.
pub fn pick_stage_tone(used: &[StageDef]) -> StageTone {
    let taken: Vec<StageTone> = used
        .iter()
        .filter_map(|stage| match stage.tone {
            Some(tone) => Some(role_fallback(tone)),
            None => StageTone::PICKABLE
                .into_iter()
                .zip(TONE_COLORS)
                .find(|(_, pair)| pair.dark == stage.color)
                .map(|(tone, _)| tone),
        })
        .collect();
    StageTone::PICKABLE
        .into_iter()
        .min_by_key(|tone| taken.iter().filter(|t| *t == tone).count())
        .expect("there are tones")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_print_as_lowercase_hex_and_parse_with_or_without_a_hash() {
        let color = Rgb::new(0xd9, 0x3f, 0x0b);
        assert_eq!(color.to_string(), "d93f0b");
        assert_eq!(color.as_u32(), 0x00d9_3f0b);
        assert_eq!(color.channels(), [0xd9, 0x3f, 0x0b]);
        for text in ["d93f0b", "#d93f0b", "D93F0B", "#D93f0B"] {
            assert_eq!(text.parse::<Rgb>(), Ok(color), "{text}");
        }
        assert_eq!(Rgb::BLACK.to_string(), "000000");
        assert_eq!(Rgb::WHITE.to_string(), "ffffff");
        for junk in [
            "", "#", "d93f0", "d93f0b0", "##d93f0", "g93f0b", "+93f0b", " d93f0b", "d93f0b ",
            "#-1234",
        ] {
            let error = junk.parse::<Rgb>().unwrap_err();
            assert!(error.to_string().contains(&format!("'{junk}'")), "{junk}");
        }
    }

    #[test]
    fn colors_are_hex_strings_on_the_wire() {
        let color = Rgb::new(0x00, 0x6b, 0x75);
        assert_eq!(serde_json::to_value(color).unwrap(), "006b75");
        let parsed: Rgb = serde_json::from_value(serde_json::json!("#006B75")).unwrap();
        assert_eq!(parsed, color);
        assert!(serde_json::from_value::<Rgb>(serde_json::json!("blue")).is_err());
        assert!(serde_json::from_value::<Rgb>(serde_json::json!(0x6b75)).is_err());
    }

    #[test]
    fn only_24_bit_values_are_colors() {
        assert_eq!(Rgb::from_u32(0xff_ffff), Some(Rgb::WHITE));
        assert_eq!(Rgb::from_u32(0), Some(Rgb::BLACK));
        assert_eq!(Rgb::from_u32(0x0100_0000), None);
    }

    #[test]
    fn contrast_follows_apca() {
        // The reference values of APCA 0.0.98G for black on white and white on black.
        assert!((apca_contrast(Rgb::BLACK, Rgb::WHITE) - 106.04).abs() < 0.05);
        assert!((apca_contrast(Rgb::WHITE, Rgb::BLACK) + 107.88).abs() < 0.05);
        assert_eq!(apca_contrast(PALETTE[3], PALETTE[3]), 0.0);
        // It depends on which one is the text.
        let grey = Rgb::new(0x77, 0x77, 0x77);
        assert!(apca_contrast(grey, Rgb::WHITE) > 0.0);
        assert!(apca_contrast(Rgb::WHITE, grey) < 0.0);
    }

    #[test]
    fn the_extra_label_colors_repeat_nothing_and_have_readable_text() {
        for (i, color) in EXTRA_LABEL_COLORS.iter().enumerate() {
            assert!(!PALETTE.contains(color), "{color} is in PALETTE");
            assert!(!EXTRA_LABEL_COLORS[..i].contains(color), "{color} twice");
            let text = text_color(*color);
            assert!(text == Rgb::BLACK || text == Rgb::WHITE);
            let lc = apca_contrast(text, *color).abs();
            assert!(lc >= 40.0, "{text} on {color}: {lc:.1}");
        }
    }

    #[test]
    fn the_text_color_reads_on_every_palette_color_and_on_any_other() {
        for color in PALETTE {
            let text = text_color(color);
            assert!(text == Rgb::BLACK || text == Rgb::WHITE);
            let lc = apca_contrast(text, color).abs();
            assert!(lc >= 50.0, "{text} on {color}: {lc:.1}");
        }
        assert_eq!(text_color(Rgb::WHITE), Rgb::BLACK);
        assert_eq!(text_color(Rgb::BLACK), Rgb::WHITE);
        // APCA, not WCAG 2: the orange and the strong green and blue take white.
        for hex in ["d93f0b", "0e8a16", "1d76db", "5319e7"] {
            assert_eq!(text_color(hex.parse().unwrap()), Rgb::WHITE, "{hex}");
        }
        // The yellow, the pink and the light colours take black.
        for hex in ["fbca04", "e99695", "fef2c0", "c2e0c6", "c5def5", "d4c5f9"] {
            assert_eq!(text_color(hex.parse().unwrap()), Rgb::BLACK, "{hex}");
        }
        // Any color, not only the palette's: every 17th step of each channel.
        for r in (0..=255).step_by(17) {
            for g in (0..=255).step_by(17) {
                for b in (0..=255).step_by(17) {
                    let color = Rgb::new(r, g, b);
                    assert!(
                        apca_contrast(text_color(color), color).abs() >= 45.0,
                        "{color}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_palette_has_no_repeats() {
        for (i, color) in PALETTE.iter().enumerate() {
            assert!(!PALETTE[..i].contains(color), "{color} repeats");
        }
    }

    #[test]
    fn new_labels_take_unused_colors_first_then_the_least_used() {
        assert_eq!(pick_color(&[]), PALETTE[0]);
        assert_eq!(pick_color(&[PALETTE[0], PALETTE[2]]), PALETTE[1]);
        // Colors from elsewhere don't take a palette slot.
        assert_eq!(pick_color(&[Rgb::new(1, 2, 3)]), PALETTE[0]);

        let mut used = Vec::new();
        for expected in PALETTE {
            let color = pick_color(&used);
            assert_eq!(color, expected);
            used.push(color);
        }
        // All used once: the palette starts over, in order.
        assert_eq!(pick_color(&used), PALETTE[0]);
        used.push(PALETTE[0]);
        assert_eq!(pick_color(&used), PALETTE[1]);
        // The least used wins over palette order.
        let used = [PALETTE[0], PALETTE[0], PALETTE[1], PALETTE[1]]
            .into_iter()
            .chain(PALETTE[2..].iter().copied())
            .chain(PALETTE[2..].iter().copied())
            .chain([PALETTE[5]])
            .collect::<Vec<_>>();
        assert_eq!(pick_color(&used), PALETTE[0]);
        let mut more = used.clone();
        more.push(PALETTE[0]);
        assert_eq!(pick_color(&more), PALETTE[1]);
    }

    #[test]
    fn every_tone_pair_reads_on_its_terminal() {
        for pair in TONE_COLORS {
            let dark = apca_contrast(pair.dark, Rgb::BLACK);
            let light = apca_contrast(pair.light, Rgb::WHITE);
            assert!(dark <= -50.0, "{} on black: {dark:.1}", pair.dark);
            assert!(light >= 50.0, "{} on white: {light:.1}", pair.light);
        }
    }

    #[test]
    fn the_tone_colours_have_no_repeats_and_only_xterm_cube_values() {
        const CUBE: [u8; 6] = [0x00, 0x5f, 0x87, 0xaf, 0xd7, 0xff];
        for (i, pair) in TONE_COLORS.iter().enumerate() {
            assert!(!TONE_COLORS[..i].contains(pair), "{} repeats", pair.dark);
            for channel in pair
                .dark
                .channels()
                .into_iter()
                .chain(pair.light.channels())
            {
                assert!(CUBE.contains(&channel), "{channel:#x} of {}", pair.dark);
            }
        }
    }

    #[test]
    fn every_extra_stage_pair_reads_on_its_terminal_and_repeats_nothing() {
        // The xterm colour cube, and the greys of its ramp.
        const CUBE: [u8; 6] = [0x00, 0x5f, 0x87, 0xaf, 0xd7, 0xff];
        let is_ramp = |c: u8| (8..=238).contains(&c) && (c - 8).is_multiple_of(10);
        for (i, pair) in EXTRA_STAGE_COLORS.iter().enumerate() {
            let dark = apca_contrast(pair.dark, Rgb::BLACK);
            let light = apca_contrast(pair.light, Rgb::WHITE);
            assert!(dark <= -50.0, "{} on black: {dark:.1}", pair.dark);
            assert!(light >= 50.0, "{} on white: {light:.1}", pair.light);
            assert!(
                !EXTRA_STAGE_COLORS[..i].contains(pair),
                "{} repeats",
                pair.dark
            );
            for channel in pair
                .dark
                .channels()
                .into_iter()
                .chain(pair.light.channels())
            {
                assert!(
                    CUBE.contains(&channel) || is_ramp(channel),
                    "{channel:#x} of {}",
                    pair.dark
                );
            }
        }
        let values: Vec<Rgb> = TONE_COLORS
            .iter()
            .chain(&EXTRA_STAGE_COLORS)
            .flat_map(|pair| [pair.dark, pair.light])
            .collect();
        for (i, value) in values.iter().enumerate() {
            assert!(!values[..i].contains(value), "{value} repeats");
        }
    }

    #[test]
    fn every_tone_has_the_pair_of_its_ansi_equivalent() {
        for (tone, pair) in StageTone::PICKABLE.into_iter().zip(TONE_COLORS) {
            assert_eq!(tone_colors(tone), pair, "{tone}");
            assert_eq!(role_fallback(tone), tone);
        }
        for (role, ansi) in [
            (StageTone::Accent, StageTone::Cyan),
            (StageTone::Danger, StageTone::Red),
            (StageTone::Warning, StageTone::Yellow),
            (StageTone::Success, StageTone::Green),
        ] {
            assert!(role.is_role());
            assert_eq!(role_fallback(role), ansi);
            assert_eq!(tone_colors(role), tone_colors(ansi));
        }
    }

    fn tone_stage(tone: Option<StageTone>, color: Rgb) -> StageDef {
        StageDef {
            id: crate::model::StageId::parse("x").unwrap(),
            name: None,
            color,
            color_light: None,
            blink: false,
            tone,
        }
    }

    #[test]
    fn new_stages_take_unused_tones_first_then_the_least_used_and_never_a_role() {
        assert_eq!(pick_stage_tone(&[]), StageTone::Red);
        // The template in place: every normal tone is used, so the first mixed one is next.
        let template: Vec<StageDef> = StageDef::MANDATORY
            .iter()
            .chain(&StageDef::TEMPLATE)
            .cloned()
            .collect();
        assert_eq!(pick_stage_tone(&template), StageTone::Orange);
        // A colour of its own counts for nothing; a tone-less stage counts by its colour.
        assert_eq!(
            pick_stage_tone(&[tone_stage(None, Rgb::new(1, 2, 3))]),
            StageTone::Red
        );
        assert_eq!(
            pick_stage_tone(&[tone_stage(None, TONE_COLORS[0].dark)]),
            StageTone::Green
        );
        let mut used = Vec::new();
        for expected in StageTone::PICKABLE {
            let tone = pick_stage_tone(&used);
            assert_eq!(tone, expected);
            used.push(tone_stage(Some(tone), Rgb::BLACK));
        }
        // The 13th is the first bright one, after the six normal and the six mixed.
        assert_eq!(
            StageTone::PICKABLE[12],
            StageTone::BrightRed,
            "mixed tones come before the bright ones"
        );
        assert_eq!(StageTone::PICKABLE[6], StageTone::Orange);
        // All used once: it starts over, then the least used wins.
        assert_eq!(pick_stage_tone(&used), StageTone::Red);
        used.push(tone_stage(Some(StageTone::Danger), Rgb::BLACK));
        assert_eq!(pick_stage_tone(&used), StageTone::Green);
    }

    #[test]
    fn new_stages_never_take_a_role() {
        let mut used: Vec<StageDef> = Vec::new();
        for _ in 0..30 {
            let tone = pick_stage_tone(&used);
            assert!(!tone.is_role());
            used.push(tone_stage(Some(tone), Rgb::BLACK));
        }
    }
}
