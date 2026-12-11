# 0019. Manual order with positions computed by the server

- Status: Accepted; amended by [0120](0120-j-and-k-reorder-and-only-the-arrows-move.md)
- Date: 2026-11-01

## Context

Tasks need a manual order. The first plan's data model already had a `position` column: "manual order by dragging (fractional indexing to avoid renumbering)" (commit `894be5a`, translated from Spanish).

## Decision

`position`: manual order (fractional indexing to avoid renumbering). `POST /tasks/{id}/reorder` receives the neighbor (`after` or `before`, a sibling with the same project and parent) and the server computes the position: the midpoint between the two neighbors, or one past the end. If the gap runs out (`f64`), it renumbers the siblings in the same transaction.

In the TUI, `J`/`K` move one place, only where the order comes from `position`: project view, outside Overdue and Upcoming (which go by date); subtasks, in any view. The No date section shows `position` reversed, so the newest task comes first. The task moves on screen at once, and the new place is saved as a single write once the keys have stopped for a moment (or before a key that writes or quits); if that write fails, the task goes back to where it was.

Note (2026-11-09, moved from PLAN.md): the reorder route and `J`/`K` came on 2026-11-01 (#220). The reversed No date section was added on 2026-11-02 (#310), and saving once the keys stop on 2026-11-03 (#325).

## Consequences

Not recorded at the time.

## Alternatives considered

Not recorded at the time.
