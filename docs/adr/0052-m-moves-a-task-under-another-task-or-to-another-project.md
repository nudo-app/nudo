# 0052. `m` moves a task under another task, to the top level or to another project

- Status: Accepted; amended by [0125](0125-the-sidebar-searches-its-projects-and-g-goes.md)
- Date: 2026-11-17

## Context

`m` only moved a top-level task to another project, and on a subtask it said "A subtask moves with its parent". The server and the CLI already move a task under another one or out of its parent (`TaskPatch::parent_id`, `nudo edit --parent/--no-parent`), but from the TUI the only way was to ask the AI or leave for the CLI (#615).

## Decision

1. **One key, one popup.** `m` ("move…") opens the same popup that picks a project, with the destinations in groups and in this order: «No parent task» (only for a subtask), the tasks it can go under, and the other projects (only for a top-level task). Typing filters all of them; the groups stay in this order whatever the score. Rows carry a short prefix ("Under: …", "Project: …") that tells a task from a project and is part of what the filter matches.
2. **Which tasks are offered as parents.** The open top-level tasks of the same project, in manual order, without the task itself or its current parent, and none when the task has subtasks of its own (only one level is supported). These are the rules of the store (`check_new_parent`), applied beforehand on what is loaded so that the popup mostly does not offer what the server would refuse. The popup only sees the subtasks that are loaded (of the completed ones, those of recent days), while the store counts every one that is not deleted: when it refuses a task with older completed subtasks, the TUI shows that in its own language (`tui-error-has-subtasks`) and changes nothing. A parent that already has subtasks can receive more.
3. **Subtasks do not change project.** The popup does not offer projects to a subtask, because the server does not allow it. It is a separate change if it is wanted.
4. **`Picker` chooses a `Destination`.** `Destination` is `Project(ProjectId)`, `Parent(TaskId)` or `TopLevel`. `g` kept offering only projects (it is gone, ADR 0125). Choosing a project sends the `Move` effect as before; choosing a parent or the top level sends the new `Reparent` effect, which sets `parent_id` through `client.rs`.
5. **Undo and after-effects.** `u` reverts it (`Undo::Reparented` carries the previous parent). Afterwards the task is selected and, if its new parent was folded, it unfolds. A nudod that ignores `parent_id` and answers with success is detected as the CLI does, and the TUI says so (`tui-error-parent-unsupported`) without an undo entry.
6. **Where it works.** In the list and, in the open task, on the highlighted subtask, like the other keys for a task.

## Consequences

- The `Picker` is no longer about projects only; `ARCHITECTURE.md` says so. `tui-error-subtask-move` and `tui-error-no-other-project` are gone, and the "nowhere to move it" message is `tui-error-no-move-target`.
- Only open parents are offered: of the completed tasks only those of recent days are loaded, and a completed parent is out of scope.
- The server and the CLI do not change.

## Alternatives considered

- **Drag and drop.** Telling apart dropping between two rows (reorder) from dropping onto one (nest) is ambiguous with rows of variable height; it also needs autoscroll and target feedback, clashes with text selection and scrollbar dragging (0036, 0037), and covers neither the keyboard nor «another project».
- **A second key for «under another task».** Two popups for what is one question (where does this task go), and a user who does not remember which key to use.
- **Offering projects to a subtask.** It needs a change to the store rule that a subtask keeps its project, which is out of scope here.
