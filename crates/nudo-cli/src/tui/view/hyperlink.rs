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

use std::fmt::Write as _;
use std::num::NonZeroU16;
use std::ops::Range;

use pulldown_cmark::{LinkType, Tag};
use ratatui::buffer::{Buffer, CellDiffOption, CellWidth};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Span;

use crate::tui::shared::text::{char_width, to_u16};

/// The schemes a hyperlink can have: web pages, mail and files.
const SCHEMES: [&str; 4] = ["http", "https", "mailto", "file"];

/// The longest destination a hyperlink can have, once encoded: terminals cap it near here.
const MAX_LEN: usize = 2048;

/// A piece of a link on one row of the laid-out text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::tui) struct Hyperlink {
    pub row: usize,
    /// The columns it takes on the row.
    pub cols: Range<usize>,
    /// The link it is a piece of: the pieces of a wrapped link share it.
    pub id: usize,
    /// Where it leads, as [`target`] gave it.
    pub url: String,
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

/// What the terminal is sent for the destination `dest`, if it can be a hyperlink: an
/// `http`, `https`, `mailto` or `file` URL, in any case, with no control character nor
/// whitespace, not longer than [`MAX_LEN`] bytes once its other non-ASCII characters are
/// percent-encoded. What comes back is printable ASCII only.
pub(in crate::tui) fn target(dest: &str) -> Option<String> {
    let (scheme, _) = dest.split_once(':')?;
    if !SCHEMES.iter().any(|s| s.eq_ignore_ascii_case(scheme)) {
        return None;
    }
    let mut url = String::with_capacity(dest.len());
    for c in dest.chars() {
        if c.is_control() || c.is_whitespace() {
            return None;
        }
        if c.is_ascii() {
            url.push(c);
        } else {
            for byte in c.encode_utf8(&mut [0; 4]).bytes() {
                let _ = write!(url, "%{byte:02X}");
            }
        }
    }
    (url.len() <= MAX_LEN).then_some(url)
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

/// The links of a text being laid out: the ones still waiting to be wrapped, by the chars
/// of the line they cover, and the ones already placed on rows.
#[derive(Debug, Default)]
pub(super) struct Marks {
    open: Vec<(Range<usize>, String)>,
    pub links: Vec<Hyperlink>,
    next_id: usize,
}

impl Marks {
    /// The chars `chars` of the line being built lead to `url`.
    fn open(&mut self, chars: Range<usize>, url: String) {
        if !chars.is_empty() {
            self.open.push((chars, url));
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
/// width; `None` for the whitespace the wrap dropped at a break. The rows hold the chars of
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
        for c in spans.iter().flat_map(|span| span.content.chars()) {
            if c != ' ' {
                while source.next_if(|s| s.is_whitespace()).is_some() {
                    at.push(None);
                }
            }
            source.next();
            let width = char_width(c);
            at.push(Some((row, col, width)));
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
    for link in links {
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

    #[test]
    fn web_mail_and_file_urls_can_be_hyperlinks_in_any_case() {
        for dest in [
            "http://a.b/c",
            "HTTPS://a.b/c?d=e;f#g",
            "mailto:me@a.b",
            "File:///tmp/a.png",
        ] {
            assert_eq!(target(dest).as_deref(), Some(dest));
        }
    }

    #[test]
    fn other_destinations_cannot() {
        for dest in [
            "javascript:alert(1)",
            "./notes.md",
            "#x",
            "",
            "https://a.b/\x1b]8;;evil\x1b\\",
            "https://a.b/\x07",
            "https://a.b/\u{9c}",
            "https://a.b/c d",
            "https://a.b/\u{2028}",
        ] {
            assert_eq!(target(dest), None, "{dest:?}");
        }
        let long = format!("https://a.b/{}", "x".repeat(MAX_LEN - 12));
        assert_eq!(long.len(), MAX_LEN);
        assert!(target(&long).is_some());
        assert_eq!(target(&format!("{long}x")), None);
        let encoded_too_long = format!("https://a.b/{}", "ñ".repeat(MAX_LEN / 6));
        assert!(encoded_too_long.len() <= MAX_LEN);
        assert_eq!(target(&encoded_too_long), None);
    }

    #[test]
    fn other_characters_are_percent_encoded() {
        assert_eq!(
            target("https://es.wikipedia.org/wiki/Año").as_deref(),
            Some("https://es.wikipedia.org/wiki/A%C3%B1o")
        );
    }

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
            links.open(from..to, "https://x".into());
        }
        links.place(text, &rows, 0, indents);
        links
            .links
            .into_iter()
            .map(|l| (l.row, l.cols, l.id))
            .collect()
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
        marks.open(0..1, "https://a".into());
        marks.open(1..2, "https://b".into());
        marks.place("ab", &rows, 3, &[]);
        marks.open(0..2, "https://c".into());
        marks.place("ab", &rows, 4, &[]);
        let ids: Vec<(usize, usize)> = marks.links.iter().map(|l| (l.row, l.id)).collect();
        assert_eq!(ids, [(3, 0), (3, 1), (4, 2)]);
        assert_eq!(count(&marks.links), 3);
        assert_eq!(count(&[]), 0);
    }

    fn link(row: usize, cols: Range<usize>) -> Hyperlink {
        Hyperlink {
            row,
            cols,
            id: 7,
            url: "https://x".into(),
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
                url: "https://x".into()
            }
        );
    }
}
