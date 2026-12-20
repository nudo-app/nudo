//! Ratatui [`Line`]s as text with ANSI escapes, so that the Markdown the TUI renders can be
//! printed by the CLI (`nudo show`, `nudo comment ls`). The colours go through a
//! [`Style`], which picks 24-bit or 256-colour output and paints nothing without a terminal.

use nudo_core::text::escape_notes;
use ratatui::style::{Modifier, Style as Cell};
use ratatui::text::Line;

use super::Style;

/// The widest a rendered Markdown block gets, so that a wide terminal does not give
/// lines too long to read; and the narrowest, for a terminal that does not say.
const MAX_WIDTH: usize = 100;
const MIN_WIDTH: usize = 20;
const FALLBACK_WIDTH: usize = 80;

/// `md` rendered as Markdown for the terminal, one string per line, each indented `indent`
/// columns (blank lines stay empty), wrapped to the terminal's width. `None` when `style`
/// does not paint: the caller prints the text as it is then, as it always did.
pub(crate) fn markdown_block(md: &str, indent: usize, style: &Style) -> Option<Vec<String>> {
    let columns = crossterm::terminal::size().map_or(FALLBACK_WIDTH, |(w, _)| usize::from(w));
    let width = columns.clamp(MIN_WIDTH, MAX_WIDTH).saturating_sub(indent);
    // Escaped first: a control character in the text must not reach the terminal.
    let lines = style.markdown(&escape_notes(md.trim_end()), width)?;
    let pad = " ".repeat(indent);
    Some(
        lines
            .iter()
            .map(|line| match line_ansi(line, style) {
                text if text.is_empty() => text,
                text => format!("{pad}{text}"),
            })
            .collect(),
    )
}

/// The SGR parameters for the modifiers `cell` has, in a fixed order.
const MODIFIERS: [(Modifier, &str); 6] = [
    (Modifier::BOLD, "1"),
    (Modifier::DIM, "2"),
    (Modifier::ITALIC, "3"),
    (Modifier::UNDERLINED, "4"),
    (Modifier::REVERSED, "7"),
    (Modifier::CROSSED_OUT, "9"),
];

/// `line` as one string, each span's text escaped (the Markdown parser decodes character
/// references such as `&#27;` into control characters, which must not reach the terminal): each span in its own colours and modifiers (the line's style under
/// the span's), reset after it. A span with no style is left bare.
pub(crate) fn line_ansi(line: &Line<'_>, style: &Style) -> String {
    let mut out = String::new();
    for span in &line.spans {
        let cell = line.style.patch(span.style);
        let params = params(&cell, style);
        let text = escape_notes(&span.content);
        if params.is_empty() {
            out.push_str(&text);
        } else {
            out.push_str(&format!("\x1b[{params}m{text}\x1b[0m"));
        }
    }
    out
}

/// The SGR parameters of `cell`, joined by `;`.
fn params(cell: &Cell, style: &Style) -> String {
    let mut params: Vec<String> = MODIFIERS
        .iter()
        .filter(|(m, _)| cell.add_modifier.contains(*m) && !cell.sub_modifier.contains(*m))
        .map(|(_, p)| (*p).to_string())
        .collect();
    params.extend(cell.fg.and_then(|c| style.colour_params(c, false)));
    params.extend(cell.bg.and_then(|c| style.colour_params(c, true)));
    params.join(";")
}

#[cfg(test)]
mod tests {
    use ratatui::style::Color;
    use ratatui::text::Span;

    use super::*;
    use crate::theme;

    #[test]
    fn spans_carry_their_modifiers_and_colours() {
        let style = Style::themed(theme::default_styles(false), true);
        let line = Line::from(vec![
            Span::raw("plain "),
            Span::styled(
                "bold",
                Cell::new()
                    .add_modifier(Modifier::BOLD | Modifier::ITALIC)
                    .fg(Color::Rgb(1, 2, 3)),
            ),
            Span::styled(" code", Cell::new().fg(Color::Red).bg(Color::Rgb(4, 5, 6))),
        ]);
        assert_eq!(
            line_ansi(&line, &style),
            "plain \x1b[1;3;38;2;1;2;3mbold\x1b[0m\x1b[31;48;2;4;5;6m code\x1b[0m"
        );
    }

    #[test]
    fn decoded_control_characters_never_reach_the_terminal() {
        let style = Style::themed(theme::default_styles(false), true);
        for md in [
            "a &#27;[2J b",
            "x &#x1b;]0;pwned&#7; y",
            "<span>&#27;[5m</span>",
        ] {
            let lines = markdown_block(md, 0, &style).unwrap().join("\n");
            let bare = lines.replace("\x1b[0m", "");
            assert!(!lines.contains('\u{7}'), "{lines:?}");
            // The only escapes left are the converter's own SGR sequences.
            assert!(
                bare.split('\x1b')
                    .skip(1)
                    .all(|r| r.starts_with('[') && r.contains('m')),
                "{lines:?}"
            );
            assert!(
                !lines.contains("\x1b[2J")
                    && !lines.contains("\x1b]")
                    && !lines.contains("\x1b[5m"),
                "{lines:?}"
            );
        }
    }

    #[test]
    fn the_line_style_sits_under_the_span_style() {
        let style = Style::themed(theme::default_styles(false), false);
        let line = Line::from(vec![
            Span::raw("a"),
            Span::styled("b", Cell::new().fg(Color::Blue)),
        ])
        .style(Cell::new().add_modifier(Modifier::DIM).fg(Color::Green));
        assert_eq!(
            line_ansi(&line, &style),
            "\x1b[2;32ma\x1b[0m\x1b[2;34mb\x1b[0m"
        );
    }

    #[test]
    fn the_terminals_own_colour_and_a_plain_style_add_nothing() {
        let line = Line::from(Span::styled("a", Cell::new().fg(Color::Reset)));
        assert_eq!(
            line_ansi(&line, &Style::themed(theme::default_styles(false), true)),
            "a"
        );
        let bold = Line::from(Span::styled("a", Cell::new().fg(Color::Red)));
        assert_eq!(line_ansi(&bold, &Style::plain()), "a");
    }

    #[test]
    fn a_background_in_the_256_palette_uses_48_5() {
        let style = Style::themed(theme::default_styles(false), false);
        let line = Line::from(Span::styled("a", Cell::new().bg(Color::Rgb(0, 255, 0))));
        assert_eq!(line_ansi(&line, &style), "\x1b[48;5;46ma\x1b[0m");
    }
}
