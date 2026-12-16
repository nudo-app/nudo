# 0129. A surface's amount can differ with the mode

- Status: Accepted; amends [0045](0045-the-tui-colours-come-from-an-embedded-theme.md); amended by [0165](0165-the-catalogs-selection-comes-from-the-background-and-code-is-readable-on-it.md) and [0176](0176-a-popup-s-selection-comes-from-the-popup-and-the-surfaces-are-stronger-in-dark-mode.md)
- Date: 2026-12-11

## Context

[0045](0045-the-tui-colours-come-from-an-embedded-theme.md) gives each surface one `amount`, how far it moves from the terminal's background toward white on a dark terminal or black on a light one. The same 0.06 that sets the popups apart on a dark terminal is barely visible on a light one, where what the popup covers is also faded toward that same light background.

## Decision

1. **`amount` takes the form of the other values**: one number for both modes, or `{ dark = x, light = y }`. A theme that gives one number reads as before.
2. **The default theme's popup surface** is 0.06 dark and 0.12 light, with its light fallbacks moved to match (`#dcdcdc`, 253). The footer's band shares it.

## Consequences

- A user theme can tune each surface per mode, as it already could its colours.
- The light fallback is still 0.12 off the background the theme guesses for a light terminal (250), so what a popup covers fades toward the same colour.

## Alternatives considered

- A separate `amount_light` key: a second way of saying what `{ dark, light }` already says everywhere else.
- Raising the amount for both modes: the dark popups were fine as they were.
