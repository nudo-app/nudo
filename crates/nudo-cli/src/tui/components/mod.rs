//! Pieces of the TUI that keep their own state and handle their own keys, apart from
//! `App`. Each one has the same shape: a state struct, `handle_key(..) -> Outcome<T>`, one
//! way to draw it, and tests that do not build an `App`. Drawing only reads the component:
//! one that scrolls returns how far the frame scrolled it, and its `drawn` keeps that once
//! the frame is on screen (see `tui::app::frame_map`). The drawing helpers that their popups
//! share with the rest of the view live here too, so that a component never reaches into
//! the view.

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Span, Text};

use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;

pub mod confirm;
pub mod help;
pub mod label_picker;
pub mod picker;
pub mod text_input;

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

/// Width of a popup, as far as the screen allows.
pub(in crate::tui) const POPUP_WIDTH: u16 = 50;

/// A centered popup for `rows` rows of text and its borders, as tall as the screen allows.
pub(in crate::tui) fn popup_area(area: Rect, rows: usize) -> Rect {
    let height = to_u16(rows).saturating_add(2).min(area.height);
    let width = POPUP_WIDTH.min(area.width);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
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
