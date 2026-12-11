# 0089. The TUI also reloads blink, stage pill, key hints and author

- Status: Accepted; amends [0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) and [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md); amended by [0106](0106-blink-and-the-stage-pill-are-not-settings.md)
- Date: 2026-12-08

## Context

[0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) point 1 reloads the theme and the density while the TUI is open, and [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) adds `tui.icons`. `tui.blink`, `tui.stage_pill` and `tui.key_hints` came later and are still read once at startup, and so is `author`. The Settings tab ([0084](0084-the-dashboard-is-a-screen-below-the-modals.md)) gets a row for each of them, and a row that saves a value the TUI only picks up on the next start would look broken. `App` already has a setter for each of the three, and the view reads them on every frame, so applying them live costs nothing.

## Decision

1. **The three `tui.*` keys reload.** `Settings` carries `blink`, `stage_pill` and `key_hints`, `runtime/settings.rs::load` fills them from `Config`, and the event loop applies them with `App::set_blink`, `set_stage_pill` and `set_key_hints` on every `BgMsg::Settings`, as it does the density and the icons. Editing `config.toml` by hand works the same way.
2. **`author` reloads too.** The key joins the same list so that the row that edits it (the author of comments and of the autostart issue) does not need an ADR of its own. It is applied when that row lands; until then it is read at startup.
3. **Rows are on/off toggles.** Each is a `Setting` variant ([0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) point 4) whose choices are `true` and `false`; one fixed by its `NUDO_TUI_*` variable is dimmed and only says so.
4. **What each option does does not change.**

## Consequences

- After this, every `tui.*` key but the language reloads without a restart; `lang`, the server URL and the other keys keep needing one until their rows say otherwise.
- A reload that fails still keeps the previous settings and says so in the footer ([0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) point 5).

## Alternatives considered

- **Keep them at startup and say "restart" in the tab.** The tab would write a value that shows nothing, which is what reloading the theme was meant to avoid.
