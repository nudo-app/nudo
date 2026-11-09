# 0025. nudod purges soft-deleted tasks after 90 days

- Status: Accepted
- Date: 2026-11-08

## Context

Deleted tasks used to stay in the database forever.

## Decision

`nudod` removes, once at startup and then every 24 hours on its own timer, the tasks whose `deleted_at` is older than `--purge-after` / `NUDO_PURGE_AFTER` days (90 by default, `0` disables it), and logs how many. A parent and its subtasks go in the same statement, and a deleted task that still has a subtask not being purged is kept, so `parent_id` never dangles. The `tasks_fts` trigger cleans the search index. Projects are not affected: their delete is already permanent. No `/events` event is sent, because deleted tasks are already hidden from every client.

- **Why so long:** future offline clients will need deleted rows as tombstones for longer than they can stay disconnected.
- **Server clock:** the retention is elapsed time, not a calendar day, so the server's UTC clock is fine here; "today comes from the client" does not apply.

## Consequences

- After the purge a task can only come back from a backup, like a deleted project.
- After a purge that removed rows, a full `VACUUM` and a WAL checkpoint shrink the file. If it fails (for example `SQLITE_BUSY`), it is logged and the next purge tries again.

## Alternatives considered

- `auto_vacuum = INCREMENTAL` instead of `VACUUM`: switching an existing database to incremental auto-vacuum needs a full `VACUUM` once anyway, which cannot run inside a refinery migration.
