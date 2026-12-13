# 0151. A task is edited in its own row of the list, as the draft of a new task

- Status: Accepted; amends [0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md) §1-§6, [0145](0145-the-draft-buttons-are-label-pills-that-blink-when-focused.md) §5 and [0130](0130-every-footer-input-takes-the-mouse.md) §4
- Date: 2026-12-13

## Context

`e` on a task in the list typed its title in the footer, far from the row, while a new task is typed in a draft row of the list itself (0138, 0143). Editing should work the same way, with the same component.

## Decision

1. **With focus on the list, `e` turns the task's row into the draft of a new task**, in place: a parent or an expanded subtask, open or done. It keeps the row's indent, tree, check and id, and has no `⏶`/`⏷`. From the detail, `e` still edits only the title in the footer.
2. **The text is prefilled with the title and, if the task has a date, ` @date`**: `@today`, `@tomorrow` or the ISO date, in the language of the interface. The time is not in the text. The counter does not count the `@date`, and the limit is 230 characters.
3. **The buttons edit the task.** The date buttons write `@word` in the text, as when creating; a date is removed by deleting the `@date`. The labels of the task come checked and pinned, and «more…» opens the popup, which writes nothing until `enter`.
4. **`enter` saves in one `PATCH` (`Effect::EditTask`) only what changed**: the title, the date (the time is kept when it changes; removing it clears date and time) and the labels, compared by name. With no change it closes and writes nothing. An empty title or an unrecognised `@word` keeps the input open with an error. `esc` cancels.
5. **A trailing `@word` that was already part of the title stays in it** (`ping @john`) when the task has no date and the text still ends in that word; otherwise the rule of creating applies.
6. **Undo:** a change of the date alone (with or without the title) has the undo and the message of `SetDue`, and one of the labels alone those of `SetLabels`. Date and labels together, or only the title, have none: an undo reverts one field.
7. **If the task leaves the list while it is edited** (deleted, done and hidden, moved, out of the filter), the edit is discarded with a notice, as a subtask's draft is (0140). The rest of the list is dimmed as around any draft (0145 §5), and the main panel is not darkened (0130 §4).

## Consequences

- `InputKind::Edit` shares `AddDraft` with the new-task input; the view puts the draft in the place of the task's own item instead of inserting one.
- Editing the date to «none» has no button, and the time is still changed with `d`.

## Alternatives considered

- **A title-only edit in the row.** The buttons would be missing, or would save nothing.
- **Splitting the change in several PRs.** It would leave buttons that save nothing.
