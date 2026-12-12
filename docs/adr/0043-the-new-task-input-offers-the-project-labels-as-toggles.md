# 0043. The new-task input offers the project's labels as toggles

- Status: Accepted, amended by [0145](0145-the-draft-buttons-are-label-pills-that-blink-when-focused.md) §1, [0044](0044-the-new-task-input-opens-the-labels-popup-from-a-more-button.md) and [0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md); amends decision 4 of [0042](0042-the-new-task-input-captures-the-mouse-for-its-date-buttons.md)
- Date: 2026-11-16

## Context

Issue #572 lets the new-task input choose labels, so that a task is created with them instead of being labelled afterwards. [0042](0042-the-new-task-input-captures-the-mouse-for-its-date-buttons.md) already left room for it: later buttons are more `Chip` variants and more entries in `add_chips`.

## Decision

1. **The labels come from the server when the input opens.** Opening it (a subtask's included) sends `Effect::AskProjectLabels { project }`, a read that writes nothing; `None` is the inbox, which the worker resolves as `Effect::Add` does. The answer is applied only if the new-task input of the same project is still open (`App::set_add_labels`); any other answer is dropped. Until it arrives, and with a project that has no labels, there is no row of labels.
2. **Order.** Labels with more open tasks first, ties by name ignoring ASCII case, those with none last. The order is fixed when the answer arrives and does not change on toggling or on live events.
3. **State.** `AddDraft` keeps the labels on offer (`labels`) and the names checked (`chosen`); `Chip::Label(name)` is the button. `space` or a click toggles it, and the focus stays. A checked label shows `✓` and its pill; an unchecked one shows `·` and only its text in the label's colour, so toggling never changes the layout.
4. **Rows.** The date row comes first and keeps the rule of 0042: if the dates do not fit, there is no row at all. The labels take the rows the dates leave within the same footer cap, which is not raised, and the labels that do not fit are not drawn (and so cannot hold the focus).
5. **The task is created with the labels checked** (`Effect::Add.labels`, sent as `NewTask.labels`). When the task goes out the checked labels are cleared, and if adding fails they come back with the text.

## Consequences

- Opening the input sends a read request; the keys that send (`enter`) wait for its answer like for any other effect, and typing does not.
- Labels that do not fit cannot be chosen from the input; a «more…» button and creating labels are left to issue #574 (see 0044).

## Alternatives considered

- **Reading the labels from the data the app already holds.** A label with no task in the loaded view would be missing, and the open-task counts would not be those of the project.
