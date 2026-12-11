# 0073. The theme says which stages blink

- Status: Accepted; amends [0072](0072-a-task-has-a-stage.md); amended by [0081](0081-the-open-stage-hands-a-task-to-agents.md); amended by [0082](0082-the-grooming-stage-is-called-refinement.md); amended by [0106](0106-blink-and-the-stage-pill-are-not-settings.md); superseded by [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md)
- Date: 2026-12-03

## Context

[0072](0072-a-task-has-a-stage.md) fixed in code how each stage blinks: `wip` and `on-review` swapped `○` and `◉`, `grooming` and `ci` pulsed between `○` and blank. Seen in use, the off phase of a pulse makes the mark disappear, and which stages blink is a matter of taste that colours already leave to the theme.

## Decision

1. **Blinking is a property of the theme.** Each entry of `[stages]` may say `blink = true` beside its style, outside `dark` and `light` because it does not change with the mode: `wip = { dark = { fg = 75 }, light = { fg = 26 }, blink = true }`. A `blink` inside `dark` or `light` is an error, like any unknown key of a style, and so is one that is not a boolean.
2. **It is inherited apart from the colour.** A theme that `extends` another and only changes a stage's colour keeps the parent's `blink`; one that only sets `blink` keeps the colour; `blink = false` turns it off. If nobody says, it is `false`.
3. **`Stage::blink` and `Blink` leave `nudo-core`.** Which stages blink is presentation, not model; the TUI asks `Theme::stage_blinks`. Point 2 of 0072 no longer says how a stage animates.
4. **One shape.** A blinking mark alternates between `○` and `●`, in the stage colour in both phases; the completed task keeps its green `◉`. The shape and the rhythm are not configurable.
5. **`tui.blink` stays the global switch.** With `false`, nothing blinks, whatever the theme says. It replaces point 7 of 0072 on that: blinking is no longer "fixed per stage in code".
6. **Colours.** In the default theme `needs-input` is a loud red (196 dark, 160 light), `grooming` and `on-review` are yellow (226 dark, 136 light), and `wip`, `on-review` and `ci` blink; `grooming` and `needs-input` do not. `mono` inherits `blink` from the default theme.
7. **The open task's mark in the detail is the list's**: the same stage colour, blinking and `◉` when completed.

## Consequences

- A theme file that already sets stages keeps working; its stages stop blinking unless it extends the default theme or sets `blink`.
- The skill's copy of the default theme carries the new key.

## Alternatives considered

- **Keep blinking per stage in code.** It would leave the choice out of reach of whoever writes a theme.
- **`blink` inside `dark` and `light`.** It never changes with the mode, so it would be written twice.
