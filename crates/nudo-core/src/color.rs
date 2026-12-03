//! Label colors (ADR 0029): the palette a label created in nudo takes its color from, and
//! the text color that reads on any [`Rgb`], by APCA contrast. A label's color can be any
//! [`Rgb`] (one synced from a forge, say), so the text color is always computed, never
//! stored.

use crate::model::Rgb;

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
}
