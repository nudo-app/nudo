//! Notes in the task detail: Markdown rendered as styled lines that fit the width.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, TextMergeStream};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use super::hyperlink::{self, Hyperlink, Marks};
use crate::tui::shared::links::{Link, TaskRefs, link_ranges};
use crate::tui::shared::text::{self, Join};
use crate::tui::shared::theme::{ACCENT, DIM, Theme};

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
/// inline code; not in code blocks, URLs or links.
pub fn render_rows(md: &str, width: usize, theme: Theme, refs: &TaskRefs) -> Rendered {
    let mut writer = Writer {
        width: width.max(1),
        theme,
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
        blank: false,
    };
    let options = Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    for event in TextMergeStream::new(Parser::new_ext(md, options)) {
        writer.event(event);
    }
    writer.flush();
    Rendered {
        rows: writer.lines,
        links: writer.marks.links,
    }
}

/// Renders a task title as inline Markdown: bold, italic, strikethrough and code.
/// Block syntax (`#`, `-`, `1.`, `>`) and links stay as written. Whitespace collapses,
/// so the result is a single line of spans, ready for [`text::wrap_spans`].
pub fn inline(title: &str, theme: Theme) -> Vec<Span<'static>> {
    // A zero-width space in front keeps block markers from being at the start of a line.
    const GUARD: char = '\u{200B}';
    let source = format!(
        "{GUARD}{}",
        title.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut styles: Vec<Style> = Vec::new();
    // Nesting depth of a link or image being skipped; its source is kept as written.
    let mut skipping = 0;
    let fold = |styles: &[Style]| styles.iter().fold(Style::new(), |acc, s| acc.patch(*s));
    let mut push = |text: &str, style: Style| {
        if !text.is_empty() {
            spans.push(Span::styled(text.to_string(), style));
        }
    };
    for (event, range) in Parser::new_ext(&source, Options::ENABLE_STRIKETHROUGH).into_offset_iter()
    {
        if skipping > 0 {
            match event {
                Event::Start(Tag::Link { .. } | Tag::Image { .. }) => skipping += 1,
                Event::End(TagEnd::Link | TagEnd::Image) => skipping -= 1,
                _ => {}
            }
            continue;
        }
        match event {
            Event::Start(Tag::Emphasis) => styles.push(Style::new().italic()),
            Event::Start(Tag::Strong) => styles.push(Style::new().bold()),
            Event::Start(Tag::Strikethrough) => styles.push(Style::new().crossed_out()),
            Event::End(TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough) => {
                styles.pop();
            }
            Event::Start(Tag::Link { .. } | Tag::Image { .. }) => {
                push(&source[range], fold(&styles));
                skipping = 1;
            }
            Event::Text(text) => push(&text, fold(&styles)),
            Event::Code(code) => push(&code, fold(&styles).patch(theme.code_style())),
            Event::Html(_) | Event::InlineHtml(_) => push(&source[range], fold(&styles)),
            _ => {}
        }
    }
    if let Some(first) = spans.first_mut()
        && let Some(rest) = first.content.strip_prefix(GUARD)
    {
        first.content = rest.to_string().into();
    }
    spans.retain(|span| !span.content.is_empty());
    spans
}

/// Whether [`inline`] gives `title` back as its words a space apart, in one style, so
/// that it needs no parse: it has none of the characters that start inline syntax
/// (escapes, code, emphasis, strikethrough, links, images, autolinks, HTML and entities)
/// and no control character. Block syntax cannot start after the guard of [`inline`].
/// Whoever teaches [`inline`] new syntax adds its characters here; a test tries every
/// character against it.
pub fn is_plain(title: &str) -> bool {
    !title.chars().any(|c| {
        matches!(
            c,
            '\\' | '`' | '*' | '_' | '~' | '[' | ']' | '!' | '<' | '&'
        ) || c.is_control()
    })
}

/// What the terminal can open is underlined: links and bare URLs, or else the address
/// beside a link.
const URL: Style = Style::new().fg(ACCENT).add_modifier(Modifier::UNDERLINED);
const LINK_TEXT: Style = Style::new().fg(ACCENT);
const LINK_URL: Style = DIM.add_modifier(Modifier::UNDERLINED);
/// The short id of another task looks like a URL: it is a link too.
const TASK_LINK: Style = URL;

