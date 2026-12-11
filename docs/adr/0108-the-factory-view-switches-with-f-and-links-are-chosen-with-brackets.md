# 0108. The factory view switches with `f`, and links are chosen with `]` and `[`

- Status: Accepted; amends [0033](0033-tui-opens-web-links-on-a-plain-click.md), [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) and [0098](0098-the-list-s-buttons-and-the-stage-marks-are-quieter.md)
- Date: 2026-12-11

## Context

[0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) gave the factory view `v`, since `f` and `F` already chose the next and previous link of the open task ([0033](0033-tui-opens-web-links-on-a-plain-click.md)). The factory view is used more than link stepping, and `f` is the key its name suggests; the list's buttons show their keys ([0098](0098-the-list-s-buttons-and-the-stage-marks-are-quieter.md)), so the mismatch is on screen.

## Decision

1. **`f` switches the factory view**, as `v` did; the list's button shows `[f]`. `v` is free.
2. **`]` and `[` choose the next and the previous link** of the open task, as `f` and `F` did, from the detail and from the list. `enter` still follows the chosen one.

## Consequences

- Where 0033, [0038](0038-remote-links-named-by-the-forge.md) and [0080](0080-local-paths-that-exist-are-file-links.md) say `f`/`F`, read `]`/`[`; where 0097 and 0098 say `v`, read `f`.
- `n`/`N` were not an option: they are the quick notes and the notes in `$EDITOR`.

## Alternatives considered

- **`F` for the factory view, `f` alone for links.** It drops the way back through the links from the keyboard.
