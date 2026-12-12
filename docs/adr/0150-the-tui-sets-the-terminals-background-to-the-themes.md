# 0150. The TUI sets the terminal's background to the theme's

- Status: Accepted; amends [0133](0133-the-tui-can-be-drawn-on-the-themes-background.md) and [0110](0110-the-tui-follows-the-terminal-and-a-late-answer-is-never-a-key.md)
- Date: 2026-12-13

## Context

With `tui.background = theme`, the TUI paints the theme's background in its cells ([0133](0133-the-tui-can-be-drawn-on-the-themes-background.md)), but the terminal's own background, including the window padding, stays as it was. 0133 rejected `OSC 11` for this; a manual test in Ghostty has since shown that it turns the padding to the theme's colour.

## Decision

1. **Same conditions as 0133**: `theme`, truecolor and a theme with `[background]`, which `Theme::canvas()` already sums up. When they hold, the TUI sets the terminal's background with `OSC 11` before each draw, writing only when the colour changes.
2. **It follows what is painted.** That includes the theme picker's preview, a settings reload and the live switch to `terminal`, which clears it with `OSC 111`.
3. **It is cleared with `OSC 111`** on every exit the TUI controls: a normal exit, an error, a panic and opening `$EDITOR`. The next draw after the editor sets it again.
4. **No colour query while it is set** (amends 0110): the answer would be the TUI's own background, and would be kept as the terminal's. The last colours the terminal reported are kept.
5. **A SIGKILL, or a dropped SSH session, leaves the background set.** This is accepted.
6. **No setting to turn it off.** A terminal that does not understand `OSC 11` ignores it.

## Consequences

- The window padding matches the painted background.
- Herdr's panel ignores `OSC 11`, so it needs its own change in the mod; the CLI tells the background for that ([0148](0148-the-cli-tells-a-themes-background.md)).
- The TUI does not suspend with Ctrl-Z today; if it ever does, it must clear the background first.

## Alternatives considered

- **Painting the padding with cells**: not possible, the padding is outside the grid (the reason for 0133's rejection of the padding).
- **A setting for it**: one more option for something an unsupporting terminal already ignores.
