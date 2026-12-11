# 0093. The settings tab edits the backup settings of a local nudod

- Status: Accepted; amends [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) and [0091](0091-the-settings-tab-edits-the-backups-folder-of-a-local-nudod.md); amended by [0122](0122-the-settings-tab-switches-between-a-local-and-a-remote-server.md)
- Date: 2026-12-08

## Context

[0091](0091-the-settings-tab-edits-the-backups-folder-of-a-local-nudod.md) put `backup.dir` in the tab and restarted the local nudod after each save. The other four keys of `[backup]` (`enabled`, `keep`, `days`, `delay`) belong to `nudod` too, and stopping and starting it takes up to 35 s. Restarting after every save would make a visit to several rows wait for each one in turn.

## Decision

1. **Four more rows.** `backup.enabled` is an on/off row stepped like the others. `backup.keep`, `backup.days` and `backup.delay` are typed in an `Input`, checked by the same `item_for` as `nudo config set` (`u32`), with no minimum of their own; an empty text unsets the key, which goes back to the default. Their help says what `0` does: `keep` counts as 1, `days` keeps no daily copies, `delay` makes a copy after every change.
2. **Backups off.** With `enabled` false the other three rows are dimmed and say "backups off", and can still be edited.
3. **A fixed row.** `Config::effective` never gives `Source::Env` for a server key, so the tab reads `NUDO_BACKUP_*` itself (`runtime/server_keys.rs`); a variable that is set fixes the row, as `NUDO_BACKUP_DIR` does.
4. **A remote server is read-only.** The five rows show what `GET /backup` answers (`BackupStatus`), and "—" for the three numbers while backups are off, as the server then reports zeros. Nothing is added to `nudod` or `nudo_core::api`.
5. **One restart.** Saving a server key writes the file and arms a deadline of one second in the app, which every later save of a server key renews. When it expires the loop sends `Effect::RestartLocalServer`, which reads the config at that moment and restarts the local nudod with `autostart::restart_local`. This replaces the restart of 0091's `Effect::SaveBackupDir`, which now only saves.

## Consequences

- Several rows changed in a row cost one restart, and the footer says what happened to the nudod once.
- Leaving the TUI within a second of a save skips the restart: the file is saved, and nudod reads it the next time it starts.
- With the 80x24 minimum, the help under the rows of the tab loses its last lines (the glyph sample of the icons row).

## Alternatives considered

- **Restart after every save.** Slow, and a failed restart in the middle leaves the next save without a server.
- **A `Restart` row or a key that applies all.** One more thing to remember, when the tab already applies each change at once.
