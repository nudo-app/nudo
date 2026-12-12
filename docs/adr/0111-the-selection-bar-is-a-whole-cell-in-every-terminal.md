# 0111. The selection bar is a whole cell in every terminal

- Status: Accepted; amends [0105](0105-terminal-app-draws-block-glyphs-as-backgrounds.md) §1; amended by [0147](0147-the-detail-table-marks-its-selected-row-with-the-background-only.md) §3 (the detail table has no bar)
- Date: 2026-12-11

## Context

In a focused panel, `bar_against_frame` moves the selection bar to the frame's column as `▐`, half a cell in the accent colour, so there is a half-cell gap between the bar and the grey selection background. In Terminal.app, 0105 already turns `▌ ▐` into a whole cell with an accent background: the bar is thicker and sits flush against the selection, and it looks better than the half-cell bar.

## Decision

1. A pass over the finished frame, `solid_bars` in `view/terminal_app.rs`, runs in every terminal on its way to the terminal (`to_terminal`, before `flatten` or `dot_underlines`):
   - `▌ ▐` become a space with the accent as background (a reversed space when the colour is the terminal's own foreground);
   - `▗ ▝`, the quarter cells that the half rows of comfortable density put in the first column, lose their glyph, so the band starts after the bar.
2. `flatten` (Terminal.app only) stops touching those four glyphs. The buffer keeps them, so `bar_against_frame`, the snapshots and the assertions of the panels do not change.
3. It covers the list, the sidebar, the detail's subtasks, the popups and the detail table, focused or not, in compact and comfortable density.

## Consequences

- The bar is the same in every terminal: thicker and without a gap against the selection background.
- A `▌ ▐ ▗ ▝` in the user's own text is also painted or emptied in every terminal, as already happened in Terminal.app.
- Out of scope: the `▏` of comments, `▄ ▀` outside Terminal.app and the scrollbar thumb.
