# The events stream resumes from a log in the store

- Status: Accepted; amends [0101](0101-nudo-follows-events-through-a-shared-reader.md) and qualifies [0100](0100-adding-a-comment-announces-a-comment-added-event.md); amended by [2026-12-26-a-resuming-client-is-told-that-its-projects-changed](2026-12-26-a-resuming-client-is-told-that-its-projects-changed.md)
- Date: 2026-12-19

## Context

`/events` is a live stream and nothing more: a client that loses it (a reconnect, or the renewal that `nudo` does every 10 minutes, [0101](0101-nudo-follows-events-through-a-shared-reader.md)) misses what happened in the gap, and the only remedy is `resync`, a full reload. `nudo watch` prints nothing for that gap at each renewal, so an agent that waits for a comment can lose it silently.

The user asked for the memory used by events to stay bounded, with a service that hosts many users in mind (several instances of `nudod`, possibly replicas). That rules out a ring of events per instance or per user in RAM, which grows with the number of tenants and belongs to one process. The only shared and durable place `nudod` has is the SQLite database, which is also where a write already happens in a transaction.

## Decision

Every event that a write announces is stored in the table `events` of the database, in the same transaction as the write, and gets a cursor.

- **The table** (`V2__events.sql`) holds one row per event, by reference: `seq` (`AUTOINCREMENT`, never reused), `tag` (a random number per row), `at` (unix milliseconds, used only to prune), `kind` (`task`, `comment`, `project` or `labels`), `project_id`, and `task_id`, `comment_id`, `parent_id` and `created` when they apply. It stores no JSON and no content; about 100 bytes a row.
- **The cursor** is `<seq>.<tag>`. A cursor is valid if the log has a row with that `seq` and that `tag`. The `tag` is what tells a database restored from a backup apart: its `seq`s are given to other events, but their tags differ. The cursor lives in the database, so it survives a restart of `nudod` and does not depend on the process.
- **Retention** is 10,000 rows and 7 days (`EVENT_LOG_MAX_ROWS` and `EVENT_LOG_MAX_AGE` in `nudo-core`, not configurable). The log is pruned in the transaction of the write whose `seq`s cross a multiple of 100. The server clock is used only for this, never for "today".
- **The wire contract.** The cursor travels in the SSE `id:` of each event and in `EventEnvelope.cursor`, an optional field with the same value. A client resumes by sending the last cursor it saw as `Last-Event-ID` when it reconnects. A server that resumes says so with the response header `Nudo-Events-Resumable: 1`; without it the client falls back to `resync`, as against a server that predates the log. A cursor that is not in the log (pruned, from a restored database, or not a cursor) is answered with `resync`. Without `Last-Event-ID` the stream works as before. `resync` carries no cursor. The response also has `Nudo-Events-Cursor: <seq>.<tag>`, the newest event of the log when the stream opened (read under the same lock as the subscription), and no such header when the log is empty. A client that has no cursor yet adopts it, so that a stream that sees no event can still be resumed at its renewal, and it replaces its cursor with it after a `resync`, so that a cursor the server did not have is not sent again. A client that resumed from a cursor keeps it, since the replay has not been delivered yet.
- **Atomicity.** `write_announced` runs the write, the announcement and `Store::log_events` in one `Store::immediate`, and sends the events once it has committed, still under the store lock, so they go out in commit order, each with its cursor. A write that fails logs nothing and sends nothing.
- **The replay** is compacted: after a cursor, the server sends the entities that changed, each once, rebuilt from their current state, in pages that it writes as the client consumes them. The events a replay sends (`task_created` for a task created in the gap, `task_deleted` for one that no longer exists, `task_updated` otherwise, `comment_added` for a comment that still exists, `project_updated` or `project_deleted`, `labels_changed`) are a summary, with these consequences: it does not keep the order that [0100](0100-adding-a-comment-announces-a-comment-added-event.md) gives (`task_updated`, then `comment_added`) across different entities; it carries no `session_id`, because a group of events can mix sessions; and, as it uses the current state, it may anticipate a write that also arrives live. Events are idempotent, so a client applies them again without harm.

## Consequences

- RAM holds nothing per tenant: one page per connection plus the shared broadcast. The log is bounded by rows and by age.
- This record is built in steps. Built: the table, the cursor, the logging inside the transaction of each write, `EventEnvelope.cursor` and the SSE `id:`, and the replay with `Last-Event-ID` with the `Nudo-Events-Resumable` header. Also built: the `Nudo-Events-Cursor` header, and the client that sends the cursor on every reconnection and renewal and adopts that header, which also fixes `nudo watch` at the renewal of the stream (`nudo watch --since` starts from a given cursor).
- **A subscriber that falls behind** (the broadcast channel keeps 256 events) is caught up from the log, from the newest event its stream sent or covered, instead of getting `resync`; it gets `resync` only if that event was pruned, and a replay that the log is pruned under (more than 10,000 writes while a slow client reads it) also ends in `resync`. A stream opened without `Last-Event-ID` counts as covered from the newest event of the log at that moment. A stream that is resumed from an invalid cursor sends `resync` and then goes on from the newest event of the log.
- An event of the log has no content, so a replay can only say that something changed and what it is now. A change that is undone in the gap is announced anyway.
- A backup restored over a database with clients attached makes their cursors invalid: they reload once, which is what they did before.
- Several replicas would need the database and a way to notify them to be shared; that belongs to the hub's own decision, not to this one.

## Alternatives considered

- **A ring of events in memory.** Simple, but it grows with the number of tenants, is lost on a restart and belongs to one process, so a replica could not resume a cursor of another.
- **A `seq` column in each table, with tombstones.** It needs every write path to bump it, `comment_added` and `labels_changed` do not map to one row, and a hard delete needs a tombstone anyway. A path that forgets it loses an event silently.
- **Storing each event as JSON.** It would allow replaying events exactly, but it costs space on every write and freezes a copy of the content; replaying from the current state is smaller and enough for a client that reloads what changed.
- **A process epoch in the cursor.** It would detect a restart but not a restore, and it would make every restart invalidate every cursor; the `tag` per row does neither.
