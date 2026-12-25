# Tasks nest without a depth limit

- Status: Accepted
- Date: 2026-12-24

## Context

The schema has always let a task have a parent at any depth, but the server allowed one level of subtasks: a subtask could not take subtasks, and a task with subtasks could not become one. Deleting, restoring, moving to another project and carrying labels reached only the direct subtasks. Work often breaks down further than one level.

Screens are narrow, so how many levels are drawn is a different question from how many are stored.

## Decision

1. **The server has no depth limit.** A task's parent is alive, in the same project, and neither the task itself nor anything under it (`under_own_subtask`). There is no configured maximum.
2. **What a task does to its subtasks it does to its whole subtree:** deleting, moving to another project and carrying labels. Restoring brings back what the same delete removed, at any depth. A subtask still does not change project on its own, and completing or reopening a task leaves its subtasks alone. The walks are recursive queries with `UNION`, so they end even on data with a cycle.
3. **Three levels on screen is a decision of each client, not of the server.** The TUI shows three levels at a time, says how many open tasks are hidden below, and lets the user go down into any of them.
4. **`TaskFilter.descendants`** asks for the whole subtree of `parent_id`, in lists and counts.
5. **`API_VERSION` is 24.** No new client requires it: it makes an older `nudo` show its version notice.

## Consequences

- The `subtask_too_deep` and `parent_has_subtasks` errors are no longer sent. Clients keep their texts for older servers.
- An older `nudo` hides the third level and below, and counts too few when it deletes. A new one against an older server works with two levels and shows the server's error on a third.
- The mobile app, until it is brought up to date with the TUI, neither shows nor reaches the third level, though its counters include those tasks; deleting a task there takes the whole subtree without saying how many tasks that is. This is accepted until then.
- Going back to an older `nudod` with deeper data: deleting and moving would reach only the direct subtasks.

## Alternatives considered

- **A limit of three levels**, the number the screens show. It ties stored data to the width of a screen.
- **A configurable limit.** One more setting that every client has to learn and handle, for no protection the walks need.
