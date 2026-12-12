//! Showing the text selected with the mouse, in the detail and in a task of the list.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::Line;

use super::detail::DetailLine;
use crate::tui::app::select::{Selection, TextRow, text_rows};
use crate::tui::shared::text::to_u16;

/// Shows `selection` reversed over the `lines` of the detail on screen from the row
/// `scroll`, with the title's plain line. Only their rows are built: the rest is built when
/// the mouse asks for it.
pub(super) fn reverse_lines(
    selection: Option<&Selection>,
    (lines, title): (&[DetailLine], Option<&(usize, Line<'static>)>),
    scroll: usize,
    inner: Rect,
    buf: &mut Buffer,
) {
    let Some(selection) = selection else {
        return;
    };
    let rows = text_rows(lines, title, scroll..scroll + usize::from(inner.height));
    reverse(selection, (&rows, scroll), scroll, inner, buf);
}

/// Shows `selection` reversed over the rows drawn in `inner`, up to the end of each row's
/// text; `first` is the row of the text at the top of `inner`, and `rows` are the rows of
/// the text from `from` on (all of them from 0, or only the ones on screen). A selection
/// made at another width means nothing once the text is laid out again.
pub(super) fn reverse(
    selection: &Selection,
    (rows, from): (&[TextRow], usize),
    first: usize,
    inner: Rect,
    buf: &mut Buffer,
) {
    if selection.width != inner.width {
        return;
    }
    for y in 0..inner.height {
        let row = first + usize::from(y);
        let (Some(text), Some((from, to))) = (
            row.checked_sub(from).and_then(|at| rows.get(at)),
            selection.columns(row),
        ) else {
            continue;
        };
        let end = to.min(text.width().saturating_sub(1));
        if text.width() == 0 || from > end {
            continue;
        }
        for col in from..=end.min(usize::from(inner.width) - 1) {
            if text.is_drawn(col) {
                continue;
            }
            let cell = &mut buf[(inner.x + to_u16(col), inner.y + y)];
            cell.set_style(cell.style().add_modifier(Modifier::REVERSED));
        }
    }
}
