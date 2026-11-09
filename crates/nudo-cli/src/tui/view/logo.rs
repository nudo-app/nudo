//! The logo at the top of the sidebar, drawn a stroke at a time when the sidebar comes
//! into view. When the pen moves is `anim`'s; what it draws is here.

use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

use crate::tui::shared::anim;
use crate::tui::shared::theme::{ACCENT, Theme};

/// The glyphs of the logo, drawn only when the sidebar is tall enough to keep every view,
/// a stroke at a time as [`anim::LOGO_STROKES`] goes through it.
#[rustfmt::skip]
pub(super) const LOGO: [&str; 2] = [
    "╭╮ ╷╷ ┌╮ ╭╮",
    "╵╵ ╰╯ └╯ ╰╯",
];

/// The logo, or as much of it as the pen has drawn by `step`, the newest cells glowing.
/// With no step, the pen is done and the whole logo shows.
pub(super) fn logo_lines(step: Option<usize>, theme: Theme) -> Vec<Line<'static>> {
    let accent = Style::new().bold().fg(ACCENT);
    let grid: Vec<Vec<char>> = LOGO.iter().map(|row| row.chars().collect()).collect();
    let Some(step) = step else {
        return LOGO
            .iter()
            .map(|row| Line::styled(format!("  {row}"), accent))
            .collect();
    };
    let glow = theme.glow();
    let mut styles: Vec<Vec<Option<Style>>> =
        grid.iter().map(|row| vec![None; row.len()]).collect();
    for (at, (row, col)) in anim::logo_schedule().take_while(|&(at, _)| at <= step) {
        styles[row][col] = Some(match glow.get(step - at) {
            Some(&color) => Style::new().bold().fg(Color::Indexed(color)),
            None => accent,
        });
    }
    grid.iter()
        .zip(styles)
        .map(|(row, styles)| {
            let mut spans = vec![Span::raw("  ")];
            spans.extend(row.iter().zip(styles).map(|(c, style)| match style {
                Some(style) => Span::styled(c.to_string(), style),
                None => Span::raw(" "),
            }));
            Line::from(spans)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_strokes_cover_exactly_the_drawn_cells() {
        let mut strokes: Vec<(usize, usize)> = anim::LOGO_STROKES
            .iter()
            .flat_map(|l| l.iter().copied())
            .collect();
        strokes.sort_unstable();
        let mut drawn: Vec<(usize, usize)> = LOGO
            .iter()
            .enumerate()
            .flat_map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .filter(|(_, c)| *c != ' ')
                    .map(move |(col, _)| (row, col))
            })
            .collect();
        drawn.sort_unstable();
        assert_eq!(strokes, drawn);
    }

    #[test]
    fn the_pen_draws_nothing_before_its_first_cell_and_everything_at_rest() {
        let text =
            |lines: Vec<Line>| -> Vec<String> { lines.iter().map(ToString::to_string).collect() };
        let blank = text(logo_lines(Some(0), Theme::default()));
        assert!(blank.iter().all(|row| row.trim().is_empty()), "{blank:?}");
        let whole = text(logo_lines(None, Theme::default()));
        assert_eq!(whole, LOGO.map(|row| format!("  {row}")));
    }
}
