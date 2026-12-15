# 0163. Version details live in a dialog

- Status: Accepted; amends 0161, extends 0051, amended by 0167 and 0169
- Date: 2026-12-15

## Context

The header shows the notice of a newer version with the command that updates it (ADR 0161) and, beside it, a one-line warning when the server speaks another API level (ADR 0051). The line is tight: the command takes the room the other notices need, and a line cannot say what is going on or what to do. The version of `nudod` was never shown, although `/health` already carries it.

## Decision

1. **The header says only `↑ vX.Y.Z`.** The notice of a newer version loses its command and its longer form. This changes points 1 and 7 of ADR 0161: the command and the channels stay as they were, but they are shown in the dialog.
2. **The dialog opens from the notice, from the API warning and from `v`.** The notice and the warning are buttons of the header; the warning keeps its text. `v` always opens the dialog, with or without a notice.
3. **What it says.** The versions of `nudo` (running, and the newer release if checking is on) and of `nudod` (the one `/health` reports, and the newer release; "not connected" when there is no connection); the command that updates, by install channel, naming `nudod` too when it is installed beside `nudo`, only when something is to update; and, by case, what the API levels mean: an older server on this machine (update, then `nudo stop` so the new binary starts), an older server elsewhere (updated where it runs), a newer server (update `nudo`), another version at the same level (informational), no connection.
4. **The server's semver is shown, the API level decides.** This extends point 4 of ADR 0051: the TUI shows the server's semver to people, but a mismatch is still decided by the API level alone.
5. **Copying.** `y` or a click on the command copies it to the clipboard with OSC 52, as other copies in the TUI do. The TUI captures the mouse, so the terminal cannot select text there; as in the task detail, a drag over the command selects part of it itself (reversed on screen) and letting go copies that part. The notice that something was copied is drawn at full strength, not dimmed with the rest of the screen behind the dialog. The TUI still installs and restarts nothing.
6. **The code.** `Response::Health` carries the server's version beside its API level, and `Chrome` keeps it while connected, like the level. `tui/shared/versions.rs` is a pure function of what the TUI knows; `tui/components/versions.rs` draws it. No change to `nudo_core::api`.

## Consequences

- The header line is shorter and never holds a shell command.
- The version of the `nudod` running is visible; the one installed on disk is not (it would mean running `nudod --version`).
- Remote and Docker servers get an explanation but no command: nudo does not know how they were installed.

## Alternatives considered

- **Keep the command in the header and add the dialog.** The line stays too tight.
- **Show the dialog only when there is a notice.** `v` is also how someone checks the server's version without any news.
