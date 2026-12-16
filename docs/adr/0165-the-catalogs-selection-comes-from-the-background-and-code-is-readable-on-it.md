# 0165. The catalog's selection comes from the background and code is readable on it

- Status: Accepted; amends [0132](0132-the-embedded-themes-include-a-catalog-of-twenty.md) §5 and §6, and [0129](0129-a-surface-amount-can-differ-with-the-mode.md); amended by [0176](0176-a-popup-s-selection-comes-from-the-popup-and-the-surfaces-are-stronger-in-dark-mode.md)
- Date: 2026-12-15

## Context

The selected row's background was too strong, for example in `tokyonight-storm`. Two things caused it. The default theme moves the selection 0.14 of the way from the terminal's background (raised from 0.06 because it could not be seen), and a catalog theme with `tui.background = "theme"` gets that same 0.14 on the theme's background. The catalog's `fallback` for the selection was the sheet's `selection-background`, a colour drawn for an editor's selected text, which is stronger and tinted differently from the other surfaces ([0132](0132-the-embedded-themes-include-a-catalog-of-twenty.md) §5).

## Decision

1. **The selection's amount is `{ dark = 0.10, light = 0.14 }`.** Dark mode, where a lighter shade stands out more, goes down; light mode stays as it was. Its dark fixed colours become `#34363c` (the assumed dark background moved 0.10) and 237 in 256 colours.
2. **`pill_done` is `{ dark = 0.06, light = 0.08 }`**, so the 0.04 gap between neighbouring surfaces of a row still holds: done pill, selection, highlight (0.20), faint pill, quiet pill.
3. **The catalog derives the selection from the theme's background**, like every other surface: the background moved by the default theme's amount for the mode. The sheets keep `selection-background` as upstream wrote them, but the generator no longer reads it.
4. **Inline code is readable on the selection.** The generator holds `markdown.code` to Lc 30 (the floor of `dim`) on the derived selection as well as to 45 on the background, by the least mix with white or black that reaches it, so it keeps its hue. Only `tokyonight-day` and `catppuccin-latte` change, by 2 to 3 %. The test holds all twenty themes to it.

## Consequences

- The selection is more discreet on dark themes, and a catalog theme's selection no longer depends on a colour its source drew for another purpose.
- Dark selection and popup (0.06) stay 0.04 apart; in light mode the 0.02 gap to the popup is as before.
- A change to a surface's amount regenerates the catalog (`UPDATE_THEMES=1`).

## Alternatives considered

- **Keep the sheet's selection and only lower the default's amount:** the catalog's themes would not change, which is the case that prompted this.
- **A lower contrast threshold for light themes:** arbitrary; a small tweak of two colours is simpler.
- **Check only the dark themes:** leaves the two failing light themes uncovered.
