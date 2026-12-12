# 0087. The TUI writes config.toml from the dashboard

- Status: Accepted; amends [0047](0047-the-tui-reloads-its-theme-and-density-while-open.md); amended by [0089](0089-the-tui-also-reloads-blink-stage-pill-key-hints-and-author.md) (`tui.blink`, `tui.stage_pill`, `tui.key_hints`, `author`) and [0090](0090-the-settings-tab-checks-a-server-url-before-saving-it.md) (the server URL) and [0091](0091-the-settings-tab-edits-the-backups-folder-of-a-local-nudod.md) (the backups folder of a local nudod) and [0092](0092-the-tui-changes-its-language-while-it-is-open.md) (`lang`) and [0093](0093-the-settings-tab-edits-the-backup-settings-of-a-local-nudod.md) (the other backup settings of a local nudod) and [0109](0109-terminal-app-turns-icons-off-when-its-font-is-not-a-nerd-font.md) (point 6, font detection in Terminal.app) and [0127](0127-the-icons-row-can-go-back-to-automatic.md) (the Icons row goes back to automatic) and [0134](0134-the-theme-row-opens-a-searchable-list-that-previews.md) (the Theme row opens a searchable list)
- Date: 2026-12-08

## Context

The settings the TUI reads (`tui.theme`, `tui.density`, `tui.icons`, and later the language, the server URL and the backup directory) could only be changed by editing `config.toml` or running `nudo config set`. The dashboard has a Settings tab ([0084](0084-the-dashboard-is-a-screen-below-the-modals.md)) to change them from where the user is. [0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) already reloads the theme and the density when the file changes, so a write to the file is all the tab needs for those, and it leaves one place, the file, as the source of truth.

## Decision

1. **The tab writes the config file, never the app's state.** A row's key (`←`/`→`, `enter` or `space`) makes `Effect::SaveSetting { key, value }`, which the worker runs with `config_file::set`, the same function as `nudo config set`: it validates the value and keeps the user's comments. What the tab shows comes from the reload that follows, not from the key (no optimistic write). The effect does not write to the server (`Effect::writes` is false): no "Saving" and no reload of the data.
2. **A theme is checked before it is saved.** The effect runs `theme::load` on the name first and refuses it if it fails, because startup is strict ([0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) point 5, [0045](0045-the-tui-colours-come-from-an-embedded-theme.md) point 7). The error goes to the footer. The row only offers the themes that load.
3. **`tui.icons` reloads too.** [0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) point 1 said it needed a restart; `Settings` now carries `icons`, and the event loop applies it as it does the density. The language will join it with its own row. The other keys keep needing a restart until their rows say otherwise.
4. **Rows are data.** `shared/settings.rs` has `Setting` (one variant per row: its key and environment variable) and `Snapshot` (the value and `Source` of each, the themes there are, and whether there is a config path). `runtime/settings.rs` builds the `Snapshot` at startup and on every reload, and `BgMsg::Settings` carries it. A new row is a variant, a field of `Snapshot`, a line in the view and, for a row that picks among values, its `choices`; a free-text row opens an `Input` over the dashboard ([0084](0084-the-dashboard-is-a-screen-below-the-modals.md)) instead of stepping.
5. **What the environment fixes cannot be edited.** A row whose `Source` is `Env` is dimmed, says "fixed by `NUDO_…`" and a key on it only says so in the footer, as does the tab when there is no config path.
6. **No font detection.** No terminal tells a program which font it uses, so the icons row shows a sample of glyphs and says what to do if they show as boxes.

## Consequences

- Two sessions, or a session and `nudo config set`, edit the same file; the lock `config_file::set_many` takes serializes the writes, and every TUI picks the change up through its watcher.
- A setting fixed by the environment looks unchanged after a write that cannot happen, so the tab refuses it instead.
- The mouse is left out of the tab ([0085](0085-the-dashboard-takes-clicks-on-its-own-buttons.md)).

## Alternatives considered

- **Keep the choice in the app and write the file on quit.** Two clients would disagree, and a crash would lose it.
- **A server route for client settings.** They are the client's own: the server does not know the theme of a terminal.
- **Detect the Nerd Font** (`TERM_PROGRAM`, `fc-list`, a cursor-position query). None is reliable, and `fc-list` says nothing over SSH.
