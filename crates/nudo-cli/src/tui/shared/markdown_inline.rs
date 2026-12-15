//! Task titles as inline Markdown: bold, italic, strikethrough and code on one line.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use ratatui::style::Style;
use ratatui::text::Span;

use crate::tui::shared::theme::Theme;

/// Renders a task title as inline Markdown: bold, italic, strikethrough and code.
/// Block syntax (`#`, `-`, `1.`, `>`) and links stay as written. Whitespace collapses,
/// so the result is a single line of spans, ready for [`wrap_spans`](crate::tui::shared::text::wrap_spans).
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
