# 0106. Blink and the stage pill are not settings

- Status: Accepted; amends [0073](0073-the-theme-says-which-stages-blink.md), [0074](0074-automatic-pills-are-square-and-a-task-shows-its-stage-as-one.md) and [0089](0089-the-tui-also-reloads-blink-stage-pill-key-hints-and-author.md); amended by [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md)
- Date: 2026-12-11

## Context

`tui.blink` turns off every blinking mark, and `tui.stage_pill` hides the stage pill and leaves only the mark. Both are rows of the Settings tab ([0089](0089-the-tui-also-reloads-blink-stage-pill-key-hints-and-author.md)). Whether a stage blinks belongs to each stage, not to one switch over all of them, and the stage pill is what tells the stages apart beyond their colour, so hiding it is not worth a setting.

## Decision

1. **`tui.blink` goes.** The key, `NUDO_TUI_BLINK`, the row and `App::set_blink` are removed. The theme alone says which stages blink ([0073](0073-the-theme-says-which-stages-blink.md) point 1), and point 5 of 0073 no longer holds. A per-stage setting, if one comes, is decided with the factory.
2. **`tui.stage_pill` goes.** The key, `NUDO_TUI_STAGE_PILL`, the row and `App::set_stage_pill` are removed: a task in a stage always shows its stage pill ([0074](0074-automatic-pills-are-square-and-a-task-shows-its-stage-as-one.md)).
3. **A file that still has them loads.** Keys nudo does not know are ignored ([`unknown_keys`](../../crates/nudo-core/src/config.rs) reports them), so `blink` and `stage_pill` under `[tui]` are left for the user to delete.

## Consequences

- The Settings tab has two rows fewer; `nudo config get tui.blink` and `tui.stage_pill` fail as an unknown key.
- Blinking can no longer be turned off as a whole; a theme that sets `blink = false` on its stages does it.

## Alternatives considered

- **Keep the keys and only drop the rows.** They would stay documented and readable by `nudo config` with no way to change them in the TUI, and `tui.blink` would have to give way to the per-stage setting later anyway.
