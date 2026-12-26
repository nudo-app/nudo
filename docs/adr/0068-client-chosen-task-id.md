# 0068. The client may choose the id of a new task

- Status: Accepted; amends [0001](0001-central-server-with-offline-outbox.md); amended by [0177](0177-the-cli-and-the-tui-retry-for-a-few-seconds-what-did-not-reach-nudod.md) and by [a list is a project without paths](2026-12-26-a-list-is-a-project-without-paths.md)
- Date: 2026-11-28

## Context

[0001](0001-central-server-with-offline-outbox.md) promises an offline outbox. A queued `POST /tasks` that is sent twice (a lost response, a retry after a restart) creates two tasks, because the server generates the id. The outbox also has to chain actions on a task the server does not have yet (complete it, comment on it), which needs the id before the response. [0039](0039-remote-links-registration-idempotence-and-wrapping.md) point 2 already set the precedent of an idempotent write by id.

## Decision

`NewTask` has an optional `id`. The client generates a UUIDv7.

- No `id`: as before, 201 and `task_created`.
- A new v7 `id`: the task is created with it, 201 and `task_created`.
- An `id` that is not v7, or the nil UUID: 400 `invalid` with reason `invalid_id`. A text that is not a UUID fails in the extractor as a plain 400 `invalid`.
- An `id` that already exists, alive or in the trash: 200 with the task as it is. The server does not compare content, does not validate and sends no event; the lookup is the first step. A client sees `deleted_at` and decides.
- An `id` already purged (ADR 0025): the task is created again.

`API_VERSION` goes to 3 and `API_VERSION_CLIENT_IDS` is 3 ([0051](0051-nudod-publishes-an-api-version.md)): an older server ignores the `id` silently, so a client that retries requires level 3. The CLI and the TUI send no id: they do not retry a POST already sent. There are no migrations.

It amends 0001: the outbox can retry task creation without duplicates.

## Consequences

- Repeating a request with a different body returns the original task; the second body is lost silently.
- A deleted task with the same id is not resurrected by a repeat; `restore` is the way.
- Idempotency of comments and dependencies is left to a separate change.

## Alternatives considered

- **409 for an id in the trash.** The outbox would need a second path to tell "already done" from "conflict"; 200 with `deleted_at` is enough.
- **An `Idempotency-Key` header.** A second identifier for the same thing, and the outbox needs the task id anyway to chain actions.
- **Compare content on a repeat.** More code for a case the UUID already rules out.
