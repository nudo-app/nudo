# 0130. Every input in the footer takes the mouse

- Status: Accepted, amended by [0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md) and [0151](0151-a-task-is-edited-in-its-own-row-of-the-list.md); amends [0042](0042-the-new-task-input-captures-the-mouse-for-its-date-buttons.md) and [0086](0086-popups-and-the-search-take-the-mouse.md)
- Date: 2026-12-12

## Context

[0042](0042-the-new-task-input-captures-the-mouse-for-its-date-buttons.md) captured the mouse for the new-task input only, for its buttons, and set aside capturing it for every input, so that the title, notes and comment inputs kept the terminal's selection and its wheel as arrow keys. [0086](0086-popups-and-the-search-take-the-mouse.md) kept that for the inputs other than the search. In a text of several rows, though, the only way to put the cursor somewhere was the arrows, and a click did nothing.

## Decision

1. **`wants_mouse` is true while any input in the footer is open** (`Modal::is_footer_input`: every input but the search, which keeps 0086 §3).
2. **A left press on the input's text puts the cursor there** (`FrameMap::input_area`, `TextInput::click`), by the rows the last frame drew: past the end of a row it goes to the row's last position, past the last row to the end of the text, and on the prompt to the start. It types nothing and closes nothing, and on the new-task input it takes the focus back to the text from a button. Under the labels popup it is a press outside the popup, which closes it (0086).
3. **The wheel moves the cursor a row**, as `↑` and `↓` do, as the terminal did before by turning it into arrow keys.
4. **What is above the footer darkens** while an input there or a y/n question is open, as behind a popup (0086 §2): they take every key. The search does not, as it narrows the list it is typed over.
5. The new-task input's buttons keep 0042 §2.

## Consequences

- Selecting text with the mouse while an input is open needs the terminal's own modifier, as in the panels and the popups.
- The rest of 0042 §2 holds for every footer input: a press elsewhere, a drag and a scrollbar do nothing.

## Alternatives considered

- Leaving the mouse to the terminal and moving the cursor only with the keys: what 0042 chose, which the user found lacking in long texts.
