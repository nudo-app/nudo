# 0055. The code of the notes has a colour of its own, with no background

- Status: Accepted; amends [0045](0045-the-tui-colours-come-from-an-embedded-theme.md); amended by [0056](0056-code-blocks-are-highlighted-by-the-language-of-their-fence.md) and [0078](0078-the-code-of-the-notes-is-lavender.md)
- Date: 2026-11-18

## Context

[0045](0045-the-tui-colours-come-from-an-embedded-theme.md) gave the code of the notes a surface of its own, `[surfaces.code]`: a band a shade off the terminal's background, as wide as the code, with the terminal's own text on it. That band was one of the surfaces of a row, and the code of the notes is not a row: it drew a rectangle where there was text, cut the notes into pieces of its own width, and left the code, the one part of a note that is not prose, looking like the rest of it (#646).

A theme has one key per thing it draws. The code had one, a surface, and no colour of its own, so a theme could say how far the background of the code moved from the terminal's, but not what colour the code should be.

## Decision

1. **The code of the notes is drawn in a colour of its own, with no background.** Inline code and the code of a block are both drawn in the theme's `markdown.code` style. A theme may give that style a background, but the default theme gives it none.
2. **The key is `[markdown] code`, and `[surfaces.code]` is gone.** Point 5 of 0045 is amended: `[markdown]` gains `code` and `[surfaces]` loses `code`. The keys are closed (`deny_unknown_fields`), so a theme file with `[surfaces.code]` no longer loads: the error names the key (`` unknown field `code` ``) and the file.
3. **The default theme's code is magenta**, a colour no other key of the default uses. `accent` already paints the headings, the URLs and the links, and `link_text` is not underlined, so the code in `accent` would be taken for a link that can be opened.
4. **The mono theme's code is a gray**, like every other colour it draws: `gray` on a dark terminal and 240 on a light one, the values of its `warning`. The mono theme sets every key the default does not leave gray.
5. **A block of code is indented two columns and ends where the code ends.** It is not padded to the width of the text and it is not a band. Two columns are the indent of a list item and of a quoted line.
6. **`Theme::code_style()` gives that style**, like the other styles of `[markdown]`, and the places that draw the code (the notes, the titles, the comments) do not change.

## Consequences

- A theme written before this that has `[surfaces.code]` stops loading, and its author has to take the key away. The error says which key and which file.
- The code of a title, of a comment and of a block is drawn the same way: one key for all of it.
- A block of code no longer fills the width of the detail panel, so the text around it is not cut into pieces of its width.
- The surface of the code is gone from `Surfaces`, from the theme file and from the golden of the default theme; the golden has the colour of the code instead.

## Alternatives considered

- **A colour on the band.** The band is what the issue complains about: it draws a rectangle where there is text. A colour and a band would be two keys for one thing.
- **Keeping `[surfaces.code]` for something else.** Nothing else used it: the code was its only user.
- **A colour per kind of code** (a keyword, a string). That is syntax highlighting, which needs the language of the block and a table of its own; it is another decision, and it is not built.
