# 0091. The settings tab edits the backups folder of a local nudod

- Status: Accepted; amends [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md); amended by [0093](0093-the-settings-tab-edits-the-backup-settings-of-a-local-nudod.md)
- Date: 2026-12-08

## Context

`backup.dir` belongs to `nudod`, which reads it at startup ([0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) leaves server keys out of the tab). A folder that does not exist or cannot be written makes every later backup fail, and `nudo config set backup.dir` only notices when it restarts the server. The tab has a free-text row since [0090](0090-the-settings-tab-checks-a-server-url-before-saving-it.md), so the folder can be typed there if it is checked first and the server is restarted the way the CLI does.

## Decision

1. **`backup.dir` is a typed row.** `enter` opens an `Input` with the value in the file; an empty text goes back to the default (`backups/` next to the database) by unsetting the key. A row fixed by `NUDO_BACKUP_DIR`, or a missing config path, only says so, as the other rows do.
2. **Only with a local nudod.** When the server is not on this machine (`server_is_local`), the row is read-only: it shows the `dir` that `GET /backup` answers, which the reload asks for while the tab is open, and says the folder is changed where the server runs.
3. **The worker checks the folder before it writes it.** `Effect::SaveBackupDir { dir }` expands `~`, requires an absolute UTF-8 path, runs `create_dir_all` and creates and removes a file in it. A refusal gives the `Input` back with what was typed and the reason in the footer. Nothing is saved.
4. **Saving restarts the local nudod.** The logic of the CLI's `restart_note` moves, without text, to `autostart::restart_local`, which answers `Restarted`, `RestartYourself` (autostart is off, so the server is left running) or `NotRunning`. The CLI and the TUI each say it in their own words. Nothing is added to `nudod` or to `nudo_core::api`.

## Consequences

- The footer holds the keys while the folder is tried and the server restarts, a few seconds at most.
- The other `backup.*` keys stay out of the tab for now.
- The folder is checked from this machine: a nudod that runs as another user could still be refused later, and then its own log says so.

## Alternatives considered

- **Save first and let the restart fail.** The server would not start with the old value gone.
- **Edit the folder of a remote server.** The tab would write a path on this machine's file, which that server never reads.
