# 0006. Configurable backups

- Status: Superseded by [0007](0007-backups-on-change-to-a-folder.md)
- Date: 2026-10-19

## Context

Each user will choose their backup destination; [0005](0005-litestream-snapshots-and-restore-test.md) fixed one set of layers for everyone.

## Decision

**Configurable backups**, because each user will choose their destination. This replaces [0005](0005-litestream-snapshots-and-restore-test.md):

1. `nudod` itself takes periodic snapshots with `VACUUM INTO` (configurable interval and retention) in a local folder. It works with no configuration.
2. Optional external destination through **rclone** (kDrive over WebDAV, S3, B2, R2, SFTP…), set in the configuration.
3. **Optional Litestream**, as an extra compose service, off by default, for those who want an RPO of seconds.
4. Built-in periodic restore test, with an alert if it fails.

## Consequences

Not recorded at the time.

## Alternatives considered

The three fixed layers of [0005](0005-litestream-snapshots-and-restore-test.md).
