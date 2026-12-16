# 0173. `darkgray` is drawn from the known background

- Status: Accepted; amends 0133 and 0171
- Date: 2026-12-16

## Context

The default theme's `dim` is `darkgray`, the terminal's ANSI 8, and so is every style that says `fg = "dim"` (the version under the logo, the sidebar's counts, the footer's keys, the help's headings). Each terminal shows ANSI 8 its own way. Warp's palette puts it as a dark teal almost the colour of its own background and of the default theme's `#152026` ([0171](0171-the-default-theme-takes-the-logos-colours-and-background.md)), so that text was nearly invisible there with both values of `tui.background`. Not even xterm's grey reaches the least contrast of `dim` (APCA 30) on `#152026`, and the other ANSI colours of `default` (`red`, `blue`) fall short of 45 there too. Point 5 of [0133](0133-the-tui-can-be-drawn-on-the-themes-background.md) painted only the `Reset` colours, leaving the named ones to the terminal's palette, which is drawn for its own background, not the theme's.

## Decision

1. **`darkgray` is halfway from the known background.** When the terminal told its background (OSC 11), every `darkgray` (or index 8) of the palette, the markdown and the syntax becomes that background mixed halfway toward white on a dark one, or toward black on a light one. On pure black or white it is `#808080`, xterm's grey. Without a known background it stays `darkgray`. It is the same for every terminal: nothing detects Warp. Without 24-bit colour it is the nearest grey of the 256.
2. **On the theme's background, the 16 ANSI colours take the theme's.** With `tui.background = "theme"` painted, `darkgray` is the same mix from the theme's background; `gray` the mix at 80 %; `white` and `black` pure white and black; and the other twelve take the RGB of the theme's `[tones]` (`red` its `red`, `lightred` its `bright_red`...), or xterm's when a tone is itself a name. This amends point 5 of 0133.
3. **With the terminal's background, the other ANSI colours stay.** `red`, `yellow`, the syntax's colours and `gray` are the terminal's, drawn for its background.
4. The surfaces and the tones themselves do not change.

## Consequences

- `dim` reads on any background the terminal tells, whatever its palette, and stays below `soft_text` (70 % of the way).
- On the theme's background, `default` draws no colour of the terminal's palette, and its `danger` and `warning` reach APCA 45.
- A user theme that names ANSI colours is drawn with its own tones on a painted background.

## Discarded

- **Asking the terminal for its palette (OSC 4).** Asynchronous, not answered by every terminal, and it would not fix a palette whose ANSI 8 is too close to its background.
- **A fixed RGB `dim` in `default.toml`.** It would assume a background and change the look on every terminal, and leave user themes that name `darkgray` as they were.
- **Detecting Warp.** The fault is any palette with a dark ANSI 8, not one terminal.
