//! What the header shows of the search and the filters of the list: what is searched for,
//! the labels of the label filter as pills and which completed tasks show, each with the
//! `✕` that clears it, in pieces that flow onto more lines when they do not fit one.

use nudo_core::model::Rgb;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::tui::app::frame_map::HeaderButton;
use crate::tui::shared::pill;
use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;
use crate::tui::view::header::HeaderProps;

/// What the header shows of the label filter.
#[derive(Debug, Clone, Copy)]
pub(in crate::tui) struct FilterProps<'a> {
    /// The labels the list is filtered by, with their colors.
    pub labels: &'a [(String, Rgb)],
    /// The list is on screen: the buttons that filter it by labels and clear the filter
    /// show.
    pub buttons: bool,
    pub theme: Theme,
}

/// What clears the filter.
const CLEAR: &str = "✕";

/// A piece of the filters' line that never splits: the search with its `✕`, a label's pill
/// (the last with the `✕` that clears them all) or the completed tasks' filter with its `✕`.
pub(super) struct Piece {
    /// Columns before it when it follows another on the same line.
    gap: usize,
    spans: Vec<Span<'static>>,
    /// Its buttons: their first column within it, their width and what they do.
    buttons: Vec<(usize, usize, HeaderButton)>,
    /// Where the cursor of the search being typed is within it.
    caret: Option<usize>,
}

impl Piece {
    fn new(gap: usize) -> Self {
        Self {
            gap,
            spans: Vec::new(),
            buttons: Vec::new(),
            caret: None,
        }
    }

    fn width(&self) -> usize {
        self.spans.iter().map(Span::width).sum()
    }

    /// Adds `span`, and returns the column it starts at.
    fn push(&mut self, span: Span<'static>) -> usize {
        let at = self.width();
        self.spans.push(span);
        at
    }

    /// Adds `span` as a button that does `which`.
    fn button(&mut self, span: Span<'static>, which: HeaderButton) {
        let width = span.width();
        let at = self.push(span);
        self.buttons.push((at, width, which));
    }
}

/// The filters laid out: their lines, their buttons (row, first column, width, what they
/// do) and the cursor of the search being typed (column, row).
pub(super) struct Laid {
    pub lines: Vec<Line<'static>>,
    pub buttons: Vec<(u16, u16, u16, HeaderButton)>,
    pub caret: Option<(u16, u16)>,
}

/// The pieces of what the list is searched and filtered by: what is searched for, with the
/// `✕` that clears it; the labels of the filter as pills, each of which takes itself off
/// the filter when clicked, then the `✕` that clears them; and which completed tasks show,
/// which a click moves on, with the `✕` that hides them. With a `room`, the columns of a
/// line, a search wider than it shows only the part around its cursor (see [`window`]).
pub(super) fn pieces(props: &HeaderProps, room: Option<usize>) -> Vec<Piece> {
    let mut pieces = Vec::new();
    if let Some(text) = props.search {
        pieces.push(search_piece(props, text, room));
    }
    pieces.extend(label_pieces(&props.filter, props.icons));
    if let Some(completed) = &props.completed {
        pieces.push(completed_piece(&props.filter, completed));
    }
    pieces
}

/// The `✕` that clears a filter.
fn clear(theme: Theme) -> Span<'static> {
    Span::styled(CLEAR, Style::new().fg(theme.accent()))
}

/// What is searched for, `text`, with the cursor in it while it is typed and the `✕` that
/// clears it. Wider than `room`, it shows the part with the cursor, or its start when it
/// is not being typed.
fn search_piece(props: &HeaderProps, text: &str, room: Option<usize>) -> Piece {
    let filter = &props.filter;
    let theme = filter.theme;
    let mut piece = Piece::new(2);
    // The `/` before it, and the `✕` after it with its gap.
    let around = 1 + if filter.buttons { 1 + CLEAR.width() } else { 0 };
    let cursor = props.search_cursor.map(|at| at.min(text.len()));
    let (shown, caret) = match room {
        Some(room) => window(text, cursor.unwrap_or(0), room.saturating_sub(around)),
        None => {
            let at = cursor.unwrap_or(0);
            (text.to_string(), text.get(..at).unwrap_or(text).width())
        }
    };
    let span = Span::styled(format!("/{shown}"), Style::new().fg(theme.warning()));
    if filter.buttons {
        // A click on it types in it again.
        piece.button(span, HeaderButton::Search);
    } else {
        piece.push(span);
    }
    if cursor.is_some() {
        piece.caret = Some(1 + caret);
        // Empty while it is typed, a faint word says what it is for; it is not text.
        if text.is_empty() {
            piece.push(Span::styled(fl!("tui-hint-search"), theme.dim()));
        }
    }
    if filter.buttons {
        piece.push(Span::raw(" "));
        piece.button(clear(theme), HeaderButton::ClearSearch);
    }
    piece
}

