//! Notes in the task detail: Markdown rendered as styled lines that fit the width.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, TextMergeStream};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use super::ui::{ACCENT, DIM};

/// Renders `md` as lines no wider than `width`. Words wrap whole, so a URL that fits
/// the width stays on one line and the terminal can still open it.
pub fn render(md: &str, width: usize, light: bool) -> Vec<Line<'static>> {
    let mut writer = Writer {
        width: width.max(1),
        light,
        lines: Vec::new(),
        spans: Vec::new(),
        styles: Vec::new(),
        containers: Vec::new(),
        marker: None,
        lists: Vec::new(),
        link: None,
        code: None,
        blank: false,
    };
    let options = Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    for event in TextMergeStream::new(Parser::new_ext(md, options)) {
        writer.event(event);
    }
    writer.flush();
    writer.lines
}

/// Background of code, a shade off the terminal's own.
fn code_bg(light: bool) -> Color {
    if light {
        Color::Indexed(254)
    } else {
        Color::Indexed(236)
    }
}

fn code_style(light: bool) -> Style {
    let fg = if light {
        Color::Indexed(130)
    } else {
        Color::Indexed(216)
    };
    Style::new().fg(fg).bg(code_bg(light))
}

/// What the terminal can open is underlined: bare URLs, and the address beside a link.
const URL: Style = Style::new().fg(ACCENT).add_modifier(Modifier::UNDERLINED);
const LINK_TEXT: Style = Style::new().fg(ACCENT);
const LINK_URL: Style = DIM.add_modifier(Modifier::UNDERLINED);

/// A block that indents what it holds.
enum Container {
    Quote,
    /// A list item, with the width of its marker.
    Item(usize),
}

struct Writer {
    width: usize,
    light: bool,
    lines: Vec<Line<'static>>,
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
    /// Text of the open code block.
    code: Option<String>,
    /// A blank line is due before the next block.
    blank: bool,
}

impl Writer {
    fn event(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => match &mut self.code {
                Some(code) => code.push_str(&text),
                None => self.text(&text),
            },
            Event::Code(code) => self.push(code.to_string(), code_style(self.light)),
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
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                self.styles.push(LINK_TEXT);
                self.link = Some((dest_url.to_string(), self.spans.len()));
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
                    self.lines.push(Line::from(line));
                }
                self.containers.pop();
                self.marker = None;
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => {
                self.styles.pop();
            }
            TagEnd::Link | TagEnd::Image => {
                self.styles.pop();
                // Links whose text is not the address show it beside them, in gray;
                // the others are the address itself.
                if let Some((url, from)) = self.link.take() {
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
            }
            _ => {}
        }
    }

    /// Text, with bare URLs underlined like links.
    fn text(&mut self, text: &str) {
        if self.link.is_some() {
            return self.push(text.to_string(), self.style());
        }
        let mut rest = text;
        while let Some((start, end)) = find_url(rest) {
            self.push(rest[..start].to_string(), self.style());
            self.push(rest[start..end].to_string(), self.style().patch(URL));
            rest = &rest[end..];
        }
        self.push(rest.to_string(), self.style());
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
            self.lines.push(Line::from(prefix));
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
        // An item's marker waits for its text, which may come in a paragraph.
        if self.spans.is_empty() {
            return;
        }
        let spans = std::mem::take(&mut self.spans);
        for (i, row) in wrap(spans, self.available()).into_iter().enumerate() {
            let mut line = self.prefix(i == 0);
            for span in row {
                match line.last_mut() {
                    Some(last) if last.style == span.style => {
                        last.content.to_mut().push_str(&span.content)
                    }
                    _ => line.push(span),
                }
            }
            self.lines.push(Line::from(line));
        }
    }

    /// Code as is, on a shaded band the width of the text; long lines are cut into rows.
    fn code_block(&mut self, code: &str) {
        let available = self.available();
        let inner = available.saturating_sub(2).max(1);
        let style = code_style(self.light);
        for source in code.trim_end_matches('\n').split('\n') {
            for row in split_width(&source.replace('\t', "    "), inner) {
                let pad = available.saturating_sub(row.width() + 1);
                let mut line = self.prefix(false);
                line.push(Span::styled(format!(" {row}{}", " ".repeat(pad)), style));
                self.lines.push(Line::from(line));
            }
        }
    }
}

/// Byte range of the first http(s) URL in `text`, without trailing punctuation.
fn find_url(text: &str) -> Option<(usize, usize)> {
    let start = ["https://", "http://"]
        .iter()
        .filter_map(|scheme| text.find(scheme))
        .min()?;
    let len = text[start..]
        .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"'))
        .unwrap_or(text.len() - start);
    let mut url = &text[start..start + len];
    loop {
        let trimmed = url.trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '*', '_']);
        // A closing parenthesis belongs to the URL only when it opened one.
        let trimmed = match trimmed.strip_suffix(')') {
            Some(t) if trimmed.matches('(').count() < trimmed.matches(')').count() => t,
            _ => trimmed,
        };
        if trimmed == url {
            break;
        }
        url = trimmed;
    }
    let end = start + url.len();
    if url.len() <= "https://".len() {
        // Just a scheme: look past it.
        return find_url(&text[end..]).map(|(s, e)| (end + s, end + e));
    }
    Some((start, end))
}

