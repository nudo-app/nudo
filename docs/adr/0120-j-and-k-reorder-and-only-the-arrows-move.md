# 0120. j and k reorder, and only the arrows move

- Status: Accepted; amends [0019](0019-manual-order-with-server-computed-positions.md), [0036](0036-tui-wheel-scrolls-and-click-selects.md) and [0117](0117-each-stage-is-ordered-by-entry.md) §4
- Date: 2026-12-11

## Context

`↑`/`↓` and `j`/`k` both moved the selection, in the list, the open task, the sidebar, the help and the dashboard's Settings and Factory tabs, where `h`/`l` also changed a setting. Moving a task or a stage took the shifted `J`/`K` (0019, 0117 §4). The arrows already do all the moving, so the letters only duplicated them, while the move that is not duplicated needed shift.

## Decision

1. **`j`/`k` move the selected task down and up** in its section, or the highlighted subtask under its parent, where `J`/`K` did (0019), and are refused where those were (0117 §4). On the dashboard's Factory tab they move the selected stage.
2. **`J`/`K` do nothing.**
3. **Only the arrows move the selection**, in the list, the open task, the sidebar, the help and the dashboard's Settings and Factory tabs. In Settings `h`/`l` no longer change a setting: `←`/`→`, `space` and `enter` do. So `j`/`k` mean the same everywhere. The pickers keep typing them, and the colour picker keeps `hjkl`, where nothing reorders.
4. After the wheel scrolls the list, the first arrow, not `j`/`k`, brings it back to the selection (0036).

## Consequences

- Reordering takes no shift.
- Someone used to moving with `j`/`k` moves the task instead, and the opposite key puts it back.
