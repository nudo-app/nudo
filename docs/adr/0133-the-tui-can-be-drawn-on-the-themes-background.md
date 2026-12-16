# 0133. The TUI can be drawn on the theme's background

- Status: Accepted; amends [0045](0045-the-tui-colours-come-from-an-embedded-theme.md) and [0110](0110-the-tui-follows-the-terminal-and-a-late-answer-is-never-a-key.md); amended by [0173](0173-darkgray-is-drawn-from-the-known-background.md)
- Date: 2026-12-12

## Context

The TUI draws on the terminal's own background: it leaves `Reset` in the cells it does not colour, so the terminal's transparency, blur or image show through, and it asks the terminal for its colours to pick the light or the dark styles ([0110](0110-the-tui-follows-the-terminal-and-a-late-answer-is-never-a-key.md)). A theme of the catalog ([0132](0132-the-embedded-themes-include-a-catalog-of-twenty.md)) carries the background it was drawn on in `[background]`, but nothing painted it, so a Catppuccin theme on a white terminal mixed its pastel text with that white.

## Decision

1. **A setting.** `tui.background` (`NUDO_TUI_BACKGROUND`) is `terminal` (the default: today's behaviour) or `theme`. It is a row of the Settings tab, written like `tui.theme` ([0087](0087-the-tui-writes-config-toml-from-the-dashboard.md)), and a change reaches the open TUI like the theme's does ([0047](0047-the-tui-reloads-its-theme-and-density-while-open.md)).
2. **One function.** `Theme::for_terminal(detected, &Loaded, background)` is the only place that builds the theme the TUI draws with, at start, when the terminal is asked again and when the settings reload. The event loop keeps what the terminal last said (`detected`) apart from the theme drawn, so a theme that changes the mode does not hide the terminal's own.
3. **When it paints.** Only with `theme`, 24-bit colour (`COLORTERM=truecolor|24bit`) and a theme with a `[background]` `color`. Then the theme is drawn on that colour, in the mode its luminance gives (black or white text by APCA, as for the pills, [0075](0075-pill-text-is-black-or-white-by-apca.md)), whatever the terminal's mode is, with `text` (black or white by contrast when the theme gives none) for what was the terminal's own foreground. Surfaces move off that background as they do off the terminal's.
4. **Otherwise the terminal's.** Without truecolor there is no reliable RGB to paint, and a 256-colour approximation of the background would not be the colour the theme chose, so the setting is ignored; the same when the theme has no `[background]`. The row says why next to its value (`terminal's: no 24-bit colour`, `terminal's: the theme has none`), as the backups rows say they are off. The file keeps `theme`: a better terminal or another theme paints it.
5. **Painting.** `to_terminal`, the last step before the terminal ([0111](0111-the-selection-bar-is-a-whole-cell-in-every-terminal.md)), replaces a `Reset` background with the theme's and a `Reset` foreground with its text. The buffer a test reads is unchanged, since that step never runs in a test.
6. **No leak per switch.** `Theme` points to its `Styles`, which were leaked on every change ([0047](0047-the-tui-reloads-its-theme-and-density-while-open.md)). They are now interned: one copy per distinct `Styles`, found again when a theme comes back, so switching between themes costs nothing after the first time.

## Consequences

- `Theme` grows by 8 bytes (the text colour, and why it is not painted).
- A theme with `[background]` on a terminal of the other mode now looks as it was drawn; the terminal's transparency or image is lost while `theme` is on, which is why it is not the default.
- The picker of themes can show each in its own background through the same function.

## Alternatives considered

- **Approximating the background with the 256 colours.** The nearest index is a visibly different colour, and the user chose to leave the terminal's.
- **Painting the theme's background always when it has one.** It takes away the terminal's transparency and image from whoever chose a theme only for its colours.
- **Setting the terminal's background with an OSC sequence.** Not all terminals accept it, it outlives a crash, and it changes the terminal outside nudo.