/// Splits styled text into rows of at most `width` columns, breaking between words;
/// a word longer than a row is cut.
fn wrap(spans: Vec<Span<'static>>, width: usize) -> Vec<Vec<Span<'static>>> {
    // Words and the spaces between them, each a run of spans.
    let mut tokens: Vec<(bool, Vec<Span<'static>>)> = Vec::new();
    for span in spans {
        for c in span.content.chars() {
            let space = c.is_whitespace();
            let c = if space { ' ' } else { c };
            match tokens.last_mut() {
                Some((kind, run)) if *kind == space => match run.last_mut() {
                    Some(last) if last.style == span.style => last.content.to_mut().push(c),
                    _ => run.push(Span::styled(c.to_string(), span.style)),
                },
                _ => tokens.push((space, vec![Span::styled(c.to_string(), span.style)])),
            }
        }
    }

    let run_width = |run: &[Span]| run.iter().map(|s| s.width()).sum::<usize>();
    let mut rows = Vec::new();
    let mut row: Vec<Span<'static>> = Vec::new();
    let mut row_width = 0;
    let mut gap: Vec<Span<'static>> = Vec::new();
    for (space, run) in tokens {
        if space {
            if !row.is_empty() {
                gap = run;
            }
            continue;
        }
        let word_width = run_width(&run);
        let gap_width = run_width(&gap);
        if row_width + gap_width + word_width <= width {
            row_width += gap_width + word_width;
            row.append(&mut gap);
            row.extend(run);
            continue;
        }
        gap.clear();
        if !row.is_empty() {
            rows.push(std::mem::take(&mut row));
            row_width = 0;
        }
        if word_width <= width {
            row_width = word_width;
            row = run;
            continue;
        }
        for span in run {
            for c in span.content.chars() {
                let w = c.width().unwrap_or(0);
                if row_width + w > width && row_width > 0 {
                    rows.push(std::mem::take(&mut row));
                    row_width = 0;
                }
                match row.last_mut() {
                    Some(last) if last.style == span.style => last.content.to_mut().push(c),
                    _ => row.push(Span::styled(c.to_string(), span.style)),
                }
                row_width += w;
            }
        }
    }
    if !row.is_empty() || rows.is_empty() {
        rows.push(row);
    }
    rows
}

/// Cuts `text` into pieces of at most `width` columns.
fn split_width(text: &str, width: usize) -> Vec<String> {
    let mut rows = vec![String::new()];
    let mut row_width = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if row_width + w > width && row_width > 0 {
            rows.push(String::new());
            row_width = 0;
        }
        rows.last_mut().unwrap().push(c);
        row_width += w;
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let lines = render("Set `NUDO_TOKEN` first.", 80, false);
        assert_eq!(text(&lines), ["Set NUDO_TOKEN first."]);
        assert_eq!(span(&lines, "NUDO_TOKEN").style, code_style(false));
        assert_eq!(span(&lines, "Set ").style, Style::new());
    }

    #[test]
    fn bare_urls_are_underlined_without_trailing_punctuation() {
        let lines = render(
            "See https://example.com/a_b, or (https://en.wikipedia.org/wiki/Knot_(unit)).",
            80,
            false,
        );
        assert_eq!(span(&lines, "https://example.com/a_b").style, URL);
        assert_eq!(
            span(&lines, "https://en.wikipedia.org/wiki/Knot_(unit)").style,
            URL
        );
    }

    #[test]
    fn links_show_their_address_beside_the_text() {
        let lines = render(
            "Read [the plan](https://example.com/plan) and <https://example.com>.",
            80,
            false,
        );
        assert_eq!(
            text(&lines),
            ["Read the plan https://example.com/plan and https://example.com."]
        );
        assert_eq!(span(&lines, "the plan").style, LINK_TEXT);
        assert_eq!(span(&lines, "https://example.com/plan").style, LINK_URL);
        assert_eq!(span(&lines, "https://example.com").style, URL);
    }

    #[test]
    fn urls_that_fit_are_never_split() {
        let url = "https://example.com/a/fairly/long/path";
        let lines = render(&format!("Some words before {url} and after"), 45, false);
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
            text(&render(md, 16, false)),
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
        let lines = render(md, 40, false);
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
        let lines = render("```sh\ncargo test\n  --workspace\n```\nafter", 20, true);
        assert_eq!(
            text(&lines),
            [" cargo test         ", "   --workspace      ", "", "after",]
        );
        assert_eq!(lines[0].spans[0].style, code_style(true));
    }

    #[test]
    fn emphasis_and_strikethrough() {
        let lines = render("**bold** *it* ~~old~~", 40, false);
        assert_eq!(span(&lines, "bold").style, Style::new().bold());
        assert_eq!(span(&lines, "it").style, Style::new().italic());
        assert_eq!(span(&lines, "old").style, Style::new().crossed_out());
    }
}
