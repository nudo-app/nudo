//! Block glyphs on their way to the terminal. `solid_bars` runs in every terminal and turns
//! the selection bars into whole cells with a background color; `flatten` runs only in
//! Terminal.app, which draws the other block glyphs with gaps between rows, and does the same
//! for them.
//!
//! Like [`dot_underlines`] they never run in a test, only on the way to the terminal.

use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use super::hyperlink::dot_underlines;
use crate::tui::app::frame_map::{FrameMap, PanelScroll};

/// The frame as the terminal gets it. Every terminal gets the selection bars as whole cells
/// (`solid_bars`). Terminal.app does not know the dotted underline (see
/// `knows_underline_styles`), so it keeps the plain one and gets the other block glyphs
/// flattened; every other terminal gets the underlines dotted and those glyphs as they are.
/// With the theme's own background (`canvas`, a background and a text colour), whatever is
/// left in the terminal's (ADR 0133) is painted last.
pub(in crate::tui) fn to_terminal(
    buf: &mut Buffer,
    map: &FrameMap,
    apple_terminal: bool,
    canvas: Option<(Color, Color)>,
) {
    solid_bars(buf);
    if apple_terminal {
        let thumbs: Vec<Rect> = map.scrollbars.iter().map(thumb).collect();
        flatten(buf, &thumbs);
    } else {
        dot_underlines(buf);
    }
    if let Some((background, text)) = canvas {
        on_canvas(buf, background, text);
    }
}

/// The cells that keep the terminal's own background and text colour (`Reset`) take the
/// theme's. A reversed cell swaps them as the terminal would, so it stays legible.
fn on_canvas(buf: &mut Buffer, background: Color, text: Color) {
    let own = Cell::default();
    for cell in &mut buf.content {
        if cell.bg == own.bg {
            cell.bg = background;
        }
        if cell.fg == own.fg {
            cell.fg = text;
        }
    }
}

/// The selection bars as whole cells, in every terminal: `▌ ▐` become a space with the
/// accent as background and the half-row corners `▗ ▝` lose their glyph. A half cell leaves a
/// gap between the bar and the selection background; a whole one sits flush against it. The
/// buffer keeps the glyphs, so the layout code and its snapshots do not change.
pub(in crate::tui) fn solid_bars(buf: &mut Buffer) {
    let area = buf.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let cell = &mut buf[(x, y)];
            match cell.symbol() {
                "▌" | "▐" => paint(cell),
                "▗" | "▝" => {
                    cell.set_symbol(" ");
                }
                _ => {}
            }
        }
    }
}

/// The rows of the track the thumb covers. The track has no glyph of its own: it lies on
/// the panel's border, whose `│` must stay a line.
fn thumb(bar: &PanelScroll) -> Rect {
    let start = u16::try_from(bar.thumb_start()).unwrap_or(u16::MAX);
    let len = u16::try_from(bar.thumb_len()).unwrap_or(u16::MAX);
    Rect {
        y: bar.track.y.saturating_add(start),
        height: len.min(bar.track.height.saturating_sub(start)),
        ..bar.track
    }
}

/// Replaces the block glyphs of `buf` with spaces that have a background:
/// - the thumb of the scrollbars (`█` or `│` inside one of `thumbs`) and the full bars of
///   the dashboard (`▅▆▇█`) take their color as background;
/// - the half rows `▄ ▀` and the short bars `▁▂▃` lose their glyph and keep the
///   background the cell already had, so a half row joins its neighbour.
pub(in crate::tui) fn flatten(buf: &mut Buffer, thumbs: &[Rect]) {
    let area = buf.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let in_thumb = thumbs.iter().any(|t| t.contains((x, y).into()));
            flatten_cell(&mut buf[(x, y)], in_thumb);
        }
    }
}

fn flatten_cell(cell: &mut Cell, in_thumb: bool) {
    match cell.symbol() {
        "█" | "▅" | "▆" | "▇" => paint(cell),
        "│" if in_thumb => paint(cell),
        "▄" | "▀" | "▁" | "▂" | "▃" => {
            cell.set_symbol(" ");
        }
        _ => {}
    }
}

