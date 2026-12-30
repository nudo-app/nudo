# Changelog

The English copy of the release notes the TUI shows (`w`). Each version ends with whether a self-hosted server needs updating. A test keeps it identical to them; see [docs/release.md](docs/release.md).

## v0.5.0

**Share a project with other people**

On your own server, invite someone with `nudo user invite ana` and share a project with `nudo project share ana`. They accept with `nudo project accept` or with `I` in the TUI. Each user sees only their own projects and the ones shared with them.

**The factory as a kanban**

On a wide terminal, the factory view now draws one column per stage. `F` chooses between auto, list and kanban.

**Subtasks as deep as you need**

A subtask can have its own subtasks, at any depth. The TUI shows three levels at a time and counts the open tasks below them, as `+3`.

**Any project by its name**

`nudo add --project <name>` and `nudo ls -p <name>` work on a project from any folder.

**The database changes format**

`nudod` converts it the first time it starts, and an earlier version cannot open it any more. It leaves a backup when it stops, so stop it before you update.

**Server (nudod):** update needed for sharing projects, subtasks below the second level and projects without a folder.

## v0.4.3

**The CLI wears your theme**

`nudo ls`, `search`, `standup`, `show` and the other listings use the colours of your TUI theme, with tables, symbols and Markdown notes, and every write confirms with ✓. Piped, with `NO_COLOR` or with `--json`, the output does not change. `nudo config` no longer prints your token.

**Mark several tasks at once**

`shift+↑` and `shift+↓` (or a click with a modifier key) mark a range of tasks; `m` moves them all, and `del` deletes them with one question and one undo.

**A project for a new folder**

Opening `nudo` in a folder that is in no project asks whether to create one there, as `nudo init` does.

**`nudo watch` picks up where it left off**

`nudo watch --json --since <cursor>` carries on after the last event it printed, without losing any.

**Server (nudod):** update recommended: `nudo watch --since` needs it to resume.

## v0.4.2

**The side panel creates the project**

The side panel (`nudo --follow`, the Herdr mod's panel) now creates and opens the project of a git repo that has none yet, like plain `nudo` does there.

**A calmer start outside a project**

Outside any project, nudo starts on the inbox (`nudo -a` still opens All). A new user with no tasks gets a welcome in the inbox and in an empty project, and the sidebar says "No projects" when there are none.

**Server (nudod):** no changes, no need to update it.

## v0.4.1

**`nudo uninstall` takes nudo away**

`nudo uninstall` stops the local server and removes nudo and nudod the way they were installed. Your tasks stay unless you add `--purge`; `--dry-run` shows what it would do.

**Server (nudod):** no changes, no need to update it.

## v0.4.0

**Factory stages answer to the mouse and `e`**

In the dashboard's Factory tab, click a stage to select it and press `e` (or double-click) to rename it; `open` always stays first. Labels are renamed with `e` too.

**The factory belongs to projects**

The factory view and its header button only appear inside a project. Handing a task with no stage to agents with `o`, in a project that has stages but no factory, offers to set it up.

**`-` brings the due date forward**

`-` brings the due date forward one day, the counterpart of `+`, even if the task becomes overdue. Going back moves from `-` to `'`.

**Server (nudod):** update recommended: it keeps the `open` stage first.

## v0.3.1

**The default theme takes nudo's colours**

The accent is the logo's lime and the links in the notes its cyan. With `nudo config set tui.background theme` the TUI is also drawn on the logo's dark background.

**Server (nudod):** no changes, no need to update it.

## v0.3.0

**`nudo upgrade` updates nudo**

It updates nudo and nudod through the channel they were installed with (Homebrew, cargo or the installer) and restarts the local server. `u` in the versions dialog (`v`) does it from the TUI and relaunches it in the same place.

**A running nudo notices updates**

When its binary is updated underneath an open TUI, the header shows ↻ and the new version. Press `r` in the versions dialog (`v`) to relaunch it.

**More stage colours, tidier factory**

The stage colour picker offers 18 more fixed colours, and the factory view hides the stages that have no tasks.

**Server (nudod):** no changes, no need to update it.
