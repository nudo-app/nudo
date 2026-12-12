# 0044. The new-task input opens the labels popup from a «more…» button

- Status: Accepted, amended by [0145](0145-the-draft-buttons-are-label-pills-that-blink-when-focused.md) §2, [0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md); amends decisions 3 and 4 of [0043](0043-the-new-task-input-offers-the-project-labels-as-toggles.md)
- Date: 2026-11-16

## Context

[0043](0043-the-new-task-input-offers-the-project-labels-as-toggles.md) draws the labels that fit below the dates and leaves the rest out, so a label with little use, or one that does not exist yet, cannot be chosen from the new-task input. Issue #574 adds a way in.

## Decision

1. **A «more…» button (`Chip::More`)** ends the last row of labels, or the last row of dates when there is no row of labels, and it is there whenever the labels have arrived and there is room for it. It reads «more…» when every label is on the row and «+N more…» when N are missing. `space` or a click opens the popup; the focus stays on it.
2. **What the row shows.** The most used labels until the room is full, plus the pinned ones (`AddDraft.pinned`: the labels checked when the popup last closed, and those created in it), in usage order. Created labels come last, with no colour. When all do not fit, the last unpinned labels give up their place first. The pinned set only changes when the popup closes, so toggling in the row moves no button.
3. **The popup is `Modal::AddLabels { input, picker }`**, a `LabelPicker` of purpose `Draft` over the input, which waits parked in the modal with its text, focus and choices (a component cannot hold an `Input`: `components/` does not import `app/`). It follows the rules of the task popup (`space` toggles after navigating, word search, `enter` only saves after a toggle) with its own hints. `enter` gives the checked labels to `AddDraft.chosen` and reopens the input; `esc` reopens it unchanged. The popup writes nothing (`may_write` is false). The mouse stays off inside it; the input stays drawn in the footer.
4. **Creating a label** uses the popup's «Create» row. The name goes to `chosen` and is created by the server when the task is saved (`NewTask.labels`); cancelling the add creates nothing.
5. **`restore_added`** also restores into an input parked behind the popup, since the subtask prompt stays open after sending and a failed add can come back while the popup is open.

## Consequences

- The «more…» button holds the focus like any chip, and after a terminal resize that no longer draws it the focus goes back to the text, as for any other button.
- Without the labels (not yet answered) there is no button: the popup would have nothing to check against.

## Alternatives considered

- **The picker holding the input's text.** `components/` cannot depend on `app/`.
- **Creating the label when the popup closes.** It would write for an add that may be cancelled.
