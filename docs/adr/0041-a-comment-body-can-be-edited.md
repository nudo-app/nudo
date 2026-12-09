# 0041. A comment body can be edited

- Status: Accepted; amends decision 2 of [0030](0030-task-comments.md); amended by [0103](0103-a-question-holds-its-task-in-needs-input.md) (`kind` and `options` are not editable)
- Date: 2026-11-15

## Context

Comments ([0030](0030-task-comments.md)) can be added and deleted, but not changed: to fix a typo, a person has to delete the comment and write it again, losing its place and time. Nothing in the store, the server or `client.rs` changes the body of a comment. Issue #564 asks the TUI to edit the highlighted comment with `e`, and that needs a route to call.

## Decision

1. **`PATCH /comments/{comment}`** takes `{"body_md": "..."}` (`nudo_core::api::EditComment`, with `#[serde(default)]`) and answers `200` with the updated `Comment`. The comment is named by its full ID or a fragment, with the errors of `GET` and `DELETE` (`not_found`, `ambiguous`, `invalid`).
2. **The body follows the rules of a new comment:** not blank (`invalid`), at most `MAX_COMMENT_CHARS`, and no control character but line breaks and tabs (`control_character`). Comments of deleted tasks are not found.
3. **Only the body changes.** `id`, `author` and `created_at` stay, and so does the task's `updated_at`, as for adding or deleting a comment (0030, point 6). Editing the author stays out of scope (0040).
4. **The server announces the task as `task_updated`**; there is no new event.
5. **No migration and no "edited" mark.** There is no `edited_at` column; showing one would be separate work.
6. **No undo**, as for adding or deleting a comment.
7. **CLI parity for agents:** `nudo comment edit <comment> -- <text...>` (`--json` returns the comment), through `Client::edit_comment`.

## Consequences

- Clients that do not know the route get `405` from an older `nudod`, like any route that does not exist yet.
- The TUI can edit the highlighted comment; that is a later change.

## Alternatives considered

- **`PUT` with the whole comment.** Only the body is editable, so a `PATCH` with the body says what it does.
- **Delete and add again.** It loses the comment's ID, author and time, and announces two changes.
