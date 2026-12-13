# 0145. The new-task draft's buttons are label pills that blink when focused

- Status: Accepted, amended by [0151](0151-a-task-is-edited-in-its-own-row-of-the-list.md); amends [0043](0043-the-new-task-input-offers-the-project-labels-as-toggles.md) §3, [0044](0044-the-new-task-input-opens-the-labels-popup-from-a-more-button.md) §2, [0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md) §5 and [0139](0139-the-new-subtask-is-typed-in-a-draft-row-of-the-detail.md) §5
- Date: 2026-12-12

## Context

The buttons under the draft of a new task (dates, the project's labels, «more…») were drawn as text with a `·` or a `✓`, and the one with the focus as a grey box. The labels did not look like the labels of a task, `tab` went only from the text to the first button and back, the row showed as many labels as fitted, and the draft left the rest of the screen as it was. With every label drawn as a coloured box, a grey box would no longer tell which button has the focus: a label with no colour and the dates are grey boxes too.

## Decision

1. **The labels are drawn as the pills of a task's labels** (`Pill::label`, with round caps when icons are on): the label's own colour, or the plain one when it has none, `✓` before the name once checked and nothing before it otherwise. The row places every label with the room of its checked form, so checking one only moves the buttons after it to the right and never changes the rows (0044 §2 kept the layout still; this keeps the rows still). The dates and «more…» do not change. This amends 0043 §3.
2. **The row shows five labels at most:** the pinned ones and then the most used up to five in all (with five or more pinned, only those, none cut), in usage order; «+N more…» counts the rest. This amends 0044 §2.
3. **`tab` and `shift+tab` walk every button in a ring with the text:** the dates, the labels and «more…»; after the last, `tab` goes back to the text, `shift+tab` from the text goes to the last, and from the first it goes back to the text. `esc` goes back to the text and the arrows are as they were.
4. **The button with the focus blinks with the TUI's clock** (the stages' one, 500 ms, ADR 0073 §4): in one phase it is in the selection's colours, in the other in its own, in bold and underlined, so that the focus is never lost and the colour and the `✓` show half of the time. It applies to every button, dates and «more…» included. The shape is not configurable, as the stages'. The terminal's own blink is not used: its support varies and `dim_behind` already strips it. The loop wakes for the blink while a button has the focus.
5. **The draft dims the rest of the screen by 0.45** (a popup's dimming is 0.78): everything but the draft row and the footer, in the list and in the detail. With the labels popup open the whole screen is already dimmed, and it is dimmed once. This amends 0138 §5 and 0139 §5, which dimmed nothing.

## Consequences

- `FrameMap::draft_area` holds the draft row as drawn, for the dimming.
- Another look of the dates when they do not have the focus, the order of the labels by usage in the API, and the dimming of the other modals are not part of this.

## Alternatives considered

- **Keeping the selection's grey box for the focus.** Lost among the pills.
- **Reversed colours, brackets or an arrow for the focus.** Reversed hides black-on-colour labels on dark terminals, and brackets and arrows change the width.
- **The terminal's slow blink.** Support varies, and it usually blinks only the text.
- **Dimming like a modal.** The list is what the user types into and must stay legible.