/// The part of `text` that fits `room` columns with the cursor, at byte `at`, in it, and
/// the cursor's column within that part. All of it when it fits with a column for a cursor
/// at its end; else a `…` stands for each cut side, and the part keeps as much as fits
/// before the cursor and then after it.
fn window(text: &str, at: usize, room: usize) -> (String, usize) {
    let (before, after) = text.split_at(at);
    if text.width() < room {
        return (text.to_string(), before.width());
    }
    let before: Vec<char> = before.chars().collect();
    let after: Vec<char> = after.chars().collect();
    let char_width = |c: char| c.width().unwrap_or(0);
    // The cell under the cursor: its character's, or a blank one after the text.
    let (mut start, mut end) = (before.len(), usize::from(!after.is_empty()));
    let mut used = after.first().map_or(1, |&c| char_width(c));
    let cuts = |start: usize, end: usize| usize::from(start > 0) + usize::from(end < after.len());
    while start > 0 {
        let w = char_width(before[start - 1]);
        if used + w + cuts(start - 1, end) > room {
            break;
        }
        used += w;
        start -= 1;
    }
    while end < after.len() {
        let w = char_width(after[end]);
        if used + w + cuts(start, end + 1) > room {
            break;
        }
        used += w;
        end += 1;
    }
    let mut shown = String::new();
    if start > 0 {
        shown.push('…');
    }
    shown.extend(&before[start..]);
    let caret = shown.width();
    shown.extend(&after[..end]);
    if end < after.len() {
        shown.push('…');
    }
    (shown, caret)
}

/// The labels of the filter as pills (with round caps when `rounded`), each a button that
/// takes it off the filter, the last followed by the `✕` that clears them all.
fn label_pieces(filter: &FilterProps, rounded: bool) -> Vec<Piece> {
    let theme = filter.theme;
    let last = filter.labels.len().saturating_sub(1);
    let mut pieces = Vec::new();
    for (i, (name, color)) in filter.labels.iter().enumerate() {
        let mut piece = Piece::new(if i == 0 { 2 } else { 1 });
        let (bg, fg) = theme.label_pill(*color);
        for span in pill::pill(name, bg, fg, rounded) {
            piece.push(span);
        }
        if filter.buttons {
            let width = piece.width();
            piece.buttons.push((0, width, HeaderButton::RemoveLabel(i)));
            if i == last {
                piece.push(Span::raw(" "));
                piece.button(clear(theme), HeaderButton::ClearLabels);
            }
        }
        pieces.push(piece);
    }
    pieces
}

/// Which completed tasks show, `completed`: the faint name of the filter and its value in
/// the text's color, a button that moves it on, and the `✕` that hides them.
fn completed_piece(filter: &FilterProps, completed: &str) -> Piece {
    let theme = filter.theme;
    let mut piece = Piece::new(2);
    let text = fl!("tui-header-done", what = completed);
    match text.rfind(completed) {
        Some(at) => {
            let (name, value) = text.split_at(at);
            piece.push(Span::styled(name.to_string(), theme.dim()));
            piece.push(Span::styled(value.to_string(), theme.text()));
        }
        None => {
            piece.push(Span::styled(text, theme.dim()));
        }
    }
    if filter.buttons {
        let width = piece.width();
        piece.buttons.push((0, width, HeaderButton::CycleDone));
        piece.push(Span::raw(" "));
        piece.button(clear(theme), HeaderButton::ResetDone);
    }
    piece
}

/// Columns the pieces take on one line, with the gaps between them.
pub(super) fn one_line_width(pieces: &[Piece]) -> usize {
    pieces
        .iter()
        .enumerate()
        .map(|(i, p)| p.width() + if i == 0 { 0 } else { p.gap })
        .sum()
}

/// Lays the pieces out from column `margin` on lines of `width` columns: a piece that does
/// not fit after the others goes to the next line, whole.
pub(super) fn lay_out(pieces: Vec<Piece>, margin: usize, width: usize) -> Laid {
    let mut laid = Laid {
        lines: Vec::new(),
        buttons: Vec::new(),
        caret: None,
    };
    let mut line: Vec<Span<'static>> = Vec::new();
    let mut x = margin;
    for piece in pieces {
        let first = line.is_empty();
        let gap = if first { 0 } else { piece.gap };
        if !first && x + gap + piece.width() > width {
            laid.lines.push(Line::from(std::mem::take(&mut line)));
            x = margin;
        }
        if line.is_empty() {
            line.push(Span::raw(" ".repeat(margin)));
        } else {
            line.push(Span::raw(" ".repeat(piece.gap)));
            x += piece.gap;
        }
        let row = to_u16(laid.lines.len());
        for &(at, w, which) in &piece.buttons {
            laid.buttons.push((row, to_u16(x + at), to_u16(w), which));
        }
        if let Some(at) = piece.caret {
            laid.caret = Some((to_u16(x + at), row));
        }
        x += piece.width();
        line.extend(piece.spans);
    }
    if !line.is_empty() {
        laid.lines.push(Line::from(line));
    }
    laid
}
