# 0030. Comments travel inside their task and are deleted for good

- Status: Accepted, amended by [0031](0031-look-up-one-comment.md), [0040](0040-a-comment-carries-the-name-of-whoever-writes-it.md), [0041](0041-a-comment-body-can-be-edited.md) and [0077](0077-a-highlighted-comment-has-a-faint-background.md) (the TUI showed them newest first), [0096](0096-the-detail-shows-the-comments-oldest-first.md) (oldest first again) and [0100](0100-adding-a-comment-announces-a-comment-added-event.md) (adding one also announces `comment_added`) and [0103](0103-a-question-holds-its-task-in-needs-input.md) (comments can be questions and replies)
- Date: 2026-11-13

## Context

Tasks need comments (#513): a list of short notes under a task, apart from its notes, to jot down ideas that don't belong in the notes yet. Agents can use them too, for example to open a discussion on a task before starting work on it. Once several users share an instance ([0012](0012-multi-user-within-an-instance.md)), each will comment as themselves and the task's author will be notified; that is later work.

The TUI reloads its data in full when the server announces a change, and keeps no per-task cache ([0026](0026-full-reloads-with-sse-notices.md)).

## Decision

1. **Comments are embedded in `Task`.** `Task.comments` holds the task's comments, oldest first, and is always sent (`[]` when it has none). Every read of tasks (listing, one task, a fragment, search hits) fills it with one more query, as labels are filled ([0029](0029-per-project-labels-with-rgb-colors.md)). Agents get them in `nudo show --json` and `nudo ls --json` for free.
2. **Two routes and no new event.** `POST /tasks/{task}/comments` with `{"body_md": "…"}` answers `201` with the new `Comment`. `DELETE /comments/{comment}` answers `204`. Both announce the task, with its comments, as `task_updated`. There is no route to list comments: `GET /tasks/{task}` brings them.
3. **Comment ids are `UUIDv7`s** (`CommentId`, a type of its own). Clients show the last 6 characters, and `DELETE /comments/{comment}` takes the full id or a fragment, as task references do (`not_found`, `ambiguous`).
4. **Deleting a comment is permanent.** There is no soft delete and no undo; clients ask before deleting. Comments go with their task through `ON DELETE CASCADE`, which covers the purge ([0025](0025-purge-soft-deleted-tasks-after-90-days.md)) and project deletion. The comments of a soft-deleted task stay, hidden with it, and come back if it is restored.
5. **The body follows the notes' text rule** ([0028](0028-control-characters-refused-in-text-and-escaped-on-output.md)): line breaks and tabs are allowed, other control characters are refused with `control_character`. A body that is empty or only whitespace is `invalid`. There is no length limit, as for notes.
6. **Adding or deleting a comment leaves the task's `updated_at` alone.** A comment is not an edit of the task.
7. **No author yet.** Table `comments(id, task_id, body_md, created_at)` (`V4__comments.sql`). The multi-user migration of [0012](0012-multi-user-within-an-instance.md) adds `created_by` to `comments`, as it does to `tasks`.
8. **Comments are not searched** for now. Adding them to the full-text index is later work.

## Consequences

- Every task on the wire and in `--json` has a `comments` array. A task from an older server has none and deserializes with `[]` (`#[serde(default)]`); older clients ignore the field.
- Reading tasks costs one more query per listing, never one per task (a store test counts 3 statements for 1,000 tasks: tasks, labels, comments).
- List payloads grow with comment-heavy tasks. If that ever matters, listings can send a count instead and `GET /tasks/{task}` the comments.
- The TUI shows comments after the notes, in the same scrolling text, so selection and copy keep working.

## Alternatives considered

- **A separate `GET /tasks/{task}/comments`, fetched when a task opens.** Smaller listings, but the TUI would need a per-task cache with its own staleness and events, which [0026](0026-full-reloads-with-sse-notices.md) rules out.
- **Soft-deleted comments with undo**, like tasks. More code and a purge for little gain: a comment is short and cheap to write again.
- **Notes and comments in two tabs in the TUI's detail.** It adds a mode and a key to learn, and breaks the one-text selection; comments go at the bottom instead.
