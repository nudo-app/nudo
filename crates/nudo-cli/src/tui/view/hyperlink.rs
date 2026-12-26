//! Links in notes and comments that the terminal opens itself: OSC 8 hyperlinks.
//!
//! The Markdown renderer records where each link's text lands among the rows it lays out
//! ([`Marks`]), and the detail wraps every cell of those columns in an OSC 8 sequence once
//! it has drawn them ([`apply`]). Ratatui has no hyperlink type and drops control
//! characters from the spans it renders, so the sequence goes straight into each cell's
//! symbol, with the cell's real width forced. Each cell carries the whole link, so a
//! partial redraw (a selection, a highlight) still sends a cell that opens it.
//!
//! Stored text reaches the terminal this way without ratatui's filter: only the
//! destinations [`target`] lets through can (see ADR 0032).

use std::ffi::OsString;
use std::num::NonZeroU16;
use std::ops::Range;

use pulldown_cmark::{LinkType, Tag};
use ratatui::buffer::{Buffer, Cell, CellDiffOption, CellWidth};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;
use unicode_segmentation::UnicodeSegmentation;

use crate::tui::shared::links::OpenUrl;
use crate::tui::shared::text::{grapheme_width, to_u16};

/// A piece of a link on one row of the laid-out text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::tui) struct Hyperlink {
    pub row: usize,
    /// The columns it takes on the row.
    pub cols: Range<usize>,
    /// The link it is a piece of: the pieces of a wrapped link share it.
    pub id: usize,
    /// Where it leads, as [`target`] gave it.
    pub url: OpenUrl,
}

impl Hyperlink {
    /// The same piece, `rows` lower, `cols` further right, and its id `ids` further on.
    pub(super) fn shifted(self, rows: usize, cols: usize, ids: usize) -> Self {
        Self {
            row: self.row + rows,
            cols: self.cols.start + cols..self.cols.end + cols,
            id: self.id + ids,
            url: self.url,
        }
    }
}

/// The number of links `links` has pieces of, to number the next ones after them.
pub(super) fn count(links: &[Hyperlink]) -> usize {
    links.iter().map(|l| l.id + 1).max().unwrap_or(0)
}

/// What the terminal is sent for the destination `dest`, if it can be a hyperlink: see
/// [`OpenUrl::parse`].
pub(in crate::tui) fn target(dest: &str) -> Option<OpenUrl> {
    OpenUrl::parse(dest)
}

/// Where the link or image `tag` leads, as written; with its scheme, which an email
/// autolink comes without.
pub(super) fn destination(tag: Tag) -> String {
    match tag {
        Tag::Link {
            link_type: LinkType::Email,
            dest_url,
            ..
        } => format!("mailto:{dest_url}"),
        Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => dest_url.into_string(),
        _ => String::new(),
    }
}

/// Links waiting to be placed, by the chars of the line they cover: what
/// [`Marks::take_open`] gives and [`Marks::restore_open`] takes back.
pub(super) type OpenLinks = Vec<(Range<usize>, OpenUrl)>;

/// The links of a text being laid out: the ones still waiting to be wrapped, by the chars
/// of the line they cover, and the ones already placed on rows.
#[derive(Debug, Default)]
pub(super) struct Marks {
    open: OpenLinks,
    pub links: Vec<Hyperlink>,
    next_id: usize,
}

impl Marks {
    /// The chars `chars` of the line being built lead to `url`.
    fn open(&mut self, chars: Range<usize>, url: OpenUrl) {
        if !chars.is_empty() {
            self.open.push((chars, url));
        }
    }

    /// Takes the links waiting to be placed, for a piece of text that is laid out later
    /// (a table cell).
    pub(super) fn take_open(&mut self) -> OpenLinks {
        std::mem::take(&mut self.open)
    }

    /// Gives back links taken with [`Self::take_open`], `shift` chars further on: their
    /// text now starts `shift` chars into the line being built.
    pub(super) fn restore_open(&mut self, open: OpenLinks, shift: usize) {
        for (chars, url) in open {
            self.open(chars.start + shift..chars.end + shift, url);
        }
    }

