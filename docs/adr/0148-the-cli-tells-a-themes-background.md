# 0148. The CLI tells a theme's background

- Status: Accepted; builds on [0133](0133-the-tui-can-be-drawn-on-the-themes-background.md)
- Date: 2026-12-12

## Context

The TUI can paint the theme's background ([0133](0133-the-tui-can-be-drawn-on-the-themes-background.md)). A program that hosts the TUI in a panel (the Herdr mod) wants the panel to take that background too, and has no way to learn it without opening the TUI. Setting the terminal's background with OSC 11 was tried in a Herdr panel and did not tint its padding; 0133 had already ruled it out.

## Decision

1. **`nudo theme show [name]`** loads the theme as the TUI does (`theme::load` with `Source::Name`) and prints its name, its source (`embedded` or `user`), its file (`path`, or null), its `background` (`rrggbb` without `#`, or null) and whether it is `light` (or null). With no name it uses `tui.theme`: the environment, then the config file, then `default`.
2. **A theme without `[background]`** gives null for both and exits 0. A name that is invalid, unknown or whose `extends` is broken or loops fails with code `config`, as `theme check` does.
3. **Text output** is `name: background #rrggbb (dark|light)` or `name: no background of its own`, in the user's language. `--json` is not translated.
4. **Whether the TUI paints it is left out.** That depends on `COLORTERM` in the TUI's terminal, not the caller's; `nudo config get tui.background` already tells the setting.

## Consequences

- An outside program reads the background from one command, with no TUI and no server.
- The output has the shape of `theme list`, so it is stable for scripts.

## Alternatives considered

- **OSC 11 from the TUI**: ruled out by 0133 and by the test in Herdr, which changed nothing.
- **State files the TUI writes**: a second source of truth that goes stale when the theme changes.