/// The cell as a space whose background is the color of its glyph. The terminal's own
/// foreground (`Reset`) has no color to set as a background, so that cell is reversed.
fn paint(cell: &mut Cell) {
    if cell.fg == Cell::default().fg {
        cell.modifier.insert(Modifier::REVERSED);
    } else {
        cell.bg = cell.fg;
    }
    cell.set_symbol(" ");
}

#[cfg(test)]
mod tests {
    use ratatui::style::{Color, Style};

    use super::*;
    use crate::tui::app::frame_map::ScrollPanel;

    fn buffer(cells: &[(&str, Style)]) -> Buffer {
        let width = u16::try_from(cells.len()).unwrap();
        let mut buf = Buffer::empty(Rect::new(0, 0, width, 1));
        for (x, (symbol, style)) in (0..).zip(cells) {
            buf[(x, 0)].set_symbol(symbol).set_style(*style);
        }
        buf
    }

    fn fg(color: Color) -> Style {
        Style::new().fg(color)
    }

    #[test]
    fn the_thumb_gets_its_color_as_background() {
        let mut buf = buffer(&[
            ("█", fg(Color::Red)),
            ("│", fg(Color::Blue)),
            ("│", fg(Color::Green)),
        ]);
        flatten(&mut buf, &[Rect::new(0, 0, 2, 1)]);
        assert_eq!((buf[(0, 0)].symbol(), buf[(0, 0)].bg), (" ", Color::Red));
        assert_eq!((buf[(1, 0)].symbol(), buf[(1, 0)].bg), (" ", Color::Blue));
        // A frame's `│` outside the tracks stays.
        assert_eq!((buf[(2, 0)].symbol(), buf[(2, 0)].bg), ("│", Color::Reset));
    }

    #[test]
    fn a_thumb_in_the_terminal_foreground_is_reversed() {
        let mut buf = buffer(&[("█", fg(Color::Reset)), ("▌", Style::new())]);
        flatten(&mut buf, &[]);
        solid_bars(&mut buf);
        for x in 0..2 {
            let cell = &buf[(x, 0)];
            assert_eq!(cell.symbol(), " ");
            assert!(cell.modifier.contains(Modifier::REVERSED));
        }
    }

    #[test]
    fn only_the_thumb_rows_of_a_track_on_a_border_are_painted() {
        // A thin thumb on a panel's border: rows 1 and 2 of a 4-row track over a
        // `│` border, as `Panel::scroll` draws it with no track symbol.
        let mut buf = Buffer::empty(Rect::new(0, 0, 1, 4));
        for y in 0..4 {
            let color = if (1..3).contains(&y) {
                Color::Reset
            } else {
                Color::Cyan
            };
            buf[(0, y)].set_symbol("│").set_style(fg(color));
        }
        let map = FrameMap {
            scrollbars: vec![PanelScroll {
                panel: ScrollPanel::List,
                track: Rect::new(0, 0, 1, 4),
                total: 8,
                rows: 4,
                top: 2,
            }],
            ..FrameMap::default()
        };
        to_terminal(&mut buf, &map, true, None);
        let symbols: Vec<&str> = (0..4).map(|y| buf[(0, y)].symbol()).collect();
        assert_eq!(symbols, ["│", " ", " ", "│"]);
        assert!(buf[(0, 1)].modifier.contains(Modifier::REVERSED));
        assert_eq!(buf[(0, 0)].bg, Color::Reset);
    }

    #[test]
    fn tall_bars_become_background() {
        let mut buf = buffer(&[("▅", fg(Color::Cyan)), ("▇", fg(Color::Cyan))]);
        flatten(&mut buf, &[]);
        for x in 0..2 {
            assert_eq!((buf[(x, 0)].symbol(), buf[(x, 0)].bg), (" ", Color::Cyan));
        }
    }

    #[test]
    fn selection_bars_become_whole_cells_and_their_corners_are_emptied() {
        let style = Style::new().fg(Color::Red).bg(Color::Blue);
        let mut buf = buffer(&[
            ("▌", fg(Color::Red)),
            ("▐", fg(Color::Red)),
            ("▗", style),
            ("▝", style),
        ]);
        solid_bars(&mut buf);
        for x in 0..2 {
            assert_eq!((buf[(x, 0)].symbol(), buf[(x, 0)].bg), (" ", Color::Red));
        }
        for x in 2..4 {
            assert_eq!((buf[(x, 0)].symbol(), buf[(x, 0)].bg), (" ", Color::Blue));
        }
    }

