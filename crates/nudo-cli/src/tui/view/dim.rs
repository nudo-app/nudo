//! The darkening of what a popup, a question or the draft of a new task is over.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use crate::tui::shared::theme::Theme;

/// Darkens every cell of `area`, for a popup over it: the colors go most of the way to
/// the terminal's background (see [`Theme::darkened`]), and bold, reversed and blinking
/// text lose those.
pub(super) fn dim_behind(buf: &mut Buffer, area: Rect, theme: Theme) {
    dim(buf, area, None, |color, fg| theme.darkened(color, fg));
}

/// [`dim_behind`] but for the cells of `keep`, if any.
pub(super) fn dim_behind_except(buf: &mut Buffer, area: Rect, keep: Option<Rect>, theme: Theme) {
    dim(buf, area, keep, |color, fg| theme.darkened(color, fg));
}

/// Darkens every cell of `area` but those of `keep` by the lighter share of the draft of a
/// new task (see [`Theme::draft_dimmed`]): the draft stays as it is, and the rest of the
/// screen is still in sight.
pub(super) fn dim_around(buf: &mut Buffer, area: Rect, keep: Option<Rect>, theme: Theme) {
    dim(buf, area, keep, |color, fg| theme.draft_dimmed(color, fg));
}

fn dim(buf: &mut Buffer, area: Rect, keep: Option<Rect>, by: impl Fn(Color, bool) -> Color) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if keep.is_some_and(|keep| keep.contains((x, y).into())) {
                continue;
            }
            let cell = &mut buf[(x, y)];
            let (fg, bg) = (by(cell.fg, true), by(cell.bg, false));
            cell.set_fg(fg).set_bg(bg);
            // Bold and reversed text would stand out of the dark.
            cell.modifier
                .remove(Modifier::BOLD | Modifier::REVERSED | Modifier::SLOW_BLINK);
        }
    }
}
