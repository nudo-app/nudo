# 0079. Links are underlined with dots

- Status: Accepted; amended by [0102](0102-terminal-app-keeps-the-plain-underline.md)
- Date: 2026-12-06

## Context

In the embedded themes every underline is a link: the URLs, the task links and the address that follows the text of a Markdown link ([0045](0045-the-tui-colours-come-from-an-embedded-theme.md)). A user theme can set `underlined` on any style, though. The plain line of the underline is heavy under long URLs and in notes with many links. Terminals that follow kitty's extension of SGR 4 (Ghostty, kitty, WezTerm, iTerm2) can draw it as a row of dots, which is lighter and reads as "this opens".

## Decision

1. **The underline of a link is dotted** where the terminal knows the underline styles: the frame on its way to the terminal puts `CSI 4:4 m` in front of the symbol of every underlined cell (`hyperlink::dot_underlines`), after ratatui's own `SGR 4`. A terminal that does not know the styles keeps the plain line.
2. **It is done on the frame sent to the terminal, not in the view.** The view still draws plain underlines, so what the tests read of a frame stays text; only the runtime's draw dots them.
3. **The sequence takes no column**: a cell that is dotted gets a forced width, the one its symbol shows, as the cells of [OSC 8](0032-tui-links-as-osc-8-hyperlinks.md) links do; a link keeps its own.
4. **It is not a key of the theme.** Any underlined cell gets dots, which in the embedded themes are only links; a user theme that underlines something else gets dots there too, and one that wants plain underlines on links can drop `underlined`.

## Consequences

- Links look lighter in the terminals that know the styles, and the same as before in the others.
- A new underline that is not a link, in a theme or in the view, is dotted too; then this has to become a key of the style.