    #[test]
    fn flatten_leaves_the_selection_bars_to_solid_bars() {
        let style = fg(Color::Red);
        let mut buf = buffer(&[("▌", style), ("▐", style), ("▗", style), ("▝", style)]);
        let before = buf.clone();
        flatten(&mut buf, &[]);
        assert_eq!(buf, before);
    }

    #[test]
    fn half_rows_and_short_bars_keep_the_background() {
        let style = Style::new().fg(Color::Red).bg(Color::Blue);
        let mut buf = buffer(&[("▄", style), ("▀", style), ("▂", style)]);
        flatten(&mut buf, &[]);
        for x in 0..3 {
            assert_eq!((buf[(x, 0)].symbol(), buf[(x, 0)].bg), (" ", Color::Blue));
        }
    }

    #[test]
    fn other_cells_are_left_alone() {
        let mut buf = buffer(&[("a", fg(Color::Red)), ("─", fg(Color::Red))]);
        let before = buf.clone();
        flatten(&mut buf, &[Rect::new(0, 0, 2, 1)]);
        assert_eq!(buf, before);
    }

    #[test]
    fn only_terminal_app_gets_the_glyphs_flattened() {
        let mut buf = buffer(&[("█", fg(Color::Red)), ("▄", fg(Color::Red))]);
        let before = buf.clone();
        to_terminal(&mut buf, &FrameMap::default(), false, None);
        assert_eq!(buf, before);
        to_terminal(&mut buf, &FrameMap::default(), true, None);
        assert_eq!(buf[(0, 0)].symbol(), " ");
        assert_eq!(buf[(1, 0)].symbol(), " ");
    }
}

#[cfg(test)]
mod every_terminal {
    use ratatui::style::{Color, Style};

    use super::*;

    #[test]
    fn every_terminal_gets_the_selection_bars_solid() {
        for apple in [false, true] {
            let mut buf = Buffer::empty(Rect::new(0, 0, 2, 1));
            buf[(0, 0)]
                .set_symbol("▐")
                .set_style(Style::new().fg(Color::Red));
            buf[(1, 0)]
                .set_symbol("▄")
                .set_style(Style::new().fg(Color::Red));
            to_terminal(&mut buf, &FrameMap::default(), apple, None);
            assert_eq!((buf[(0, 0)].symbol(), buf[(0, 0)].bg), (" ", Color::Red));
            // The half row is only flattened in Terminal.app.
            assert_eq!(buf[(1, 0)].symbol() == " ", apple);
        }
    }

    #[test]
    fn the_canvas_replaces_only_the_colours_the_terminal_owns() {
        let (bg, text) = (Color::Rgb(1, 2, 3), Color::Rgb(250, 250, 250));
        for apple in [false, true] {
            let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
            buf[(1, 0)].set_style(Style::new().fg(Color::Red));
            buf[(2, 0)].set_style(Style::new().bg(Color::Blue));
            // A selection bar of the terminal's own text colour: reversed, then painted.
            buf[(3, 0)].set_symbol("▌");
            to_terminal(&mut buf, &FrameMap::default(), apple, Some((bg, text)));
            assert_eq!((buf[(0, 0)].bg, buf[(0, 0)].fg), (bg, text));
            assert_eq!((buf[(1, 0)].bg, buf[(1, 0)].fg), (bg, Color::Red));
            assert_eq!((buf[(2, 0)].bg, buf[(2, 0)].fg), (Color::Blue, text));
            assert!(buf[(3, 0)].modifier.contains(Modifier::REVERSED));
            assert_eq!((buf[(3, 0)].bg, buf[(3, 0)].fg), (bg, text));
        }
    }

    #[test]
    fn without_a_canvas_the_terminals_colours_stay() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));
        to_terminal(&mut buf, &FrameMap::default(), false, None);
        assert_eq!(
            (buf[(0, 0)].bg, buf[(0, 0)].fg),
            (Color::Reset, Color::Reset)
        );
    }
}
