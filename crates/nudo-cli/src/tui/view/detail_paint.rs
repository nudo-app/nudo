//! Painting the lines of the detail: only the ones on screen when none needs wrapping, which
//! is almost always, since the detail lays every line out to fit its width.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget, Wrap};

use super::detail::DetailLine;
use crate::tui::app::select::TextRow;
use crate::tui::shared::text::to_u16;

/// Every line fits `width`, so the paragraph would not wrap any.
pub(super) fn all_fit(lines: &[DetailLine], width: u16) -> bool {
    width > 0
        && lines
            .iter()
            .all(|(line, _)| line.width() <= usize::from(width))
}

/// The paragraph of `lines`, wrapped by word.
fn paragraph(lines: &[DetailLine]) -> Paragraph<'static> {
    Paragraph::new(
        lines
            .iter()
            .map(|(line, _)| line.clone())
            .collect::<Vec<Line<'static>>>(),
    )
    .wrap(Wrap { trim: false })
}

/// How many rows `lines` take in `width` columns, `fits` being [`all_fit`].
pub(super) fn rows(lines: &[DetailLine], fits: bool, width: u16) -> usize {
    if fits {
        lines.len()
    } else {
        paragraph(lines).line_count(width)
    }
}

/// Paints `lines` in `area`, from the row `scroll`. With `fits` (see [`all_fit`]) only the
/// lines that show are copied and none is wrapped; else the whole paragraph is, and scrolled.
pub(super) fn paint(lines: &[DetailLine], fits: bool, area: Rect, scroll: usize, buf: &mut Buffer) {
    if !fits {
        paragraph(lines)
            .scroll((to_u16(scroll), 0))
            .render(area, buf);
        return;
    }
    let from = scroll.min(lines.len());
    let to = (from + usize::from(area.height)).min(lines.len());
    let shown: Vec<Line<'static>> = lines[from..to].iter().map(|(l, _)| l.clone()).collect();
    Paragraph::new(shown).render(area, buf);
}

/// The rows to select and copy from `lines`, the title's last line as `title_text` says
/// (the line without the labels beside it), if it does.
pub(super) fn text_rows(
    lines: &[DetailLine],
    title_text: Option<&(usize, Line<'static>)>,
) -> Vec<TextRow> {
    (lines.iter().enumerate())
        .map(|(at, (line, join))| match title_text {
            Some((title, plain)) if *title == at => TextRow::new(plain, *join),
            _ => TextRow::new(line, *join),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use ratatui::style::{Color, Style};

    use super::*;
    use crate::tui::shared::text::Join;

    fn lines(n: usize) -> Vec<DetailLine> {
        (0..n)
            .map(|i| {
                let style = Style::new().fg(Color::Indexed(u8::try_from(i).unwrap()));
                (Line::styled(format!("line {i}"), style), Join::Break)
            })
            .collect()
    }

    #[test]
    fn painting_the_visible_lines_paints_what_the_whole_paragraph_does() {
        let all = lines(40);
        let area = Rect::new(2, 1, 20, 10);
        assert!(all_fit(&all, area.width));
        for scroll in [0, 7, 30] {
            let mut fast = Buffer::empty(Rect::new(0, 0, 24, 12));
            paint(&all, true, area, scroll, &mut fast);
            let mut slow = Buffer::empty(Rect::new(0, 0, 24, 12));
            paragraph(&all)
                .scroll((to_u16(scroll), 0))
                .render(area, &mut slow);
            assert_eq!(fast, slow, "scrolled by {scroll}");
        }
    }

    #[test]
    fn a_line_too_wide_takes_the_wrapping_path() {
        let mut all = lines(5);
        all.push((
            Line::raw("a line that is much wider than the area"),
            Join::Break,
        ));
        let area = Rect::new(0, 0, 12, 4);
        assert!(!all_fit(&all, area.width));
        assert!(rows(&all, false, area.width) > all.len());
        assert_eq!(rows(&all[..5], true, area.width), 5);
    }
}
