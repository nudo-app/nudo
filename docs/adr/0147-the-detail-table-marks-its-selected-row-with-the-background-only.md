# 0147. The detail table marks its selected row with the background only

- Status: Accepted; amends [0111](0111-the-selection-bar-is-a-whole-cell-in-every-terminal.md) §3
- Date: 2026-12-12

## Context

The selected row of the detail table (a dependency in "waits on", say) had an accent `▌` in the column after the separator, on every line of the row. `solid_bars` ([0111](0111-the-selection-bar-is-a-whole-cell-in-every-terminal.md)) paints it as a whole accent cell, so it read as a thick bar. The selection background, with its bold, already marks the selection in every theme, `mono` included.

## Decision

1. The detail table does not draw the selection bar: the value cell of a selected row keeps a blank first column, and the selection background and bold cover the whole cell.
2. In the unframed table (narrower than the frame's minimum) the lines of a selected row get the same background padded to the full width, with no bar (`selected_line_without_bar`). This also removes the bar that showed only on the lines starting with a space.
3. The list, the draft, the sidebar, the popups and the detail's subtasks keep their bar: they are list rows, and 0111 still applies to them.
4. A thin `▏` instead was rejected: it would sit beside the separator's `│` and read as a double border, and [0077](0077-a-highlighted-comment-has-a-faint-background.md) already removed it from comments because it was easy to miss.

## Consequences

- The selection of the table is the background and bold only, like the rest of the detail's fields.
- Snapshots do not change: none has a selected table row.
