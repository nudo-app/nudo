//! Display width of text in the terminal. Wide characters (Chinese, for one) take two
//! cells, so `chars().count()` misaligns columns that hold translated or user text.

use unicode_width::UnicodeWidthStr;

/// Cells `text` takes on a terminal.
pub fn display_width(text: &str) -> usize {
    text.width()
}

/// `text` followed by spaces up to `width` cells; unchanged when it is wider already.
pub fn pad_to_width(text: &str, width: usize) -> String {
    let pad = width.saturating_sub(display_width(text));
    format!("{text}{}", " ".repeat(pad))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_cells_not_chars() {
        assert_eq!(display_width(""), 0);
        assert_eq!(display_width("inbox"), 5);
        assert_eq!(display_width("收件箱"), 6);
        assert_eq!(display_width("a收b"), 4);
    }

    #[test]
    fn pads_by_cells() {
        assert_eq!(pad_to_width("ab", 5), "ab   ");
        assert_eq!(pad_to_width("收件", 6), "收件  ");
        assert_eq!(pad_to_width("", 2), "  ");
        assert_eq!(pad_to_width("long", 2), "long");
    }
}
