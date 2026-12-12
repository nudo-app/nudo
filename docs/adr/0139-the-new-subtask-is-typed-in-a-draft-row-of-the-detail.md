# 0139. The new subtask is typed in a draft row of the detail

- Status: Accepted; amended by [0145](0145-the-draft-buttons-are-label-pills-that-blink-when-focused.md) §5; amends [0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md) §4 and §5; amended by [0140](0140-the-subtask-draft-goes-where-the-subtask-lands-and-closes-once-saved.md) §1 and §4
- Date: 2026-12-12

## Context

[0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md) moved the input of a new top-level task out of the footer and into a draft row of the list, and left the input of a subtask, which `a` opens in the detail of a task, with the footer's old rules: its text and its buttons got the rows of the footer and the buttons were dropped when they did not fit. The subtasks are not rows of the list but lines of the detail, so their draft belongs there.

## Decision

1. **`a` in the detail of a task opens a draft row at the end of its subtasks.** The row is laid out as a subtask is (`view/add_row.rs`, with the check and no indent before it), with the buttons of the dates and the labels under it, and grows with the text as the list's draft does. The section of the subtasks is drawn even when the task has none, with the draft in it. In the comfortable density the draft has its gap before it, as a sibling has.
2. **It stays in sight.** While the draft is open the detail scrolls as little as it takes to keep the whole of it on screen, as the list does with its own, with its cursor. The wheel does not scroll it away.
3. **Nothing is highlighted and nothing is clickable.** The highlighted subtask loses its bar while the draft is typed, and no line of the draft selects a subtask. `FrameMap::input_area`, `add_chips` and the cursor come from the detail for this input, as 0138 §4 says they come from the list, and the mouse is the same.
4. **After a subtask is saved the draft stays open and empty** below the new subtask, which shows above it, ready for the next one (`take_added`, which closes only the draft of a top-level task).
5. **Nothing is darkened while any new task is typed.** `Modal::dims_main` is false for every `InputKind::Add`, subtasks included (this amends 0138 §5, which left the subtask's input dimming). Every input of a new task is a draft: the footer says only its keys and the count (`Footer::draft_keys`), and it no longer lays out an input with buttons, nor shows the project the task goes to; the pill is the list's and a subtask has none.
6. **If the open task stops being the parent**, because a change from another client deleted or moved it and the detail shows another task, the draft is discarded with the message `tui-add-parent-gone` ("The task is no longer open: the subtask was discarded"), and the app returns to the panels.

## Consequences

- The footer has no code for the new-task input: `add_footer`, the chips below its text and the project's pill are gone, and so is `FooterProps::add_target`.
- On a screen too low for the detail to have any room, the subtask draft is not on screen (the detail has no rows for it), and the footer's keys and counter are all there is: the same as a list with no room for its draft.
- The detail's lines are laid out knowing the height of the panel, which the draft needs to share its rows between its text and its buttons.

## Alternatives considered

- **The draft as the last row of the list under the parent.** The subtasks are not rows of the list in the detail's focus, and a folded or hidden parent has none.
- **Keeping the subtask input in the footer.** It keeps two layouts of the same input, one of which drops its buttons whenever the title is long.
