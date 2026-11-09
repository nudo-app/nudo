# 0007. Backups on change, to a folder

- Status: Accepted
- Date: 2026-10-19

## Context

The final design of the backups, designed first for the casual user in local mode ([0009](0009-local-mode-autostarts-nudod.md)). It replaces [0006](0006-configurable-backups.md).

## Decision

- `nudod` makes copies with `VACUUM INTO` **when there are changes**: a few minutes after the last change and on shutdown. Each copy is written separately, renamed when finished and verified with `PRAGMA integrity_check`.
- The destination is a **folder** (`backup.dir`). By default, `backups/` next to the database. To get copies off the machine, it is enough to point at a folder that is already synced (iCloud, Dropbox, kDrive…). Retention: the last 10 plus one per day for 30 days.
- **Shared configuration:** `~/.config/nudo/config.toml` is read by `nudo` and `nudod` (`[backup]` section); it can also be set with environment variables (Docker) or with `nudo config set backup.dir …`. `nudo backup` makes a copy, shows the status and suggests cloud folders if the copies are only on the local disk.
- **My copies**: `backup.dir` pointing to where I already copy to kDrive on the host.

## Consequences

- Verifying each copy replaces the weekly restore test.

## Alternatives considered

- rclone and Litestream ([0006](0006-configurable-backups.md)) remain advanced options for later.
