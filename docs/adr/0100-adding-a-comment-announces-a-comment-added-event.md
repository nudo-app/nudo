# 0100. Adding a comment announces a `comment_added` event

- Status: Accepted; amends [0030](0030-task-comments.md) and [0026](0026-full-reloads-with-sse-notices.md); qualified by [2026-12-19-the-events-stream-resumes-from-a-log-in-the-store](2026-12-19-the-events-stream-resumes-from-a-log-in-the-store.md)
- Date: 2026-12-09

## Context

[0030](0030-task-comments.md) decided "two routes and no new event": a comment travels inside its task, so adding one announces the task as `task_updated` and clients reload. That is enough to refresh a screen, but a client that wants to follow new comments (a `nudo watch` command, #1017) cannot tell from `task_updated` which comment is new nor who wrote it, and would have to diff the task against what it had.

## Decision

1. **A new event, `comment_added`.** `Event::CommentAdded { comment, project_id, parent_id }`. It carries the comment, with its author (`comment.author`) and its task (`comment.task_id`), but not the whole task: the `task_updated` of the same write has it.
2. **Adding a comment announces two events, in this order:** `task_updated`, then `comment_added`, both with the session of the request ([0026](0026-full-reloads-with-sse-notices.md)), under the store lock like every event. A client that ignores the new one loses nothing.
3. **Editing and deleting a comment still announce only `task_updated`.**
4. **API level 9** (`API_VERSION_COMMENT_EVENTS`): a client that follows comments requires it.
5. **The TUI and the app ignore `comment_added`.** The `task_updated` before it already made them reload. Old clients read the unknown type as "something changed", which costs one extra reload that the debounce absorbs.

## Consequences

- A write route may now announce more than one event; the route tests check the list of events of each route.
- The Dart types are regenerated with the new variant.

## Alternatives considered

- **Putting the new comment in `task_updated`.** It would change an event every client reads, for something only some clients need.
- **Sending the whole task in `comment_added`.** The task already travels in `task_updated`, so it would be sent twice.
