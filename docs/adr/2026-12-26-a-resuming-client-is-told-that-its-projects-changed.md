# A resuming client is told that its projects changed

- Status: Accepted; amends [2026-12-19-the-events-stream-resumes-from-a-log-in-the-store](2026-12-19-the-events-stream-resumes-from-a-log-in-the-store.md)
- Date: 2026-12-26

## Context

A stream that resumes replays only the projects its user reaches now. A user who was removed from a project, left it from another device or saw it deleted while disconnected heard nothing, and their client kept showing it. The same happened to an open stream that fell behind with the deletion among the events it missed. The log cannot say who a change affected: a row has the project, not the users, and deleting a project takes its members with it.

## Decision

The log records whose access each write changed, in the table `event_access (user_id, seq)` (`V8__event_access.sql`), in the transaction of the write and with the `seq` of its last event. A row goes with its event when the log is pruned. The users are those invited, removed, or who accept or decline, those affected by the removal of a user, and every member and invitee of a deleted project.

When a stream resumes, or catches up after falling behind, and its user has a row after the cursor, the server sends one `resync` instead of replaying, and goes on from the newest event of the log. It does the same if it cannot read the table.

## Consequences

- The TUI, `nudo watch` and the app are fixed without changes in them.
- Nobody else's activity causes a `resync`.
- A user who got the `resync` live may get one more, once, when they resume from a cursor older than the change.
- What a replay would have said about other projects is covered by the reload.
- Not told: changes made before the migration, and changes that announce no event (deleting a user who had only sent invitations, and `nudod user rm` with no server running).

## Alternatives considered

- **Deduce it from the log**: send `resync` when the gap has a row of a project the user does not reach. It needs no migration, but every write in anybody else's project would reload every client.
