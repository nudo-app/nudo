# 0060. Dragging over a task of the list selects its id and title

- Status: Accepted; completes [0036](0036-tui-wheel-scrolls-and-click-selects.md)
- Date: 2026-11-27

## Context

Dragging over the open task selects its text and copies it when the button comes up, as for a subtask in the detail. The tasks of the list did not allow it, so the short id of a task, which is what an agent or a command needs, could only be copied from its detail. [0036](0036-tui-wheel-scrolls-and-click-selects.md) decided what a click and the wheel do in the list and left the list still while the mouse works on it; a drag has to keep to that.

## Decision

1. **A press on the id or the title of a task does what it did, and also marks where a drag starts.** It still selects the task and opens it beside the list. A press on the marker, the check, the marks, the pills or past the end of the text marks nothing.
2. **Dragging extends the selection only inside that task.** Above the task the pointer stands for the start of its text and below it for the end. The list does not scroll while dragging, and a drag never moves the selection to another task.
3. **Letting go after a drag copies the text** and says so in the footer, as in the detail. The lines of a title that wraps come out joined into one, with the space they were cut at. The indent, the marker, the check, the marks and the pills are layout, not text.
4. **With the ids hidden (`i`), only the title is selected.** An id that is not on screen cannot be copied.
5. **One selection at a time.** A selection records the panel it was made in (`TextPanel`), so that the list's selection is not also painted in the detail when the same task is open beside it.
6. Each frame keeps, for every task on screen, the rows of its id and title as text (`FrameMap::list_text`), as it does for the detail. Both panels show the selection with the same code (`view/text_selection.rs`).

Out of scope: pills, icons and marks in the selection; a selection across tasks; a double click to pick a word in the list; a keyboard shortcut.

## Alternatives

- **Copy the id with a key.** Useful, but not discoverable, and it does not help to copy part of a title.
- **Select across tasks.** It would need the list to scroll while dragging, which 0036 avoids, and a way to join the rows of different tasks.
- **A separate selection for the list.** Two selections on screen at once is more state for no use: the next click ends the first anyway.

## Consequences

- The text of each visible task is laid out twice per frame: once to draw it and once as selectable rows. Only the rows on screen are built.
- A press on a task's id no longer ends in a plain click when it is dragged: that is the point.