    /// Makes `spans` from `from` on, which end the line being built, a link to `dest` in
    /// `style`, if the terminal can open it ([`target`]); whether it can.
    pub(super) fn mark(
        &mut self,
        spans: &mut [Span<'static>],
        from: usize,
        dest: &str,
        style: Style,
    ) -> bool {
        let Some(url) = target(dest) else {
            return false;
        };
        let chars = |spans: &[Span]| spans.iter().map(|s| s.content.chars().count()).sum();
        let start: usize = chars(&spans[..from]);
        let end: usize = start + chars(&spans[from..]);
        for span in &mut spans[from..] {
            span.style = span.style.patch(style);
        }
        self.open(start..end, url);
        true
    }

    /// Places the open links on `rows`, the line `source` wrapped as
    /// [`wrap_spans_spaced`](crate::tui::shared::text::wrap_spans_spaced) wraps it, that go
    /// to the output from its row `first` on, each after the `indents` of its row.
    pub(super) fn place(
        &mut self,
        source: &str,
        rows: &[(Vec<Span<'static>>, bool)],
        first: usize,
        indents: &[usize],
    ) {
        let at = positions(source, rows);
        for (n, (chars, url)) in self.open.drain(..).enumerate() {
            let id = self.next_id + n;
            let mut pieces: Vec<Hyperlink> = Vec::new();
            for (row, col, width) in chars.filter_map(|c| at.get(c).copied().flatten()) {
                match pieces.last_mut() {
                    Some(last) if last.row == row => last.cols.end = col + width,
                    _ => pieces.push(Hyperlink {
                        row,
                        cols: col..col + width,
                        id,
                        url: url.clone(),
                    }),
                }
            }
            self.links.extend(
                (pieces.into_iter())
                    .filter(|piece| !piece.cols.is_empty())
                    .map(|piece| {
                        let indent = indents.get(piece.row).copied().unwrap_or(0);
                        piece.shifted(first, indent, 0)
                    }),
            );
        }
        self.next_id = count(&self.links).max(self.next_id);
    }
}

/// Where each char of `source` is once wrapped into `rows`: its row, its column and its
/// width; `None` for the whitespace the wrap dropped at a break. The first char of a
/// grapheme takes the grapheme's width and the rest none. The rows hold the chars of
/// `source` in order, with every whitespace char as one space, less the whitespace at the
/// start of a row and at the end of the text.
fn positions(
    source: &str,
    rows: &[(Vec<Span<'static>>, bool)],
) -> Vec<Option<(usize, usize, usize)>> {
    let mut source = source.chars().peekable();
    let mut at = Vec::new();
    for (row, (spans, _)) in rows.iter().enumerate() {
        let mut col = 0;
        for g in spans.iter().flat_map(|span| span.content.graphemes(true)) {
            if g != " " {
                while source.next_if(|s| s.is_whitespace()).is_some() {
                    at.push(None);
                }
            }
            let width = grapheme_width(g);
            at.push(Some((row, col, width)));
            // The rest of its chars take no columns.
            for _ in 1..g.chars().count() {
                at.push(Some((row, col + width, 0)));
            }
            source.by_ref().take(g.chars().count()).for_each(drop);
            col += width;
        }
    }
    at
}

/// Makes the cells of `links` that are on screen hyperlinks, the text's rows being drawn in
/// `inner` from row `scroll` on. Called after the text and its selection are drawn, as it
/// keeps each cell's symbol and style.
///
/// A cell keeps the forced width until it is reset: every frame starts from reset cells,
/// and an overlay drawn over the detail must start with `Clear`, or it inherits the width.
pub(super) fn apply(buf: &mut Buffer, inner: Rect, scroll: usize, links: &[Hyperlink]) {
    // A file link is left to nudo, which may ask before opening it.
    for link in links.iter().filter(|link| !link.url.names_file()) {
        let Some(y) = (link.row.checked_sub(scroll)).filter(|y| *y < usize::from(inner.height))
        else {
            continue;
        };
        let end = link.cols.end.min(usize::from(inner.width));
        let y = inner.y + to_u16(y);
        let mut col = link.cols.start;
        while col < end {
            col += wrap_cell(buf, (inner.x + to_u16(col), y), link);
        }
    }
}

/// Wraps the cell at `at` in the OSC 8 sequence of `link`, and gives its width.
fn wrap_cell(buf: &mut Buffer, at: (u16, u16), link: &Hyperlink) -> usize {
    let cell = &mut buf[at];
    let symbol = cell.symbol().to_string();
    let width = symbol.cell_width().max(1);
    let Hyperlink { id, url, .. } = link;
    cell.set_symbol(&format!(
        "\x1b]8;id=nudo-{id};{url}\x1b\\{symbol}\x1b]8;;\x1b\\"
    ));
    if let Some(width) = NonZeroU16::new(width) {
        cell.set_diff_option(CellDiffOption::ForcedWidth(width));
    }
    usize::from(width)
}

/// Whether the terminal that `env` describes knows the underline styles (`CSI 4:4 m`). An
/// exclusion list: only the terminals known to misread the sequence are left out. Apple's
/// Terminal.app reads `4:4` as SGR 44, a blue background, so it keeps the plain underline.
pub(in crate::tui) fn knows_underline_styles(env: impl Fn(&str) -> Option<OsString>) -> bool {
    env("TERM_PROGRAM").is_none_or(|program| program != "Apple_Terminal")
}

/// Draws the underlines of `buf` dotted: every underlined cell of the TUI is a link, and
/// the terminals that know the underline styles (`CSI 4:4 m`, from kitty) draw it as a row
/// of dots; the others keep the plain line of the underline that ratatui asked for first.
/// Called on the frame on its way to the terminal, after everything else is drawn: the
/// sequence goes in the cell's symbol, so it is no text for the tests to read.
pub(in crate::tui) fn dot_underlines(buf: &mut Buffer) {
    let area = buf.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            dot_cell(&mut buf[(x, y)]);
        }
    }
}

/// Puts the dotted underline in front of the symbol of `cell`, if it is underlined. A cell
/// the backend skips is left alone, and one that has no forced width yet gets its own, as
/// the sequence takes no column.
fn dot_cell(cell: &mut Cell) {
    if !cell.modifier.contains(Modifier::UNDERLINED)
        || cell.symbol().is_empty()
        || matches!(cell.diff_option, CellDiffOption::Skip)
    {
        return;
    }
    let symbol = cell.symbol().to_string();
    let width = symbol.cell_width().max(1);
    cell.set_symbol(&format!("{DOTTED}{symbol}"));
    if let (CellDiffOption::None, Some(width)) = (cell.diff_option, NonZeroU16::new(width)) {
        cell.set_diff_option(CellDiffOption::ForcedWidth(width));
    }
}

/// The underline style of a row of dots (kitty's extension of SGR 4).
const DOTTED: &str = "\x1b[4:4m";

/// The text a cell shows, without the OSC 8 sequence [`apply`] wraps it in.
#[cfg(test)]
pub(in crate::tui) fn visible(symbol: &str) -> &str {
    symbol
        .strip_prefix("\x1b]8;")
        .and_then(|rest| rest.split_once("\x1b\\"))
        .and_then(|(_, rest)| rest.strip_suffix("\x1b]8;;\x1b\\"))
        .unwrap_or(symbol)
}

#[cfg(test)]
mod tests {
    use ratatui::style::{Modifier, Style};

    use super::*;
    use crate::tui::shared::text::wrap_spans_spaced;
    use crate::tui::tests::fixture::open_url;

    /// Wraps `text` at `width` and places a link over each of `marks`, the chars from the
    /// first to before the second.
    fn placed(
        text: &str,
        width: usize,
        marks: &[(usize, usize)],
        indents: &[usize],
    ) -> Vec<(usize, Range<usize>, usize)> {
        let rows = wrap_spans_spaced(vec![Span::raw(text.to_string())], width);
        let mut links = Marks::default();
        for &(from, to) in marks {
            links.open(from..to, open_url("https://x"));
        }
        links.place(text, &rows, 0, indents);
        links
            .links
            .into_iter()
            .map(|l| (l.row, l.cols, l.id))
            .collect()
    }

    #[test]
    fn a_link_after_an_emoji_sequence_starts_at_its_drawn_column() {
        // The family is five chars and two columns, then a space.
        assert_eq!(
            placed("👨\u{200d}👩\u{200d}👧 link", 40, &[(6, 10)], &[]),
            [(0, 3..7, 0)]
        );
    }

    #[test]
    fn a_link_on_one_row_takes_its_columns() {
        assert_eq!(
            placed("see the docs now", 40, &[(4, 12)], &[]),
            [(0, 4..12, 0)]
        );
    }

    #[test]
    fn a_wrapped_link_has_a_piece_on_each_row_with_one_id() {
        // "see the" / "docs now"
        assert_eq!(
            placed("see the docs now", 8, &[(4, 12), (13, 16)], &[]),
            [(0, 4..7, 0), (1, 0..4, 0), (1, 5..8, 1)]
        );
    }

    #[test]
    fn a_word_cut_in_the_middle_goes_on_across_rows() {
        assert_eq!(
            placed("abcdefghij", 4, &[(2, 9)], &[]),
            [(0, 2..4, 0), (1, 0..4, 0), (2, 0..1, 0)]
        );
    }

    #[test]
    fn whitespace_dropped_at_a_break_is_skipped() {
        // "one  two" / "three" / "four": the spaces at the start and at the breaks go,
        // and the tab is one column.
        assert_eq!(
            placed("  one\t two  three   four", 10, &[(2, 24)], &[]),
            [(0, 0..8, 0), (1, 0..5, 0), (2, 0..4, 0)]
        );
    }

    #[test]
    fn wide_characters_take_their_columns() {
        assert_eq!(placed("ver 日本語 ya", 40, &[(4, 7)], &[]), [(0, 4..10, 0)]);
    }

    #[test]
    fn links_go_after_the_indent_of_their_row() {
        assert_eq!(
            placed("see the docs now", 8, &[(4, 12)], &[2, 4]),
            [(0, 6..9, 0), (1, 4..8, 0)]
        );
    }

    #[test]
    fn ids_go_on_across_lines() {
        let mut marks = Marks::default();
        let rows = wrap_spans_spaced(vec![Span::raw("ab")], 10);
        marks.open(0..1, open_url("https://a"));
        marks.open(1..2, open_url("https://b"));
        marks.place("ab", &rows, 3, &[]);
        marks.open(0..2, open_url("https://c"));
        marks.place("ab", &rows, 4, &[]);
        let ids: Vec<(usize, usize)> = marks.links.iter().map(|l| (l.row, l.id)).collect();
        assert_eq!(ids, [(3, 0), (3, 1), (4, 2)]);
        assert_eq!(count(&marks.links), 3);
        assert_eq!(count(&[]), 0);
    }

    #[test]
    fn taken_links_come_back_where_they_were_or_shifted() {
        let rows = wrap_spans_spaced(vec![Span::raw("see the docs now")], 8);
        let mut never = Marks::default();
        never.open(4..12, open_url("https://x"));
        never.place("see the docs now", &rows, 0, &[]);
        let mut taken = Marks::default();
        taken.open(4..12, open_url("https://x"));
        let open = taken.take_open();
        taken.place("see the docs now", &rows, 0, &[]);
        assert_eq!(taken.links, []);
        taken.restore_open(open, 0);
        taken.place("see the docs now", &rows, 0, &[]);
        assert_eq!(taken.links, never.links);

        let rows = wrap_spans_spaced(vec![Span::raw("a: see")], 40);
        let mut shifted = Marks::default();
        shifted.restore_open(vec![(0..3, open_url("https://x"))], 3);
        shifted.place("a: see", &rows, 0, &[]);
        assert_eq!(
            shifted.links,
            [Hyperlink {
                id: 0,
                ..link(0, 3..6)
            }]
        );
    }

    fn link(row: usize, cols: Range<usize>) -> Hyperlink {
        Hyperlink {
            row,
            cols,
            id: 7,
            url: open_url("https://x"),
        }
    }

    const OPEN: &str = "\x1b]8;id=nudo-7;https://x\x1b\\";
    const CLOSE: &str = "\x1b]8;;\x1b\\";

    #[test]
    fn every_cell_of_a_link_on_screen_carries_it() {
        let area = Rect::new(0, 0, 10, 3);
        let mut buf = Buffer::empty(area);
        buf.set_string(1, 1, "ab日c", Style::new().add_modifier(Modifier::REVERSED));
        let inner = Rect::new(1, 1, 6, 2);
        apply(
            &mut buf,
            inner,
            4,
            &[link(4, 0..9), link(3, 0..2), link(6, 0..2)],
        );
        assert_eq!(buf[(1, 1)].symbol(), format!("{OPEN}a{CLOSE}"));
        assert_eq!(
            buf[(1, 1)].diff_option,
            CellDiffOption::ForcedWidth(NonZeroU16::MIN)
        );
        assert_eq!(buf[(3, 1)].symbol(), format!("{OPEN}日{CLOSE}"));
        assert_eq!(
            buf[(3, 1)].diff_option,
            CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap())
        );
        // The hidden half of the wide char is left alone.
        assert_eq!(buf[(4, 1)].diff_option, CellDiffOption::None);
        assert_eq!(visible(buf[(5, 1)].symbol()), "c");
        assert!(buf[(1, 1)].modifier.contains(Modifier::REVERSED));
        // Rows scrolled out and columns past the width are not touched.
        assert_eq!(buf[(7, 1)].diff_option, CellDiffOption::None);
        assert!((0..10).all(|x| buf[(x, 0)].symbol() == " " && buf[(x, 2)].symbol() == " "));
    }

    #[test]
    fn visible_strips_the_sequence_only() {
        assert_eq!(visible(&format!("{OPEN}日{CLOSE}")), "日");
        assert_eq!(visible("x"), "x");
        assert_eq!(visible("\x1b]8;"), "\x1b]8;");
    }

    #[test]
    fn shifting_moves_a_piece_and_its_id() {
        assert_eq!(
            link(1, 2..4).shifted(3, 2, 1),
            Hyperlink {
                row: 4,
                cols: 4..6,
                id: 8,
                url: open_url("https://x")
            }
        );
    }

    #[test]
    fn only_apple_terminal_does_not_know_the_underline_styles() {
        let with = |program: Option<&'static str>| {
            move |name: &str| (name == "TERM_PROGRAM").then(|| program.map(OsString::from))?
        };
        assert!(!knows_underline_styles(with(Some("Apple_Terminal"))));
        assert!(knows_underline_styles(with(Some("ghostty"))));
        assert!(knows_underline_styles(with(Some(""))));
        assert!(knows_underline_styles(with(None)));
    }

    #[test]
    fn underlined_cells_are_dotted_and_keep_their_width() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
        buf.set_string(
            0,
            0,
            "a界b",
            Style::new().add_modifier(Modifier::UNDERLINED),
        );
        dot_underlines(&mut buf);
        assert_eq!(buf[(0, 0)].symbol(), "\x1b[4:4ma");
        assert_eq!(
            buf[(0, 0)].diff_option,
            CellDiffOption::ForcedWidth(NonZeroU16::MIN)
        );
        // A wide character keeps its two columns.
        assert_eq!(buf[(1, 0)].symbol(), "\x1b[4:4m界");
        assert_eq!(
            buf[(1, 0)].diff_option,
            CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap())
        );
        assert_eq!(buf[(3, 0)].symbol(), "\x1b[4:4mb");
    }

    #[test]
    fn a_cell_with_no_underline_is_left_alone() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 2, 1));
        buf.set_string(0, 0, "ab", Style::new().add_modifier(Modifier::BOLD));
        let before = buf.clone();
        dot_underlines(&mut buf);
        assert_eq!(buf, before);
    }

    #[test]
    fn a_link_keeps_its_address_and_its_width_under_the_dots() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 3, 1));
        buf.set_string(0, 0, "abc", Style::new().add_modifier(Modifier::UNDERLINED));
        let link = Hyperlink {
            row: 0,
            cols: 0..3,
            id: 0,
            url: open_url("https://example.com"),
        };
        let area = buf.area;
        apply(&mut buf, area, 0, &[link]);
        let linked = buf[(0, 0)].clone();
        dot_underlines(&mut buf);
        assert_eq!(
            buf[(0, 0)].symbol(),
            format!("\x1b[4:4m{}", linked.symbol())
        );
        assert_eq!(buf[(0, 0)].diff_option, linked.diff_option);
    }
}
