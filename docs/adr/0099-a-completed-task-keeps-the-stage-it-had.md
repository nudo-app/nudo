# 0099. A completed task keeps the stage it had

- Status: Accepted; amends [0072](0072-a-task-has-a-stage.md) and [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md); amended by [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md) and [0131](0131-the-factory-views-completed-section-follows-c.md)
- Date: 2026-12-09

## Context

Completing a task clears its stage ([0072](0072-a-task-has-a-stage.md), point 4), so once it is done nothing says whether it was finished by the factory or by hand. The factory view of [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) could not show what the factory just finished, and the day's work vanished from it the moment a task was completed.

## Decision

1. **A new field, `completed_from`.** A task has `completed_from`, the stage it had when it was completed, or none. `stage` is still cleared on completion; this amends point 4 of 0072 only in that the stage is kept here.
2. **Where it is written.** In the same write that completes the task, in the five places that change a completion: `complete_task`, `complete_task_at` and a completion that comes from a forge write it; `uncomplete_task` and a reopening that comes from a forge clear it. Completing a task that is already completed, or changing its completion time, keeps the value.
3. **Finished in the factory** means `completed_from` is `wip`, `on-review` or `ci`. `needs-input`, `open`, `refinement` and `ready` are not: the task was waiting for the user or not yet started. `Stage::finished_in_factory` is the single place of the rule.
4. **The factory view's completed section.** This amends points 3 and 6 of 0097: the view also shows a "Completed" section with the tasks finished in the factory today and yesterday (the client's days), the window the list already loads. The tasks without a stage that are not in it still do not show.
5. **API level 8.** The field is on the wire with `#[serde(default)]`; a task from an older server has none. It is not in `NewTask` nor `TaskPatch`: only completing writes it.
6. **No backfill.** Tasks completed before this one have no `completed_from`, and nothing guesses it: only `nudod` writes to the database.

## Consequences

- A completed task carries one more field in every listing.
- The TUI's section comes in a later change; this one is the data.
- Tasks completed before the migration never show in the section.

## Alternatives considered

- **A filter on the server (`from_factory`).** It needs its own request and load; the window the TUI loads already holds the tasks of today and yesterday.
- **Keeping `stage` on completed tasks.** It breaks the invariant that a completed task has no stage, which every reader of 0072 relies on.