/// A block that indents what it holds.
enum Container {
    Quote,
    /// A list item, with the width of its marker.
    Item(usize),
}

struct Writer<'a> {
    width: usize,
    theme: Theme,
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
    /// Text of the open code block.
    code: Option<String>,
    /// A blank line is due before the next block.
    blank: bool,
}

impl Writer<'_> {
    fn event(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => match &mut self.code {
                Some(code) => code.push_str(&text),
                None => self.text(&text),
            },
            Event::Code(code) => self.linked(&code, self.theme.code_style(), false),
            Event::Html(html) | Event::InlineHtml(html) => {
                for (i, part) in html.trim_end_matches('\n').split('\n').enumerate() {
                    if i > 0 {
                        self.flush();
                    }
                    self.push(part.to_string(), DIM);
                }
            }
            Event::SoftBreak | Event::HardBreak => self.flush(),
            Event::Rule => {
                self.block_start();
                let rule = "─".repeat(self.available());
                self.push(rule, DIM);
                self.flush();
                self.blank = true;
            }
            Event::TaskListMarker(checked) => {
                let marker = if checked {
                    Span::styled("✓ ", Style::new().fg(Color::Green))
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
                self.styles.push(Style::new().bold().fg(ACCENT));
            }
            Tag::BlockQuote(_) => {
                self.block_start();
                self.containers.push(Container::Quote);
            }
            Tag::CodeBlock(_) => {
                self.block_start();
                self.code = Some(String::new());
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
                        Span::styled(format!("{}. ", *n - 1), DIM)
                    }
                    _ => Span::styled("• ", DIM),
                };
                self.containers.push(Container::Item(marker.width()));
                self.marker = Some(marker);
            }
            Tag::Emphasis => self.styles.push(Style::new().italic()),
            Tag::Strong => self.styles.push(Style::new().bold()),
            Tag::Strikethrough => self.styles.push(Style::new().crossed_out()),
            Tag::Link { .. } | Tag::Image { .. } => {
                self.styles.push(LINK_TEXT);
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
                // Headings sit right above what they head.
                self.flush();
                self.styles.pop();
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.containers.pop();
                self.blank = true;
            }
            TagEnd::CodeBlock => {
                let code = self.code.take().unwrap_or_default();
                self.code_block(&code);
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
            let mark = match link {
                Link::Url => URL,
                Link::Task => TASK_LINK,
            };
            let from = self.spans.len();
            self.push(text[range.clone()].to_string(), style.patch(mark));
            if link == Link::Url {
                self.marks
                    .mark(&mut self.spans, from, &text[range.clone()], URL);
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
        if self.marks.mark(&mut self.spans, from, &url, URL) {
            return;
        }
        let text: String = self.spans[from..].iter().map(|s| &*s.content).collect();
        if text == url.strip_prefix("mailto:").unwrap_or(&url) {
            for span in &mut self.spans[from..] {
                span.style = span.style.patch(URL);
            }
        } else {
            self.push(" ".to_string(), Style::new());
            self.push(url, LINK_URL);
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
                Container::Quote => prefix.push(Span::styled("│ ", DIM)),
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
            self.marks.mark(&mut self.spans, from, &url, URL);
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

    /// Code as is, on a shaded band the width of the text; long lines are cut into rows.
    fn code_block(&mut self, code: &str) {
        let available = self.available();
        let inner = available.saturating_sub(2).max(1);
        let style = self.theme.code_style();
        for source in code.trim_end_matches('\n').split('\n') {
            for (i, row) in text::split_width(&source.replace('\t', "    "), inner)
                .into_iter()
                .enumerate()
            {
                let pad = available.saturating_sub(row.width() + 1);
                let mut line = self.prefix(false);
                // The prefix, and the space that starts the band.
                let indent = line.iter().map(Span::width).sum::<usize>() + 1;
                let join = match i {
                    0 => Join::Break,
                    _ => Join::Wrap {
                        space: false,
                        indent,
                    },
                };
                line.push(Span::styled(format!(" {row}{}", " ".repeat(pad)), style));
                self.lines.push((Line::from(line), join));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    }

    #[test]
    fn bare_urls_are_underlined_without_trailing_punctuation() {
        let lines = render(
            "See https://example.com/a_b, or (https://en.wikipedia.org/wiki/Knot_(unit)).",
            80,
            Theme::default(),
        );
        assert_eq!(span(&lines, "https://example.com/a_b").style, URL);
        assert_eq!(
            span(&lines, "https://en.wikipedia.org/wiki/Knot_(unit)").style,
            URL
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
        assert_eq!(span(&lines, "44862a").style, TASK_LINK);
        let in_text: Vec<&Span> = (lines.iter().flat_map(|l| &l.spans))
            .filter(|s| s.content == "abc123")
            .collect();
        assert_eq!(in_text.len(), 2, "{lines:?}");
        assert_eq!(in_text[0].style, TASK_LINK);
        assert_eq!(in_text[1].style, theme.code_style().patch(TASK_LINK));
        assert!(
            !(lines.iter().flat_map(|l| &l.spans))
                .any(|s| s.content.contains("decade") && s.style != Style::new())
        );
    }

    #[test]
    fn short_ids_take_the_style_around_them() {
        let lines = render_rows("**see 44862a**", 80, Theme::default(), &refs(&["44862a"]));
        let lines: Vec<Line> = lines.rows.into_iter().map(|(line, _)| line).collect();
        assert_eq!(
            span(&lines, "44862a").style,
            Style::new().bold().patch(TASK_LINK)
        );
    }

    #[test]
    fn short_ids_in_code_blocks_urls_and_links_stay_as_they_are() {
        let md = "```\nabc123\n```\n\nhttps://example.com/abc123 [abc123](https://example.com)";
        let rendered = render_rows(md, 80, Theme::default(), &refs(&["abc123"]));
        let spans: Vec<Span> = (rendered.rows.iter())
            .flat_map(|(line, _)| line.spans.clone())
            .collect();
        assert!(
            spans.iter().any(|s| s.content.contains(" abc123 ")),
            "{spans:?}"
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
                ("https://example.com".into(), URL),
                (" and ".into(), Style::new()),
                ("abc123".into(), TASK_LINK),
                (" (".into(), Style::new()),
                ("https://example.com/abc123".into(), URL),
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
        assert_eq!(span(&lines, "the ").style, URL);
        assert_eq!(span(&lines, "plan").style, URL.bold());
        assert_eq!(span(&lines, "https://example.com").style, URL);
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
        assert_eq!(span(&lines, "t").style, LINK_TEXT);
        assert_eq!(span(&lines, "./rel.md").style, LINK_URL);
        assert_eq!(hyperlinks(&rendered), []);
    }

    #[test]
    fn mail_bare_urls_images_and_empty_links_are_hyperlinks_too() {
        let md = "<me@a.b> https://a.b/c ![alt](file:///tmp/a.png) [](https://x.y) ñ";
        let (lines, rendered) = laid(md, 80);
        assert_eq!(text(&lines), ["me@a.b https://a.b/c alt https://x.y ñ"]);
        assert_eq!(span(&lines, "https://x.y").style, URL);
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
                "first line",
                "second line",
                "",
                "│ quoted",
                "│ text"
            ]
        );
        assert_eq!(span(&lines, "Title").style, Style::new().bold().fg(ACCENT));
    }

    #[test]
    fn code_blocks_keep_their_spacing_on_a_band() {
        let theme = Theme::new(true, false);
        let lines = render("```sh\ncargo test\n  --workspace\n```\nafter", 20, theme);
        assert_eq!(
            text(&lines),
            [" cargo test         ", "   --workspace      ", "", "after",]
        );
        assert_eq!(lines[0].spans[0].style, theme.code_style());
    }

    #[test]
    fn emphasis_and_strikethrough() {
        let lines = render("**bold** *it* ~~old~~", 40, Theme::default());
        assert_eq!(span(&lines, "bold").style, Style::new().bold());
        assert_eq!(span(&lines, "it").style, Style::new().italic());
        assert_eq!(span(&lines, "old").style, Style::new().crossed_out());
    }

    fn inline_text(title: &str) -> Vec<(String, Style)> {
        inline(title, Theme::default())
            .into_iter()
            .map(|s| (s.content.to_string(), s.style))
            .collect()
    }

    fn joined(title: &str) -> String {
        inline_text(title).into_iter().map(|(t, _)| t).collect()
    }

    #[test]
    fn inline_leaves_plain_text_alone() {
        assert_eq!(inline_text("buy milk"), [("buy milk".into(), Style::new())]);
        assert_eq!(inline_text(""), []);
    }

    #[test]
    fn inline_styles_bold_italic_strikethrough_and_code() {
        let code = Theme::default().code_style();
        assert_eq!(
            inline_text("a **b** *c* ~~d~~ `e`"),
            [
                ("a ".into(), Style::new()),
                ("b".into(), Style::new().bold()),
                (" ".into(), Style::new()),
                ("c".into(), Style::new().italic()),
                (" ".into(), Style::new()),
                ("d".into(), Style::new().crossed_out()),
                (" ".into(), Style::new()),
                ("e".into(), code),
            ]
        );
    }

    #[test]
    fn inline_combines_nested_styles() {
        assert_eq!(
            inline_text("**a *b* c**"),
            [
                ("a ".into(), Style::new().bold()),
                ("b".into(), Style::new().bold().italic()),
                (" c".into(), Style::new().bold()),
            ]
        );
    }

    #[test]
    fn inline_keeps_unclosed_and_literal_markers() {
        assert_eq!(joined("**x"), "**x");
        assert_eq!(joined("2 * 3"), "2 * 3");
        assert!(inline_text("2 * 3").iter().all(|(_, s)| *s == Style::new()));
    }

    #[test]
    fn inline_ignores_block_syntax() {
        for title in [
            "# not a heading",
            "- item",
            "1. one",
            "> quote",
            "---",
            "```",
        ] {
            assert_eq!(joined(title), title);
        }
    }

    #[test]
    fn inline_keeps_links_and_html_as_written() {
        assert_eq!(joined("see [a](http://b) now"), "see [a](http://b) now");
        assert_eq!(joined("![a](b) x"), "![a](b) x");
        assert_eq!(joined("a <b>c</b>"), "a <b>c</b>");
    }

    #[test]
    fn plain_titles_come_back_as_their_words_in_one_style() {
        let mut chars: Vec<char> = (' '..='~').collect();
        chars.extend([
            '\0', '\t', '\n', '\r', '\u{1}', '\u{7f}', '\u{85}', '\u{a0}',
        ]);
        chars.extend([
            'é', 'ß', '日', '🎉', '\u{301}', '\u{200b}', '\u{2028}', '\u{3000}',
        ]);
        chars.extend(['\u{feff}', '\u{fffd}', '＊', '＿', '｀']);
        let mut plain = 0;
        for c in chars {
            for title in [
                format!("{c}"),
                format!("a{c}b"),
                format!("{c}a"),
                format!("a {c}{c} b"),
                format!("a{c}"),
                format!("{c}{c}{c}"),
                format!("1{c} a"),
            ] {
                if !is_plain(&title) {
                    continue;
                }
                plain += 1;
                let spans = inline_text(&title);
                let words = title.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(
                    spans.iter().all(|(_, style)| *style == Style::new()),
                    "{title:?}: {spans:?}"
                );
                assert_eq!(joined(&title), words, "{title:?}");
            }
        }
        assert!(plain > 400, "most characters are plain: {plain}");
        for title in [
            "**b**", "`c`", "[a](b)", "<b>", "&amp;", "\\*", "~~x~~", "a_b_",
        ] {
            assert!(!is_plain(title), "{title:?}");
        }
    }

    #[test]
    fn inline_collapses_whitespace() {
        assert_eq!(joined("  a \t  b\n c "), "a b c");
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
                (" abcdefghij ".into(), Join::Break),
                (
                    " kl         ".into(),
                    Join::Wrap {
                        space: false,
                        indent: 1
                    }
                ),
            ]
        );
    }
}
