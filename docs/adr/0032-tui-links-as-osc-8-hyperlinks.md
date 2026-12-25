# 0032. Links in the TUI are OSC 8 hyperlinks

- Status: Accepted; amends 0028; amended by [0033](0033-tui-opens-web-links-on-a-plain-click.md) and [2026-12-25-the-tui-asks-before-opening-a-file-that-can-run](2026-12-25-the-tui-asks-before-opening-a-file-that-can-run.md)
- Date: 2026-11-13

## Context

The TUI renders notes and comments from Markdown. A `[text](url)` link showed its text and then its address, dim and underlined, so that the terminal could spot the address and open it on a click. Long addresses took rows, and a link the terminal could not see whole (cut by wrapping) did not open (#521).

Terminals such as iTerm2, WezTerm, kitty and Ghostty support OSC 8: `ESC ]8;params;URI ESC \` opens a link around the text that follows, and `ESC ]8;; ESC \` closes it. The terminal opens it itself, on its own modifier-click, so nudo never launches a browser.

Ratatui 0.30 (ratatui-core 0.1) has no hyperlink type and drops every grapheme with a `Cc` character from the spans it renders, which is what 0028 point 7 relies on. Its crossterm backend prints each cell's symbol as it is, and `CellDiffOption::ForcedWidth` lets a cell carry a symbol longer than the columns it takes.

## Decision

1. **Which links.** A link, autolink, email autolink or image in notes or comments whose destination is an `http`, `https`, `mailto` or `file` URL, and a bare `http(s)://` URL in their text, is a hyperlink. It shows its text only (its address if it has no text), accent-colored and underlined. Any other link keeps showing its address beside its text. Titles are out of scope: their links stay as written.
2. **What reaches the terminal** (`view/hyperlink.rs`, `target`). The scheme must be one of the four above, in any case. A destination with any control character (`Cc`) or whitespace is not a hyperlink, nor one longer than 2048 bytes once encoded. Other non-ASCII characters are percent-encoded as UTF-8, so the sequence holds printable ASCII only. This is what stands between stored text and the terminal on this path, which does not go through ratatui's filter: it amends 0028 point 7.
3. **How.** The Markdown renderer records the columns each link's text takes on the rows it lays out. After drawing the text and its selection, the detail wraps every cell of those columns in its own OSC 8 sequence, with an `id` shared by the pieces of a wrapped link, and forces the cell's width to what its text takes. Each cell carrying the whole link keeps a partial redraw (a selection, a highlight) correct; unchanged cells are not sent again.
4. **Always on.** Terminals cannot be asked whether they support OSC 8. One that does not ignores the sequence and shows the text, which cannot then be opened; its address is still in the notes (`N` opens them in `$EDITOR`).
5. **The mouse stays as it is.** nudo does not open links; the terminal decides what its modifier-click does under mouse capture. Copying a selection copies the text shown, not the address.

## Consequences

- Links take the room of their text only, and a wrapped link opens whole.
- Addresses of web, mail and file links are no longer visible in the TUI. Links to other schemes and relative paths look as before.
- A cell keeps its forced width until reset. Frames start from reset buffers and overlays start with `Clear`, so this holds today; an overlay drawn over the detail without `Clear` would inherit it.
- A terminal or multiplexer that counts the OSC payload as printable text would shift the rest of the row. If one in use does, a `tui.hyperlinks = false` setting can turn them off.
- A short id that is a hyperlink's text is not a link to that task: the written destination wins.
