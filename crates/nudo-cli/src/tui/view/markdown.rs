//! Notes in the task detail: Markdown rendered as styled lines that fit the width.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, TextMergeStream};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::hyperlink::{self, Hyperlink, Marks};
use super::markdown_code;
use super::markdown_table::{self, Cell, Reading, Table};
use crate::theme::Markdown;
use crate::tui::shared::links::{Link, TaskRefs, link_ranges};
use crate::tui::shared::text::{self, Join};
use crate::tui::shared::theme::Theme;

/// What a path in inline code adds to the style of the code.
const UNDERLINE: Style = Style::new().add_modifier(Modifier::UNDERLINED);

/// Markdown laid out: its lines, each with how it follows the one above it, and the
/// pieces of the links on them that the terminal can open.
pub struct Rendered {
    pub rows: Vec<(Line<'static>, Join)>,
    pub links: Vec<Hyperlink>,
}

/// Renders `md` as lines no wider than `width`, each with how it follows the one above
/// it. Words wrap whole, so a URL that fits the width stays on one line. Links the
/// terminal can open (see [`hyperlink::target`]) show their text only and come back as
/// [`Hyperlink`]s. The short ids that `refs` knows are underlined as links, in text and
/// inline code; not in code blocks, URLs or links. So are the local paths that `refs` says
/// exist.
pub fn render_rows(md: &str, width: usize, theme: Theme, refs: &TaskRefs) -> Rendered {
    let mut writer = Writer {
        width: width.max(1),
        theme,
        md: theme.markdown(),
        refs,
        lines: Vec::new(),
        spans: Vec::new(),
        styles: Vec::new(),
        containers: Vec::new(),
        marker: None,
        lists: Vec::new(),
        link: None,
        marks: Marks::default(),
        code: None,
        table: None,
        blank: false,
    };
    let options =
        Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES;
    for event in TextMergeStream::new(Parser::new_ext(md, options)) {
        writer.event(event);
    }
    writer.flush();
    Rendered {
        rows: writer.lines,
        links: writer.marks.links,
    }
}

/// A block that indents what it holds.
enum Container {
    Quote,
    /// A list item, with the width of its marker.
    Item(usize),
}

struct Writer<'a> {
    width: usize,
    theme: Theme,
    /// The styles of the markdown, from the theme: what the terminal can open is underlined,
    /// links and bare URLs, or else the address beside a link; the short id of another task
    /// looks like a URL, it is a link too.
    md: Markdown,
    /// The short ids to underline, with the tasks they name.
    refs: &'a TaskRefs,
    lines: Vec<(Line<'static>, Join)>,
    /// The line being built, before wrapping.
    spans: Vec<Span<'static>>,
    styles: Vec<Style>,
    containers: Vec<Container>,
    /// Marker of the innermost list item, until its first line is out.
    marker: Option<Span<'static>>,
    /// Open lists: the next number of ordered ones.
    lists: Vec<Option<u64>>,
    /// Open link: its destination and where its text starts in `spans`.
    link: Option<(String, usize)>,
    /// The links the terminal can open.
    marks: Marks,
    /// The info string of the fence of the open code block, and its text.
    code: Option<(String, String)>,
    /// The table being read.
    table: Option<Reading>,
    /// A blank line is due before the next block.
    blank: bool,
}

impl Writer<'_> {
    fn event(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => match &mut self.code {
                Some((_, code)) => code.push_str(&text),
                None => self.text(&text),
            },
            Event::Code(code) => self.linked(&code, self.theme.code_style(), false),
            // A cell is one line: its source has no line break.
            Event::Html(html) | Event::InlineHtml(html) if self.table.is_some() => {
                self.push(html.trim_end_matches('\n').replace('\n', " "), self.md.html);
            }
            Event::SoftBreak | Event::HardBreak if self.table.is_some() => {
                self.push(" ".to_string(), Style::new());
            }
            Event::Html(html) | Event::InlineHtml(html) => {
                for (i, part) in html.trim_end_matches('\n').split('\n').enumerate() {
                    if i > 0 {
                        self.flush();
                    }
                    self.push(part.to_string(), self.md.html);
                }
            }
            Event::SoftBreak | Event::HardBreak => self.flush(),
            Event::Rule => {
                self.block_start();
                let rule = "─".repeat(self.available());
                self.push(rule, self.md.rule);
                self.flush();
                self.blank = true;
            }
            Event::TaskListMarker(checked) => {
                let marker = if checked {
                    Span::styled("✓ ", self.md.checklist_done)
                } else {
                    Span::raw("○ ")
                };
                if let Some(Container::Item(width)) = self.containers.last_mut() {
                    *width = marker.width();
                }
                self.marker = Some(marker);
            }
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Paragraph => self.block_start(),
            Tag::Heading { .. } => {
                self.block_start();
                self.styles.push(self.md.heading);
            }
            Tag::BlockQuote(_) => {
                self.block_start();
                self.containers.push(Container::Quote);
            }
            Tag::CodeBlock(kind) => {
                self.block_start();
                let info = match kind {
                    CodeBlockKind::Fenced(info) => info.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((info, String::new()));
            }
            Tag::List(start) => {
                // A list nested in an item follows the item's text without a gap.
                if matches!(self.containers.last(), Some(Container::Item(_))) {
                    self.flush();
                } else {
                    self.block_start();
                }
                self.lists.push(start);
            }
            Tag::Item => {
                self.flush();
                self.blank = false;
                let marker = match self.lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        Span::styled(format!("{}. ", *n - 1), self.md.list_marker)
                    }
                    _ => Span::styled("• ", self.md.list_marker),
                };
                self.containers.push(Container::Item(marker.width()));
                self.marker = Some(marker);
            }
            Tag::Table(aligns) => {
                self.block_start();
                self.table = Some(Reading::new(aligns, self.md.table_header));
            }
            Tag::Emphasis => self.styles.push(Style::new().italic()),
            Tag::Strong => self.styles.push(Style::new().bold()),
            Tag::Strikethrough => self.styles.push(Style::new().crossed_out()),
            Tag::Link { .. } | Tag::Image { .. } => {
                self.styles.push(self.md.link_text);
                self.link = Some((hyperlink::destination(tag), self.spans.len()));
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => {
                self.flush();
                self.blank = true;
            }
            TagEnd::Heading(_) => {
                self.flush();
                self.styles.pop();
                self.blank = true;
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.containers.pop();
                self.blank = true;
            }
            TagEnd::CodeBlock => {
                let (info, code) = self.code.take().unwrap_or_default();
                self.code_block(&info, &code);
                self.blank = true;
            }
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
                self.blank = true;
            }
            TagEnd::Item => {
                self.flush();
                if let Some(marker) = self.marker.take() {
                    // An empty item still shows its marker.
                    let mut line = self.prefix(false);
                    line.pop();
                    line.push(marker);
                    self.lines.push((Line::from(line), Join::Break));
                }
                self.containers.pop();
                self.marker = None;
            }
            TagEnd::TableCell => {
                let spans = std::mem::take(&mut self.spans);
                let open = self.marks.take_open();
                if let Some(table) = &mut self.table {
                    table.cell(Cell { spans, open });
                }
            }
            TagEnd::TableHead => self.table.iter_mut().for_each(Reading::end_head),
            TagEnd::TableRow => self.table.iter_mut().for_each(Reading::end_row),
            TagEnd::Table => {
                if let Some(table) = self.table.take() {
                    self.table(table.finish());
                }
                self.blank = true;
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => {
                self.styles.pop();
            }
            TagEnd::Link | TagEnd::Image => {
                self.styles.pop();
                if let Some((url, from)) = self.link.take() {
                    self.end_link(url, from);
                }
            }
            _ => {}
        }
    }

    /// Draws `table` as a grid if its columns fit, or else stacked: a `Header: value`
    /// line for each cell, a blank line between rows.
    fn table(&mut self, table: Table) {
        let Some(grid) = markdown_table::layout(&table, self.available(), self.md.table_border)
        else {
            for (i, row) in markdown_table::stacked(table).into_iter().enumerate() {
                if i > 0 {
                    let line = self.prefix(false);
                    self.lines.push((Line::from(line), Join::Break));
                }
                for (label, value) in row {
                    let shift = label.chars();
                    self.spans = label.spans;
                    self.marks.restore_open(label.open, 0);
                    self.spans.extend(value.spans);
                    self.marks.restore_open(value.open, shift);
                    self.flush();
                }
            }
            return;
        };
        let prefixes = (self.prefix(true), self.prefix(false));
        grid.draw(table, &prefixes, &mut self.lines, &mut self.marks);
    }

    /// Text, with bare URLs and the short ids of known tasks underlined like links.
    fn text(&mut self, text: &str) {
        self.linked(text, self.style(), true);
    }

    /// `text` in `style`, with the short ids of known tasks underlined, and bare URLs too
    /// if `urls`; all of it as is inside a link.
    fn linked(&mut self, text: &str, style: Style, urls: bool) {
        if self.link.is_some() {
            return self.push(text.to_string(), style);
        }
        let mut done = 0;
        for (range, link) in link_ranges(text, self.refs, urls) {
            self.push(text[done..range.start].to_string(), style);
            let (mark, address) = match &link {
                Link::Url => (self.md.url, Some(&text[range.clone()])),
                Link::Task => (self.md.task_link, None),
                // In code a path keeps the colour of the code and only gets the underline.
                Link::Path(url) if !urls => (UNDERLINE, Some(url.as_str())),
                Link::Path(url) => (self.md.url, Some(url.as_str())),
            };
            let from = self.spans.len();
            self.push(text[range.clone()].to_string(), style.patch(mark));
            if let Some(address) = address {
                self.marks.mark(&mut self.spans, from, address, mark);
            }
            done = range.end;
        }
        self.push(text[done..].to_string(), style);
    }

    /// Ends a link: a link the terminal can open shows its text, or its address if it
    /// has none; another one its text with its address beside it, in gray, unless the
    /// text is the address.
    fn end_link(&mut self, url: String, from: usize) {
        if from == self.spans.len() && hyperlink::target(&url).is_some() {
            self.push(url.clone(), Style::new());
        }
        if self.marks.mark(&mut self.spans, from, &url, self.md.url) {
            return;
        }
        let text: String = self.spans[from..].iter().map(|s| &*s.content).collect();
        if text == url.strip_prefix("mailto:").unwrap_or(&url) {
            for span in &mut self.spans[from..] {
                span.style = span.style.patch(self.md.url);
            }
        } else {
            self.push(" ".to_string(), Style::new());
            self.push(url, self.md.link_url);
        }
    }

    fn style(&self) -> Style {
        self.styles
            .iter()
            .fold(Style::new(), |acc, s| acc.patch(*s))
    }

    fn push(&mut self, text: String, style: Style) {
        if !text.is_empty() {
            self.spans.push(Span::styled(text, style));
        }
    }

    /// Ends the line being built and leaves a blank line if one is due.
    fn block_start(&mut self) {
        self.flush();
        if self.blank && !self.lines.is_empty() {
            let prefix = self.prefix(false);
            self.lines.push((Line::from(prefix), Join::Break));
        }
        self.blank = false;
    }

    /// The indent of the containers: quote bars, and the item marker on an item's
    /// first line (spaces of its width after that).
    fn prefix(&mut self, first: bool) -> Vec<Span<'static>> {
        let last_item = self
            .containers
            .iter()
            .rposition(|c| matches!(c, Container::Item(_)));
        let mut prefix = Vec::new();
        for (i, container) in self.containers.iter().enumerate() {
            match container {
                Container::Quote => prefix.push(Span::styled("│ ", self.md.quote)),
                Container::Item(width) => match self.marker.take() {
                    Some(marker) if first && Some(i) == last_item => prefix.push(marker),
                    marker => {
                        self.marker = marker;
                        prefix.push(Span::raw(" ".repeat(*width)));
                    }
                },
            }
        }
        prefix
    }

    fn available(&self) -> usize {
        let indent: usize = self
            .containers
            .iter()
            .map(|c| match c {
                Container::Quote => 2,
                Container::Item(width) => *width,
            })
            .sum();
        self.width.saturating_sub(indent).max(1)
    }

    /// Wraps the line being built into the output.
    fn flush(&mut self) {
        // A link cut by a line break is a link on each line.
        if let Some((url, from)) = self.link.take() {
            self.marks.mark(&mut self.spans, from, &url, self.md.url);
            self.link = Some((url, 0));
        }
        // An item's marker waits for its text, which may come in a paragraph.
        if self.spans.is_empty() {
            return;
        }
        let spans = std::mem::take(&mut self.spans);
        let source: String = spans.iter().map(|s| &*s.content).collect();
        let rows = text::wrap_spans_spaced(spans, self.available());
        let (first, mut indents) = (self.lines.len(), Vec::new());
        for (i, &(ref row, space)) in rows.iter().enumerate() {
            let mut line = self.prefix(i == 0);
            let indent = line.iter().map(Span::width).sum();
            indents.push(indent);
            let join = match i {
                0 => Join::Break,
                _ => Join::Wrap { space, indent },
            };
            for span in row.iter().cloned() {
                match line.last_mut() {
                    Some(last) if last.style == span.style => {
                        last.content.to_mut().push_str(&span.content);
                    }
                    _ => line.push(span),
                }
            }
            self.lines.push((Line::from(line), join));
        }
        self.marks.place(&source, &rows, first, &indents);
    }

    /// Code as is, indented two columns, each token in the colour of its category when the
    /// fence names a language that is known (ADR 0056) and in the code colour otherwise;
    /// long lines are cut into rows.
    fn code_block(&mut self, info: &str, code: &str) {
        let inner = self.available().saturating_sub(2).max(1);
        for row in markdown_code::rows(info, code, inner, self.theme) {
            let mut line = self.prefix(false);
            // The prefix and the two columns the code is indented by.
            let indent = line.iter().map(Span::width).sum::<usize>() + 2;
            let join = if row.continued {
                Join::Wrap {
                    space: false,
                    indent,
                }
            } else {
                Join::Break
            };
            line.extend(row.spans);
            self.lines.push((Line::from(line), join));
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::style::Modifier;

    use super::*;

    fn md_styles() -> Markdown {
        Theme::default().markdown()
    }

    /// Renders `md` as lines no wider than `width`.
    fn render(md: &str, width: usize, theme: Theme) -> Vec<Line<'static>> {
        render_rows(md, width, theme, &TaskRefs::default())
            .rows
            .into_iter()
            .map(|(line, _)| line)
            .collect()
    }

    fn text(lines: &[Line]) -> Vec<String> {
        lines
            .iter()
            .map(|l| l.spans.iter().map(|s| &*s.content).collect::<String>())
            .collect()
    }

    fn span<'a>(lines: &'a [Line], content: &str) -> &'a Span<'a> {
        lines
            .iter()
            .flat_map(|l| &l.spans)
            .find(|s| s.content == content)
            .unwrap_or_else(|| panic!("no span {content:?} in {:?}", text(lines)))
    }

    #[test]
    fn inline_code_has_its_own_color() {
        let theme = Theme::new(false, false);
        let lines = render("Set `NUDO_TOKEN` first.", 80, theme);
        assert_eq!(text(&lines), ["Set NUDO_TOKEN first."]);
        assert_eq!(span(&lines, "NUDO_TOKEN").style, theme.code_style());
        assert_eq!(span(&lines, "Set ").style, Style::new());
        // The code has a colour of its own and no background.
        assert!(theme.code_style().fg.is_some());
        assert_eq!(theme.code_style().bg, None);
    }

    #[test]
    fn bare_urls_are_underlined_without_trailing_punctuation() {
        let lines = render(
            "See https://example.com/a_b, or (https://en.wikipedia.org/wiki/Knot_(unit)).",
            80,
            Theme::default(),
        );
        assert_eq!(
            span(&lines, "https://example.com/a_b").style,
            md_styles().url
        );
        assert_eq!(
            span(&lines, "https://en.wikipedia.org/wiki/Knot_(unit)").style,
            md_styles().url
        );
    }

    fn refs(shorts: &[&str]) -> TaskRefs {
        let mut refs = TaskRefs::default();
        for (n, short) in (1..).zip(shorts) {
            refs.insert(
                short,
                nudo_core::model::TaskId::from_uuid(uuid::Uuid::from_u128(n)),
            );
        }
        refs
    }

    #[test]
    fn only_the_short_ids_of_known_tasks_are_underlined() {
        let theme = Theme::new(false, false);
        let md = "Depends on 44862a and (abc123), not decade; `abc123` too.";
        let lines = render_rows(md, 80, theme, &refs(&["44862a", "abc123"]));
        let lines: Vec<Line> = lines.rows.into_iter().map(|(line, _)| line).collect();
        assert_eq!(
            text(&lines),
            ["Depends on 44862a and (abc123), not decade; abc123 too."]
        );
        assert_eq!(span(&lines, "44862a").style, md_styles().task_link);
        let in_text: Vec<&Span> = (lines.iter().flat_map(|l| &l.spans))
            .filter(|s| s.content == "abc123")
            .collect();
        assert_eq!(in_text.len(), 2, "{lines:?}");
        assert_eq!(in_text[0].style, md_styles().task_link);
        assert_eq!(
            in_text[1].style,
            theme.code_style().patch(md_styles().task_link)
        );
        assert!(
            !(lines.iter().flat_map(|l| &l.spans))
                .any(|s| s.content.contains("decade") && s.style != Style::new())
        );
    }

    #[test]
    fn a_known_path_is_a_link_in_text_and_keeps_the_code_colour_in_code() {
        let theme = Theme::new(false, false);
        let url = crate::tui::shared::links::OpenUrl::parse("file:///p/a.rs").unwrap();
        let mut refs = TaskRefs::default();
        refs.insert_path("src/a.rs", url);
        let md = "Edit src/a.rs:3, `src/a.rs` and src/b.rs.";
        let rendered = render_rows(md, 80, theme, &refs);
        let spans: Vec<&Span> = (rendered.rows.iter())
            .flat_map(|(line, _)| &line.spans)
            .collect();
        let text = spans.iter().find(|s| s.content == "src/a.rs:3").unwrap();
        assert_eq!(text.style, Style::new().patch(md_styles().url));
        let code = spans.iter().find(|s| s.content == "src/a.rs").unwrap();
        assert_eq!(
            code.style,
            theme.code_style().add_modifier(Modifier::UNDERLINED)
        );
        assert!(
            !spans
                .iter()
                .any(|s| s.content.contains("src/b.rs") && s.style != Style::new())
        );
        let links: Vec<_> = rendered.links.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(links, ["file:///p/a.rs", "file:///p/a.rs"]);
    }

    #[test]
    fn short_ids_take_the_style_around_them() {
        let lines = render_rows("**see 44862a**", 80, Theme::default(), &refs(&["44862a"]));
        let lines: Vec<Line> = lines.rows.into_iter().map(|(line, _)| line).collect();
        assert_eq!(
            span(&lines, "44862a").style,
            Style::new().bold().patch(md_styles().task_link)
        );
    }

    #[test]
    fn short_ids_in_code_blocks_urls_and_links_stay_as_they_are() {
        let md = "```\nabc123\n```\n\nhttps://example.com/abc123 [abc123](https://example.com)";
        let rendered = render_rows(md, 80, Theme::default(), &refs(&["abc123"]));
        let spans: Vec<Span> = (rendered.rows.iter())
            .flat_map(|(line, _)| line.spans.clone())
            .collect();
        // The code block keeps its own colour: the short id in it is not a link.
        let code = spans
            .iter()
            .find(|s| s.content.contains("abc123") && s.style == md_styles().code)
            .unwrap_or_else(|| panic!("no code span in {spans:?}"));
        assert!(
            !code.style.add_modifier.contains(Modifier::UNDERLINED),
            "{code:?}"
        );
        assert!(
            spans
                .iter()
                .any(|s| s.content == "https://example.com/abc123")
        );
        // The link's text is drawn as a link, and a hyperlink covers it: the detail does
        // not take it for a link to the task.
        assert_eq!(
            hyperlinks(&rendered),
            [
                (2, 0..26, 0, "https://example.com/abc123"),
                (2, 27..33, 1, "https://example.com"),
            ]
        );
    }

    #[test]
    fn a_short_id_glued_to_a_url_is_not_a_link() {
        let md = "abc123https://example.com and abc123 (https://example.com/abc123)";
        let lines = render_rows(md, 80, Theme::default(), &refs(&["abc123"]));
        let spans: Vec<(String, Style)> = (lines.rows.into_iter())
            .flat_map(|(line, _)| line.spans)
            .map(|s| (s.content.to_string(), s.style))
            .collect();
        assert_eq!(
            spans,
            [
                ("abc123".into(), Style::new()),
                ("https://example.com".into(), md_styles().url),
                (" and ".into(), Style::new()),
                ("abc123".into(), md_styles().task_link),
                (" (".into(), Style::new()),
                ("https://example.com/abc123".into(), md_styles().url),
                (")".into(), Style::new()),
            ]
        );
    }

    /// The pieces of the hyperlinks of `rendered`: row, columns, id and address.
    fn hyperlinks(rendered: &Rendered) -> Vec<(usize, std::ops::Range<usize>, usize, &str)> {
        (rendered.links.iter())
            .map(|l| (l.row, l.cols.clone(), l.id, l.url.as_str()))
            .collect()
    }

    fn laid(md: &str, width: usize) -> (Vec<Line<'static>>, Rendered) {
        let rendered = render_rows(md, width, Theme::default(), &TaskRefs::default());
        let lines = rendered.rows.iter().map(|(line, _)| line.clone()).collect();
        (lines, rendered)
    }

    #[test]
    fn links_the_terminal_can_open_show_their_text_only() {
        let (lines, rendered) = laid(
            "Read [the **plan**](https://example.com/plan) and <https://example.com>.",
            80,
        );
        assert_eq!(text(&lines), ["Read the plan and https://example.com."]);
        assert_eq!(span(&lines, "the ").style, md_styles().url);
        assert_eq!(span(&lines, "plan").style, md_styles().url.bold());
        assert_eq!(span(&lines, "https://example.com").style, md_styles().url);
        assert_eq!(
            hyperlinks(&rendered),
            [
                (0, 5..13, 0, "https://example.com/plan"),
                (0, 18..37, 1, "https://example.com"),
            ]
        );
    }

    #[test]
    fn other_links_show_their_address_beside_the_text() {
        let (lines, rendered) = laid("[t](./rel.md) and [x](javascript:alert(1))", 80);
        assert_eq!(text(&lines), ["t ./rel.md and x javascript:alert(1)"]);
        assert_eq!(span(&lines, "t").style, md_styles().link_text);
        assert_eq!(span(&lines, "./rel.md").style, md_styles().link_url);
        assert_eq!(hyperlinks(&rendered), []);
    }

    #[test]
    fn mail_bare_urls_images_and_empty_links_are_hyperlinks_too() {
        let md = "<me@a.b> https://a.b/c ![alt](file:///tmp/a.png) [](https://x.y) ñ";
        let (lines, rendered) = laid(md, 80);
        assert_eq!(text(&lines), ["me@a.b https://a.b/c alt https://x.y ñ"]);
        assert_eq!(span(&lines, "https://x.y").style, md_styles().url);
        assert_eq!(
            hyperlinks(&rendered),
            [
                (0, 0..6, 0, "mailto:me@a.b"),
                (0, 7..20, 1, "https://a.b/c"),
                (0, 21..24, 2, "file:///tmp/a.png"),
                (0, 25..36, 3, "https://x.y"),
            ]
        );
    }

    #[test]
    fn links_in_quotes_and_items_are_after_the_indent() {
        let (lines, rendered) = laid("> see [docs](https://x.y)\n\n- [docs](https://x.y)", 80);
        assert_eq!(text(&lines), ["│ see docs", "", "• docs"]);
        assert_eq!(
            hyperlinks(&rendered),
            [(0, 6..10, 0, "https://x.y"), (2, 2..6, 1, "https://x.y")]
        );
    }

    #[test]
    fn a_wrapped_link_is_one_link_on_each_row() {
        let (lines, rendered) = laid("[a long link text](https://x.y)", 8);
        assert_eq!(text(&lines), ["a long", "link", "text"]);
        assert_eq!(
            hyperlinks(&rendered),
            [
                (0, 0..6, 0, "https://x.y"),
                (1, 0..4, 0, "https://x.y"),
                (2, 0..4, 0, "https://x.y"),
            ]
        );
        let (lines, rendered) = laid("[one\ntwo](https://x.y) [a\nb](./c)", 80);
        assert_eq!(text(&lines), ["one", "two a", "b ./c"]);
        assert_eq!(
            hyperlinks(&rendered),
            [(0, 0..3, 0, "https://x.y"), (1, 0..3, 1, "https://x.y")]
        );
    }

    #[test]
    fn code_is_never_a_hyperlink() {
        let (_, rendered) = laid("```\nhttps://x.y\n```\n\n`https://x.y`", 80);
        assert_eq!(hyperlinks(&rendered), []);
    }

    #[test]
    fn urls_that_fit_are_never_split() {
        let url = "https://example.com/a/fairly/long/path";
        let lines = render(
            &format!("Some words before {url} and after"),
            45,
            Theme::default(),
        );
        assert!(
            text(&lines).iter().any(|l| l.contains(url)),
            "{:?}",
            text(&lines)
        );
        assert!(lines.iter().all(|l| l.width() <= 45));
    }

    #[test]
    fn lists_hang_their_text_under_the_marker() {
        let md = "Intro:\n\n- first item that wraps\n  - nested\n- [ ] open\n- [x] done\n-\n\n1. one\n\n2. two";
        assert_eq!(
            text(&render(md, 16, Theme::default())),
            [
                "Intro:",
                "",
                "• first item",
                "  that wraps",
                "  • nested",
                "○ open",
                "✓ done",
                "• ",
                "",
                "1. one",
                "2. two",
            ]
        );
    }

    #[test]
    fn line_breaks_and_headings_are_kept() {
        let md = "# Title\nfirst line\nsecond line\n\n> quoted\n> text";
        let lines = render(md, 40, Theme::default());
        assert_eq!(
            text(&lines),
            [
                "Title",
                "",
                "first line",
                "second line",
                "",
                "│ quoted",
                "│ text"
            ]
        );
        assert_eq!(span(&lines, "Title").style, md_styles().heading);
    }

    #[test]
    fn a_heading_leaves_a_blank_line_under_it() {
        let md = "## Layers\n| a | b |\n|---|---|\n| 1 | 2 |\n\n## Notes\ntext";
        assert_eq!(
            text(&render(md, 40, Theme::default())),
            [
                "Layers",
                "",
                "┌───┬───┐",
                "│ a │ b │",
                "├───┼───┤",
                "│ 1 │ 2 │",
                "└───┴───┘",
                "",
                "Notes",
                "",
                "text",
            ]
        );
    }

    #[test]
    fn code_blocks_without_a_language_are_indented_in_the_code_colour() {
        let theme = Theme::new(true, false);
        for fence in ["```", "```nonesuch", "```toml"] {
            let lines = render(
                &format!("{fence}\ncargo test\n  --workspace\n```\nafter"),
                20,
                theme,
            );
            assert_eq!(
                text(&lines),
                ["  cargo test", "    --workspace", "", "after"]
            );
            assert_eq!(lines[0].spans.len(), 2, "{fence}");
            assert!(
                lines[..2]
                    .iter()
                    .flat_map(|l| &l.spans)
                    .all(|s| s.style == theme.code_style())
            );
            // The code ends where it ends: no band, no padding.
            assert!(lines.iter().all(|l| !l.to_string().ends_with(' ')));
        }
    }

    #[test]
    fn code_blocks_with_a_language_colour_each_token() {
        let theme = Theme::new(true, false);
        let lines = render("```rust\nfn s() { \"hi\" } // note\n```", 40, theme);
        assert_eq!(text(&lines), ["  fn s() { \"hi\" } // note"]);
        let syntax = theme.syntax();
        assert_eq!(span(&lines, "fn").style, syntax.keyword);
        assert_eq!(span(&lines, "// note").style, syntax.comment);
        assert!(
            lines[0]
                .spans
                .iter()
                .any(|s| s.content.contains("hi") && s.style == syntax.string)
        );
        // Inline code is never highlighted.
        let inline = render("`let`", 40, theme);
        assert_eq!(span(&inline, "let").style, theme.code_style());
    }

    #[test]
    fn a_long_line_of_a_block_with_a_language_is_cut_keeping_its_colours() {
        let theme = Theme::new(true, false);
        let lines = render("```rust\nfn abcdefghijklmnop() {}\n```", 12, theme);
        assert!(lines.len() > 1);
        assert_eq!(span(&lines, "fn").style, theme.syntax().keyword);
        assert!(lines.iter().all(|l| l.width() <= 12));
    }

    #[test]
    fn emphasis_and_strikethrough() {
        let lines = render("**bold** *it* ~~old~~", 40, Theme::default());
        assert_eq!(span(&lines, "bold").style, Style::new().bold());
        assert_eq!(span(&lines, "it").style, Style::new().italic());
        assert_eq!(span(&lines, "old").style, Style::new().crossed_out());
    }

    #[test]
    fn wrapped_rows_say_how_they_continue_the_line_above() {
        let md = "- an item that wraps\n\n> quoted words wrap\n\n```\nabcdefghijkl\n```";
        let joins: Vec<(String, Join)> =
            render_rows(md, 12, Theme::default(), &TaskRefs::default())
                .rows
                .into_iter()
                .map(|(line, join)| (line.to_string(), join))
                .collect();
        let wrap = |indent| Join::Wrap {
            space: true,
            indent,
        };
        assert_eq!(
            joins,
            [
                ("• an item".into(), Join::Break),
                ("  that wraps".into(), wrap(2)),
                (String::new(), Join::Break),
                ("│ quoted".into(), Join::Break),
                ("│ words wrap".into(), wrap(2)),
                (String::new(), Join::Break),
                ("  abcdefghij".into(), Join::Break),
                (
                    "  kl".into(),
                    Join::Wrap {
                        space: false,
                        indent: 2
                    }
                ),
            ]
        );
    }

    /// The rows of `rendered`, as text, with how each one follows the one above.
    fn rows(rendered: &Rendered) -> Vec<(String, Join)> {
        (rendered.rows.iter())
            .map(|(line, join)| (line.to_string(), *join))
            .collect()
    }

    #[test]
    fn a_table_that_fits_is_a_grid_with_a_bold_header() {
        let md = "| Name | Qty |\n|---|--:|\n| milk | 2 |\n| **eggs** 44862a | 12 |\n\nafter";
        let rendered = render_rows(md, 40, Theme::default(), &refs(&["44862a"]));
        let lines: Vec<Line> = rendered.rows.iter().map(|(l, _)| l.clone()).collect();
        assert_eq!(
            text(&lines),
            [
                "┌─────────────┬─────┐",
                "│ Name        │ Qty │",
                "├─────────────┼─────┤",
                "│ milk        │   2 │",
                "├─────────────┼─────┤",
                "│ eggs 44862a │  12 │",
                "└─────────────┴─────┘",
                "",
                "after",
            ]
        );
        assert!(rendered.rows.iter().all(|(_, join)| *join == Join::Break));
        assert_eq!(span(&lines, "Name").style, Style::new().bold());
        assert_eq!(span(&lines, "Qty").style, Style::new().bold());
        assert_eq!(span(&lines, "eggs").style, Style::new().bold());
        assert_eq!(span(&lines, "44862a").style, md_styles().task_link);
        assert_eq!(
            span(&lines, "┌─────────────┬─────┐").style,
            md_styles().table_border
        );
        assert_eq!(
            span(&lines, "├─────────────┼─────┤").style,
            md_styles().table_border
        );
        assert_eq!(
            span(&lines, "└─────────────┴─────┘").style,
            md_styles().table_border
        );
        assert_eq!(span(&lines, "│ ").style, md_styles().table_border);
        assert_eq!(span(&lines, " │ ").style, md_styles().table_border);
        assert_eq!(span(&lines, " │").style, md_styles().table_border);
    }

    #[test]
    fn a_link_in_a_centred_cell_that_wraps_is_on_its_rows() {
        let md = "| a | b |\n|---|:-:|\n| x | see [the docs](https://x.y) now |";
        let (lines, rendered) = laid(md, 20);
        assert_eq!(
            text(&lines),
            [
                "┌───┬──────────────┐",
                "│ a │      b       │",
                "├───┼──────────────┤",
                "│ x │ see the docs │",
                "│   │     now      │",
                "└───┴──────────────┘",
            ]
        );
        assert_eq!(hyperlinks(&rendered), [(3, 10..18, 0, "https://x.y")]);
        let md = "| a | b |\n|---|:-:|\n| x | now see [the docs](https://x.y) |";
        let (lines, rendered) = laid(md, 20);
        assert_eq!(
            text(&lines)[3..5],
            ["│ x │ now see the  │", "│   │     docs     │"]
        );
        assert_eq!(
            hyperlinks(&rendered),
            [(3, 14..17, 0, "https://x.y"), (4, 10..14, 0, "https://x.y")]
        );
    }

    #[test]
    fn a_table_too_narrow_for_its_columns_is_stacked() {
        let md = "| Name | Notes | [Due](https://d.e) |\n|---|---|---|\n\
                  | milk | buy it | today |\n| eggs | [shop](https://x.y) |";
        let (lines, rendered) = laid(md, 20);
        assert_eq!(
            text(&lines),
            [
                "Name: milk",
                "Notes: buy it",
                "Due: today",
                "",
                "Name: eggs",
                "Notes: shop",
                "Due:",
            ]
        );
        assert_eq!(span(&lines, "Notes").style, Style::new().bold());
        assert_eq!(
            hyperlinks(&rendered),
            [
                (2, 0..3, 0, "https://d.e"),
                (5, 7..11, 1, "https://x.y"),
                (6, 0..3, 2, "https://d.e"),
            ]
        );
        let md = "| | Value |\n|---|---|\n| long key here | some long value text |";
        let rows = rows(&render_rows(md, 12, Theme::default(), &TaskRefs::default()));
        let wrap = Join::Wrap {
            space: true,
            indent: 0,
        };
        assert_eq!(
            rows,
            [
                ("long key".into(), Join::Break),
                ("here".into(), wrap),
                ("Value: some".into(), Join::Break),
                ("long value".into(), wrap),
                ("text".into(), wrap),
            ]
        );
    }

    #[test]
    fn tables_in_lists_and_quotes_go_after_the_indent() {
        let md = "- | a | b |\n  |---|---|\n  | [1](https://x.y) | 2 |\n\n> | a | b |\n> |---|---|\n> | 1 | 2 |";
        let (lines, rendered) = laid(md, 40);
        assert_eq!(
            text(&lines),
            [
                "• ┌───┬───┐",
                "  │ a │ b │",
                "  ├───┼───┤",
                "  │ 1 │ 2 │",
                "  └───┴───┘",
                "",
                "│ ┌───┬───┐",
                "│ │ a │ b │",
                "│ ├───┼───┤",
                "│ │ 1 │ 2 │",
                "│ └───┴───┘",
            ]
        );
        assert_eq!(hyperlinks(&rendered), [(3, 4..5, 0, "https://x.y")]);
        // The columns are cut to the room the indent and the box leave.
        let md = "> | aaaaaaaaaa | bbbbbbbbbb |\n> |---|---|\n> | c | d |";
        let (lines, _) = laid(md, 24);
        assert!(lines.iter().all(|l| l.width() <= 24), "{:?}", text(&lines));
        assert_eq!(text(&lines)[1], "│ │ aaaaaaaa │ bbbbbbb │");
    }

    #[test]
    fn a_short_row_is_padded_and_html_in_a_cell_stays_on_its_line() {
        let (lines, _) = laid("| a | b <br> c | d |\n|---|---|---|\n| 1 |", 40);
        assert_eq!(
            text(&lines),
            [
                "┌───┬──────────┬───┐",
                "│ a │ b <br> c │ d │",
                "├───┼──────────┼───┤",
                "│ 1 │          │   │",
                "└───┴──────────┴───┘",
            ]
        );
        let (lines, _) = laid("| one |\n|---|\n| a much longer cell |", 14);
        assert_eq!(
            text(&lines),
            [
                "┌────────────┐",
                "│ one        │",
                "├────────────┤",
                "│ a much     │",
                "│ longer     │",
                "│ cell       │",
                "└────────────┘",
            ]
        );
    }

    #[test]
    fn a_table_with_only_a_header_is_boxed() {
        let (lines, _) = laid("| a | b |\n|---|---|", 40);
        assert_eq!(text(&lines), ["┌───┬───┐", "│ a │ b │", "└───┴───┘"]);
    }
}
