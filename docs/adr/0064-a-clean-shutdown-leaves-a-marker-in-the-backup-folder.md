# 0064. A clean shutdown leaves a marker in the backup folder

- Status: Accepted; amends [0007](0007-backups-on-change-to-a-folder.md)
- Date: 2026-11-27

## Context

[0007](0007-backups-on-change-to-a-folder.md) takes a snapshot on shutdown. The backup loop took it as soon as it saw the shutdown, while the session flush and the other loops were still ending, so a write made after it waited for the next run. And the loop takes the change counter it compares from the watch at start: after a `kill -9` or a crash, nothing looked pending even if the last run had unsaved changes.

## Decision

1. **The last snapshot is `AppState::finish_backups`, called by `serve()` after the server stopped and every loop ended.** It takes a snapshot if anything is unsaved, so it has every write. The backup loop no longer takes one on its way out.
2. **A shutdown that finished cleanly leaves `.nudo-clean-shutdown` in the backup folder.** `finish_backups(drained)` writes it only when the drain of open connections finished (`drained`) and nothing is unsaved after the last snapshot. A drain that timed out, or a final snapshot that failed, leaves no marker.
3. **The start removes the marker.** At the start of `run_backups`, if there was a marker the last run was clean and nothing is pending; if there was none (or it cannot be removed), the next snapshot is taken as if there were changes (`saved_changes` is `None`).
4. The marker does not start with `nudo-`, so listing and pruning snapshots ignore it.

## Consequences

- After a crash or SIGKILL the next start takes a snapshot, a few minutes in, even if nothing changed since.
- A run with backups disabled, or `nudod device add`, leaves an old marker, so the next start believes the last stop was clean. The next write is backed up anyway, which is what happened before.
- If `backup.dir` changes there is no marker, and a snapshot is taken (the safe side).

## Alternatives considered

- **Keep the last snapshot in the loop.** It cannot see writes made by loops that end after it.
- **Compare the newest snapshot with the database.** The counter is not stored in the snapshot, and a comparison by content costs a full read at every start.
