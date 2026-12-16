# 0175. The TUI leaves a top margin in Warp

- Status: Accepted; builds on [0109](0109-terminal-app-turns-icons-off-when-its-font-is-not-a-nerd-font.md) and [0127](0127-the-icons-row-can-go-back-to-automatic.md)
- Date: 2026-12-16

## Context

Most terminals put padding of their own around a full-screen program. Warp, with its default settings, does not: the TUI's header touches Warp's tab bar. Warp's "custom padding in alt-screen" adds some, but it is not painted with the theme's background (ADR 0133), so with `tui.background = "theme"` the gap stays the terminal's colour. Warp says who it is in `TERM_PROGRAM=WarpTerminal`.

## Decision

1. **A new key, `tui.top_margin`** (`true`/`false`, `NUDO_TUI_TOP_MARGIN`), leaves the screen's first row empty. Unset, it is on when `TERM_PROGRAM` is `WarpTerminal` and off otherwise, as `tui.icons` follows its detection (ADR 0109). Inside tmux `TERM_PROGRAM` is tmux's, and there is no margin; zellij, screen and other hosts started from a Warp shell keep Warp's, and get it, which `false` takes off.
2. **The row is `Reset`**, so it is painted with the theme's background when that is drawn, and is the terminal's otherwise. Everything else is drawn below it, and the frame map has the panels where they are, so clicks follow. A screen of one row keeps it.
3. **The Settings tab has a Top margin row** under Key hints, with Automatic, on and off, as Icons (ADR 0127): Automatic deletes the key and shows what was detected. It applies to the open TUI when the config file changes, without a restart.

## Discarded

- **Margins on the sides, or a number of rows.** The tab bar is the only edge that touches; one row is enough.
- **Detecting Warp only, with no key.** Whoever already uses Warp's own padding would get two.
- **Leaving it to Warp's padding.** It is not painted with the theme's background.

## Consequences

- In Warp the TUI has one row less for its panels, unless `tui.top_margin` is false.
