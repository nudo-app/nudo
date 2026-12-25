//! Pieces of the TUI that keep their own state and handle their own keys, apart from
//! `App`. Each one has the same shape: a state struct, `handle_key(..) -> Outcome<T>`, one
//! way to draw it, and tests that do not build an `App`. Drawing only reads the component:
//! one that scrolls returns how far the frame scrolled it, and its `drawn` keeps that once
//! the frame is on screen (see `tui::app::frame_map`). The drawing helpers that their popups
//! share with the rest of the view live here too, so that a component never reaches into
//! the view.

use ratatui::style::Style;
use ratatui::text::{Span, Text};

use crate::tui::shared::theme::Theme;

pub mod color_picker;
pub mod confirm;
pub mod help;
pub mod invitations;
pub mod label_picker;
pub mod news;
pub mod panel;
pub mod picker;
pub mod text_input;
pub mod versions;

/// What a component did with a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T> {
    /// Not one of its keys: the caller may use it.
    Ignored,
    /// Handled; the component stays as it is on screen.
    Consumed,
    /// Closed without a result (Esc).
    Cancel,
    /// The user confirmed. Whether the component closes is the caller's decision.
    Submit(T),
}

/// Puts the selection bar on the cell at `x`, `y` of a popup's list: its first column, which
/// the padding keeps blank, on the selected row.
pub(in crate::tui) fn put_selection_bar(
    buf: &mut ratatui::buffer::Buffer,
    (x, y): (u16, u16),
    theme: Theme,
) {
    if let Some(cell) = buf.cell_mut((x, y)) {
        cell.set_symbol("▌").set_fg(theme.accent());
    }
}

/// Puts the selection bar in the first column of a row, which every row keeps blank.
pub(in crate::tui) fn with_selection_bar(mut text: Text<'_>, theme: Theme) -> Text<'_> {
    let bar = Style::new().fg(theme.accent());
    for line in &mut text.lines {
        if let Some(first) = line.spans.first_mut()
            && let Some(rest) = first.content.strip_prefix(' ')
        {
            first.content = rest.to_string().into();
            line.spans.insert(0, Span::styled("▌", bar));
        }
    }
    text
}
