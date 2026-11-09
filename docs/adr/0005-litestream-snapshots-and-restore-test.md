# 0005. Litestream, daily snapshots and a weekly restore test

- Status: Superseded by [0006](0006-configurable-backups.md)
- Date: 2026-10-19

## Context

Backups are non-negotiable. The first plan left open which external backup destination to use: B2, R2, another machine, or kDrive for snapshots (recovered from commit `894be5a`, translated from Spanish).

## Decision

Three layers on the server:

1. **Litestream**: continuous WAL replication (an RPO of seconds) to an S3-compatible bucket (Backblaze B2, Cloudflare R2 or MinIO on another machine).
2. **Daily snapshots** with `VACUUM INTO` (consistent, without stopping the service), with 7 days / 4 weeks / 12 months of retention. A destination other than Litestream's (for example, copying with rclone to kDrive).
3. **Automatic weekly restore test**: restore the latest backup to a temporary file, run `PRAGMA integrity_check` and count rows. If it fails, send an alert (ntfy, email or Telegram).

Extra: `nudo export --json` for a readable, versionable dump whenever you want one.

## Consequences

Not recorded at the time.

Note (2026-11-09, moved from PLAN.md): `nudo export` exists and always prints JSON, with no `--json` flag.

## Alternatives considered

Not recorded at the time.
