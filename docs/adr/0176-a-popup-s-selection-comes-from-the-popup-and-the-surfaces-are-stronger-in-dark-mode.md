# 0176. A popup's selection comes from the popup, and the surfaces are stronger in dark mode

- Status: Accepted; amends [0165](0165-the-catalogs-selection-comes-from-the-background-and-code-is-readable-on-it.md), and the dark amounts of [0129](0129-a-surface-amount-can-differ-with-the-mode.md) §2 and [0086](0086-popups-and-the-search-take-the-mouse.md) §5
- Date: 2026-12-16

## Context

Every surface is measured from the terminal's background: the popup 0.06 of the way toward white (dark) or 0.12 toward black (light), the selected row 0.10 or 0.14. The selected row of a list in a popup (move, dependency, stage on delete, theme, labels) took the list's selection, so inside the popup it stood only 0.04 off it in dark mode and 0.02 in light mode, which ADR 0165 had accepted. It could hardly be seen. On a terminal that says its background is black while showing an image or the desktop behind it (Warp), the popup was an almost black slab (`#0f0f0f`) and the list's selection (`#1a1a1a`) as dark as the picture around it.

## Decision

1. **The selected row of a list in a popup is the popup's colour moved by the selection's `amount`**, toward white on a dark background or black on a light one, so it stands out from the popup as the list's selection does from the background. A popup whose colour has no RGB, or one where the 256 colours have nothing that near, takes the list's selection. It carries the selection bar in the popup's first column, which its padding kept blank, as the list's rows do.
2. **In dark mode the popup moves 0.12 off the background (was 0.06) and the selection 0.16 (was 0.10).** The light mode keeps its values. The highlight (0.20) stays further than the selection, and the surfaces of a row keep 0.04 apart.
3. **The fixed colours follow**: `default`'s dark `fallback` of the popup and the selection are the same shares off the background it guesses (`#1f2026`), and the catalog is generated again from them.
4. No new key in the theme format.

## Discarded

- **A `surfaces.popup_selection` key.** It widens the format and needs values in 22 themes and their fixed colours.
- **Only a stronger selection inside popups.** The popup itself was too dark for its band and its text on a black background.

## Consequences

- The footer's band, the help and the confirmations, which share the popup's surface, are lighter in dark mode, in the 20 catalog themes too.
- On a background nudo is told wrong (an image behind a terminal that says black), no colour can be sure to stand out; the bar marks the row anyway.
