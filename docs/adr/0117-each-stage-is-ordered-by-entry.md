# 0117. Each stage of the factory view is ordered by entry

- Status: Accepted; amends [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md); amended by [0120](0120-j-and-k-reorder-and-only-the-arrows-move.md)
- Date: 2026-12-11

## Context

[0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) leaves the tasks of each stage section in the server's order (`position`, the one of `nudo reorder`). The task that matters most in a stage is the one that just got there, and nothing records when that was: `updated_at` changes with any edit, and a question moves a task to `needs-input` as one change among others.

## Decision

1. **A mark.** Migration `V20__stage_entered_at.sql`: `tasks.stage_entered_at`, a nullable timestamp. It changes if and only if `stage` changes, and is null if and only if `stage` is. The store writes it with the stage in every path that does: create, patch (a move to another project that drops the stage included), the subtasks of a move, complete (`NULL`, as the stage is cleared; ADR 0099 keeps `completed_from`), a question that moves the task to `needs-input`, and `set_stages` with moves. Writing the stage it already has leaves it alone. Reopening by the sync, deleting, restoring and `reorder` do not touch the stage, so they do not touch the mark.
2. **The migration** fills it with `updated_at`, copied as stored, where there is a stage (deleted tasks included): there is no history of stage changes, and the last update is the best approximation.
3. **The order.** In the factory view, each stage section lists its tasks by `stage_entered_at`, most recent first. A task without mark (a server that does not send it) goes last, and ties keep the `position` order. Subtasks are unchanged.
4. **`J` and `K`** are refused in the stage sections: the order is not the user's to set there. The project view keeps `nudo reorder` and them.
5. **API level 16.** `Task.stage_entered_at` with `#[serde(default)]`; the Dart types and the `--json` golden carry it.

## Consequences

- Moving a task to a stage puts it first in that section; editing its title, notes or labels does not move it.
- A task that goes back to a stage it left comes first again: the mark is the last entry, not the first.
- The field is not shown in the text output or the detail; backups copy it with the table.

## Alternatives considered

- **`updated_at`.** Discarded: any edit would reorder the section.
- **A history table of stage changes.** Discarded: only the last entry is needed.
- **A SQL trigger.** Discarded: the store already writes the stage in a few places, and a trigger would hide the rule.
