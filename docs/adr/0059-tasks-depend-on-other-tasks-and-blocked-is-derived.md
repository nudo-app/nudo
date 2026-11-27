# 0059. Tasks depend on other tasks, and "blocked" is derived

- Status: Accepted
- Date: 2026-11-27

## Context

Dependencies between tasks are written today as text in the notes ("do after 4e15cf", "depends on 7e3ab0"), and nothing checks them: a task is never known to be waiting, and an agent that picks tasks cannot tell which ones it can start (#693).

Four things shape the decision. Soft deletion only sets `deleted_at` ([0025](0025-purge-soft-deleted-tasks-after-90-days.md)), so rows that point at a deleted task survive it, as the remote links do ([0038](0038-remote-links-named-by-the-forge.md), point 5). The relations of a task travel inside it, read with one query per listing ([0030](0030-task-comments.md), [0038](0038-remote-links-named-by-the-forge.md)). Clients reload everything on any event ([0026](0026-full-reloads-with-sse-notices.md)). And the labels are free names per project ([0029](0029-per-project-labels-with-rgb-colors.md)), so `blocked` as a label stays what the user means by it.

## Decision

1. **One directed relation: "A depends on B"**, read from B as "B blocks A". No other kinds (relates, duplicates, clones). It is the table `task_dependencies(task_id, depends_on_id, created_at)`, `task_id` being the task that waits. The pair is the primary key (no id of its own: `nudo dep rm A B` names it whole), and an index on `depends_on_id` serves "whom does B block". `CHECK (task_id <> depends_on_id)` backs up the store's rule. Both columns reference `tasks` with `ON DELETE CASCADE`, so purging a task and deleting a project remove the rows.
2. **"Blocked" is computed, not stored.** An open task is blocked while any task it depends on is alive and open. It becomes unblocked by itself when that one is completed, with no state to go stale and no trigger. Completing B writes B only: the event announces the task written, not the ones whose derived state changes, and that is enough because clients reload as a whole (0026). `Task` carries `depends_on` and `blocks`, the live tasks at the other end of each relation as `TaskRef { id, short_id, project_id, title, completed_at }`, and the wire form adds `blocked`, computed on serialization and ignored when reading.
3. **Deleting, restoring, purging and completing.**
   - The rows are not touched when a task is deleted: reads leave out the tasks that are deleted at the other end, so the relation disappears and comes back with `restore_task` without a write. Purging and deleting the project remove them (point 1).
   - Completing does not touch the table, and completing a blocked task is allowed, as completing a task with open subtasks is.
   - Adding or removing a dependency leaves the task's `updated_at` alone, as comments and links do.
4. **The store refuses cycles**, inside the transaction that adds the dependency (there is one writer, so there is no race). A recursive query walks `depends_on_id` from the new dependency and looks for the task; `UNION` removes the repeated rows, so it ends. **The walk includes the rows of deleted tasks**: otherwise A→B→C, deleting B, adding C→A and restoring B would close a cycle.
   - A cycle fails with the new `Error::DependencyCycle { task, depends_on }`, code `dependency_cycle`, 409 as `LinkTaken`.
   - A task that depends on itself fails with `Error::Invalid` (400).
   - A deleted task at either end is `NotFound`.
   - Adding a dependency that exists is a no-op, as linking an item twice is ([0039](0039-remote-links-registration-idempotence-and-wrapping.md)); removing one that does not exist is `NotFound`, as detaching a link is.
5. **A dependency may cross projects**, and moving a task to another project ([0052](0052-m-moves-a-task-under-another-task-or-to-another-project.md)) keeps its dependencies. There are no users yet ([0012](0012-multi-user-within-an-instance.md) is not implemented); when there are, a `TaskRef` has to be filtered by the projects the user can access.
6. **Subtasks have no rule of their own.** A parent may depend on its subtask and the other way round; the cycle check covers the degenerate case.
7. **The server gives no meaning to the label `blocked`.** The filter `unblocked` on `TaskFilter` keeps the open tasks with no open, live dependency, and nothing else; an agent that also wants to skip the label reads it from `labels`.

## Consequences

- A new migration, `V10__task_dependencies.sql`, and a new error variant. The wire gains `Task::depends_on`, `Task::blocks`, `blocked` and `TaskFilter::unblocked`, all with `#[serde(default)]`; the routes and the API version come with the next part ([0051](0051-nudod-publishes-an-api-version.md)).
- A listing reads the dependencies of its tasks with one more query, in both directions at once.
- The undo of the TUI does not cover dependencies.
- Syncing with the dependencies of the issues of a forge is left for later.

## Alternatives considered

- **A stored `blocked` flag.** Completing B would have to rewrite every task that waits for it, and an interrupted write would leave it stale.
- **Jira's link types.** Nobody asked for them, and each one needs rules of its own.
- **A `blocked` label set by the server.** It would take the name away from what the user means by it, and the label is per project while a dependency may cross projects.
- **Deleting the rows when a task is deleted.** Restoring it would not bring its relations back, unlike its links and its labels.
- **Refusing to complete a blocked task.** It stops the user from recording what already happened.
