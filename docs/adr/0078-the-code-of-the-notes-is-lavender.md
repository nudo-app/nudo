# 0078. The code of the notes is lavender

- Status: Accepted; amends [0055](0055-the-code-of-the-notes-has-a-colour-of-its-own.md)
- Date: 2026-12-06

## Context

[0055](0055-the-code-of-the-notes-has-a-colour-of-its-own.md) drew the code of the notes in `magenta`, a colour no other key of the default theme uses, so that code would not be taken for a link. `magenta` is a colour of the terminal's palette: its shade is the terminal's, and in many palettes it is loud next to the rest of the text, the more so in notes with a lot of inline code. The user prefers the soft lavender in which Claude Code draws code.

## Decision

1. **The default theme's code is lavender**: `#b1b9f9` on a dark terminal and `#5769f7` on a light one, fixed colours instead of a colour of the palette, so the shade no longer depends on the terminal. Without 24-bit colour, each maps to the nearest of the 256 colours, as every hex colour of a theme does. Point 3 of 0055 is amended.
2. **It is still a colour no other key of the default uses**: the links stay blue and underlined, so code is not taken for a link.
3. **The mono theme keeps its gray**, and the tokens of a highlighted block keep their colours ([0056](0056-code-blocks-are-highlighted-by-the-language-of-their-fence.md)); a token the theme leaves out is drawn in the new colour.

## Consequences

- The code looks the same in every terminal that shows 24-bit colour, whatever its palette.
- A theme that extends the default and sets `code` keeps its own colour.
