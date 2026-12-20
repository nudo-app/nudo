//! The palette sample `nudo theme` prints in colour: one block of each role's colour.

use ratatui::style::Color;

use super::Style;
use crate::theme::Styles;

/// The block each colour of the palette is shown as.
const SWATCH: &str = "██";

/// The roles of `styles`' palette as coloured blocks (accent, text, dim, danger, warning,
/// success) on one line; `None` when `style` does not paint, so plain output has no sample.
/// A role that has the terminal's own colour is shown in it, so every role keeps its place.
pub(crate) fn palette_sample(styles: &Styles, style: &Style) -> Option<String> {
    if !style.is_colour() {
        return None;
    }
    let palette = &styles.palette;
    let blocks: Vec<String> = [
        palette.accent,
        palette.text,
        palette.dim,
        palette.danger,
        palette.warning,
        palette.success,
    ]
    .into_iter()
    .map(|color| swatch(color, style))
    .collect();
    Some(blocks.join(" "))
}

fn swatch(color: Color, style: &Style) -> String {
    match style.colour_params(color, false) {
        Some(params) => format!("\x1b[{params}m{SWATCH}\x1b[0m"),
        None => SWATCH.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;

    #[test]
    fn plain_output_has_no_sample() {
        let styles = theme::default_styles(false);
        assert_eq!(palette_sample(styles, &Style::plain()), None);
    }

    #[test]
    fn the_sample_has_a_block_for_each_colour_the_palette_sets() {
        let styles = theme::default_styles(false);
        let sample = palette_sample(styles, &Style::themed(styles, false)).unwrap();
        // The default theme's text is the terminal's own: its block has no colour, but a place.
        assert_eq!(sample.matches(SWATCH).count(), 6, "{sample:?}");
        assert!(sample.starts_with("\x1b[38;5;"), "{sample:?}");
    }
}
