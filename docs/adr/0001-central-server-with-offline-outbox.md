# 0001. Central server with an offline outbox

- Status: Accepted; amended by [0068](0068-client-chosen-task-id.md)
- Date: 2026-10-19

## Context

Where the database lives. The requirements: backups always guaranteed, subtasks + notes, dates (Today/Overdue) and, later on, a mobile app that uses the same data over Tailscale.

| Option | How it works | Pros | Cons |
|---|---|---|---|
| **A. Central server** | SQLite on your server + HTTP API (`nudod`). The CLI, the desktop app and the phone connect over Tailscale. | A single source of truth. Mobile comes "for free". Backups happen in one place. | No writes without a network (fixed with an offline queue). There is a service to maintain. |
| **B. Local SQLite + replica** | DB on the Mac, and Litestream replicates it continuously to the server or to S3. | The simplest. Very fast. Continuous backup. | Single writer: the phone **cannot** write. Mobile would mean migrating to A or C later. |
| **C. Local-first with sync** | Each device has its own SQLite and they sync (custom op-log, cr-sqlite, libSQL/sqld with embedded replicas). | Works offline everywhere. Instant. | Considerably more complex: conflicts, merges and debugging. Overkill for a single user. |

> Warning about your previous approach: a *live* SQLite in a synced folder (kDrive, Dropbox…) can get corrupted when the sync copies the file mid-write. It works as a destination for *snapshots*, not as the location of the active DB.

## Decision

**A with an offline "outbox".** Your server already exists and mobile is a goal, so a single source of truth on the server is the natural choice. The CLI stores writes in a local queue (`~/.local/state/nudo/outbox.jsonl`) when there is no connection and resends them when it returns. That way an "add task" made offline is never lost.

To keep doors open: **UUIDv7** IDs and `updated_at`/`deleted_at` (soft delete) on all tables (deleted tasks are purged after 90 days, see [0025](0025-purge-soft-deleted-tasks-after-90-days.md)).

## Consequences

- A single source of truth, mobile comes "for free" and backups happen in one place; in exchange, there are no writes without a network (fixed with the offline queue) and there is a service to maintain.
- With UUIDv7 and soft delete, moving to C later would be feasible without redoing the schema.
- Not implemented as of 2026-11-09: the outbox.

Note (2026-11-09, moved from PLAN.md): in `V1__init.sql` only `tasks` has `deleted_at`. `projects` has `updated_at` and `archived_at`, and deleting a project is permanent ([0016](0016-project-delete-is-permanent-and-tui-only.md)).

## Alternatives considered

Options B and C in the table above.
