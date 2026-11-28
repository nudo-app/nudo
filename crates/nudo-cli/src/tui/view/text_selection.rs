//! Showing the text selected with the mouse, in the detail and in a task of the list.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use crate::tui::app::select::{Selection, TextRow};
use crate::tui::shared::text::to_u16;

/// Shows `selection` reversed over the rows drawn in `inner`, up to the end of each row's
/// text; `first` is the index in `rows` of the first row of `inner`. A selection made at
/// another width means nothing once the text is laid out again.
pub(super) fn reverse(
    selection: &Selection,
    rows: &[TextRow],
    first: usize,
    inner: Rect,
    buf: &mut Buffer,
) {
    if selection.width != inner.width {
        return;
    }
    for y in 0..inner.height {
        let row = first + usize::from(y);
        let (Some(text), Some((from, to))) = (rows.get(row), selection.columns(row)) else {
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
