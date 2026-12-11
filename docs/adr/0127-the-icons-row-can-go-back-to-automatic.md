# 0127. The icons row can go back to automatic

- Status: Accepted; amends [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) and [0109](0109-terminal-app-turns-icons-off-when-its-font-is-not-a-nerd-font.md) (point 3)
- Date: 2026-12-11

## Context

[0109](0109-terminal-app-turns-icons-off-when-its-font-is-not-a-nerd-font.md) detects whether Terminal.app's font is a Nerd Font, but only as the default of `tui.icons`: an explicit value always wins, and the only way back was `nudo config unset tui.icons`. The settings tab ([0087](0087-the-tui-writes-config-toml-from-the-dashboard.md)) wrote `tui.icons = true|false` on every change, so after one toggle the detection stopped acting, with no sign of it in the TUI.

## Decision

1. **The Icons row has three values, in this order: automatic, on, off**, then automatic again, like the Language row. Automatic is the empty value in the `Snapshot` (the entry's source is `default`), and saving it deletes `tui.icons` from the file, as `nudo config unset tui.icons` does.
2. **The row shows what was detected**: `Automatic (on)` or `Automatic (off)`, from `Snapshot::icons_detected` (`Config::tui_icons_detected()`). Outside Terminal.app that is always on. The text is not dimmed, as Language's `Automatic`.
3. **With `NUDO_TUI_ICONS` the row stays fixed** and shows on or off with the environment note; there is no automatic.
4. **The change applies live**, as before (0087 point 3).
5. **The other on/off rows keep two values**: key hints, auto-start and backups have a fixed default and nothing to detect.
6. `nudo config get` and `effective` do not change.

## Consequences

- The detection of 0109 can be brought back from the TUI.
- A file written by an older version with an explicit value still shows on or off.
- The help of the row says what automatic does in Terminal.app.

## Alternatives considered

- **Keep two values and tell the user to run `nudo config unset tui.icons`.** Nothing in the TUI says so.
- **Three values for every on/off row.** The others have no detection, so automatic would mean nothing.
