//! A QR code for a terminal, to pair a device by scanning (ADR 0048).

use qrcode::QrCode;
use qrcode::render::unicode::Dense1x2;

/// `text` as a QR code drawn with block characters, two rows of modules per line and with
/// a quiet zone around it; `None` if it is too long for one. The light modules are the
/// blocks and the dark ones the background, as it must be on a dark terminal, the usual one.
pub(crate) fn render(text: &str) -> Option<String> {
    let code = QrCode::new(text.as_bytes()).ok()?;
    Some(
        code.render::<Dense1x2>()
            .dark_color(Dense1x2::Light)
            .light_color(Dense1x2::Dark)
            .quiet_zone(true)
            .build(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_drawn_with_blocks_in_a_few_dozen_columns() {
        let link = "nudo://pair?server=https%3A%2F%2Fnudo.example%2Fnudo&code=ABCDEFGH";
        let drawn = render(link).unwrap();
        assert_eq!(render(link).unwrap(), drawn, "it is deterministic");
        let widths: Vec<usize> = drawn.lines().map(|l| l.chars().count()).collect();
        assert!(widths.windows(2).all(|w| w[0] == w[1]), "{drawn}");
        assert!((30..=50).contains(&widths[0]), "{drawn}");
        assert!(drawn.chars().all(|c| " ▀▄█\n".contains(c)), "{drawn}");
        assert!(drawn.contains('█'), "{drawn}");
    }

    #[test]
    fn what_does_not_fit_is_not_drawn() {
        assert_eq!(render(&"x".repeat(4000)), None);
    }
}
