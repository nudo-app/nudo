//! Label colors (ADR 0029): the palette a label created in nudo takes its color from, and
//! the text color that reads on any [`Rgb`], by WCAG contrast. A label's color can be any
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

/// The relative luminance of a color, from 0 (black) to 1 (white), as WCAG 2 defines it.
pub fn relative_luminance(color: Rgb) -> f64 {
    let linear = |channel: u8| {
        let c = f64::from(channel) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let [r, g, b] = color.channels();
    0.0722f64.mul_add(linear(b), 0.2126f64.mul_add(linear(r), 0.7152 * linear(g)))
}

/// The WCAG 2 contrast ratio between two colors, from 1 (the same) to 21 (black on white).
/// The order does not matter.
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (relative_luminance(a), relative_luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The text color for a label of color `background`: black or white, whichever contrasts
/// more with it (black on a tie). Either one reaches at least 4.58:1 on any color.
pub fn text_color(background: Rgb) -> Rgb {
    if contrast_ratio(background, Rgb::BLACK) >= contrast_ratio(background, Rgb::WHITE) {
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
    fn contrast_follows_wcag() {
        assert!((contrast_ratio(Rgb::BLACK, Rgb::WHITE) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(Rgb::WHITE, Rgb::BLACK) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(PALETTE[3], PALETTE[3]) - 1.0).abs() < 1e-9);
        // A reference value: #777777 on white is 4.48:1.
        let grey = Rgb::new(0x77, 0x77, 0x77);
        assert!((contrast_ratio(grey, Rgb::WHITE) - 4.48).abs() < 0.01);
    }

    #[test]
    fn the_text_color_reads_on_every_palette_color_and_on_any_other() {
        for color in PALETTE {
            let text = text_color(color);
            assert!(text == Rgb::BLACK || text == Rgb::WHITE);
            let ratio = contrast_ratio(color, text);
            assert!(ratio >= 4.5, "{text} on {color}: {ratio:.2}");
        }
        assert_eq!(text_color(Rgb::WHITE), Rgb::BLACK);
        assert_eq!(text_color(Rgb::BLACK), Rgb::WHITE);
        assert_eq!(text_color(Rgb::new(0xfb, 0xca, 0x04)), Rgb::BLACK);
        assert_eq!(text_color(Rgb::new(0x53, 0x19, 0xe7)), Rgb::WHITE);
        // Any color, not only the palette's: every 17th step of each channel.
        for r in (0..=255).step_by(17) {
            for g in (0..=255).step_by(17) {
                for b in (0..=255).step_by(17) {
                    let color = Rgb::new(r, g, b);
                    assert!(contrast_ratio(color, text_color(color)) >= 4.5, "{color}");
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
