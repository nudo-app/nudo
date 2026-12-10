//! Block glyphs for Terminal.app, which draws them with gaps between rows: a pass over the
//! frame, on its way to the terminal, that turns them into cells with a background color.
//!
//! Like [`dot_underlines`] it never runs in a test and only runs on the way to the
//! terminal, and `flatten` only in Terminal.app, so every other terminal gets the glyphs.

use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::hyperlink::dot_underlines;
use crate::tui::app::frame_map::{FrameMap, PanelScroll};

/// The frame as the terminal gets it. Terminal.app does not know the dotted underline (see
/// `knows_underline_styles`), so it keeps the plain one and gets the block glyphs
/// flattened; every other terminal gets the underlines dotted and the glyphs as they are.
pub(in crate::tui) fn to_terminal(buf: &mut Buffer, map: &FrameMap, apple_terminal: bool) {
    if apple_terminal {
        let thumbs: Vec<Rect> = map.scrollbars.iter().map(thumb).collect();
        flatten(buf, &thumbs);
    } else {
        dot_underlines(buf);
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
/// - the thumb of the scrollbars (`█` or `│` inside one of `thumbs`), the selection bars
///   `▌` `▐` and the full bars of the dashboard (`▅▆▇█`) take their color as background;
/// - the half rows `▄ ▀ ▗ ▝` and the short bars `▁▂▃` lose their glyph and keep the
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
        "█" | "▌" | "▐" | "▅" | "▆" | "▇" => paint(cell),
        "│" if in_thumb => paint(cell),
        "▄" | "▀" | "▗" | "▝" | "▁" | "▂" | "▃" => {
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
        to_terminal(&mut buf, &map, true);
        let symbols: Vec<&str> = (0..4).map(|y| buf[(0, y)].symbol()).collect();
        assert_eq!(symbols, ["│", " ", " ", "│"]);
        assert!(buf[(0, 1)].modifier.contains(Modifier::REVERSED));
        assert_eq!(buf[(0, 0)].bg, Color::Reset);
    }

    #[test]
    fn selection_bars_and_tall_bars_become_background() {
        let mut buf = buffer(&[
            ("▌", fg(Color::Red)),
            ("▐", fg(Color::Red)),
            ("▅", fg(Color::Cyan)),
            ("▇", fg(Color::Cyan)),
        ]);
        flatten(&mut buf, &[]);
        for x in 0..4 {
            assert_eq!(buf[(x, 0)].symbol(), " ");
        }
        assert_eq!((buf[(0, 0)].bg, buf[(2, 0)].bg), (Color::Red, Color::Cyan));
    }

    #[test]
    fn half_rows_and_short_bars_keep_the_background() {
        let style = Style::new().fg(Color::Red).bg(Color::Blue);
        let mut buf = buffer(&[
            ("▄", style),
            ("▀", style),
            ("▗", style),
            ("▝", style),
            ("▂", style),
        ]);
        flatten(&mut buf, &[]);
        for x in 0..5 {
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
        to_terminal(&mut buf, &FrameMap::default(), false);
        assert_eq!(buf, before);
        to_terminal(&mut buf, &FrameMap::default(), true);
        assert_eq!(buf[(0, 0)].symbol(), " ");
        assert_eq!(buf[(1, 0)].symbol(), " ");
    }
}
