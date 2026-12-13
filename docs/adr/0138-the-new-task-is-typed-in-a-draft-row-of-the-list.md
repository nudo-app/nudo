# 0138. The new task is typed in a draft row of the list where it will appear

- Status: Accepted, amended by [0139](0139-the-new-subtask-is-typed-in-a-draft-row-of-the-detail.md), [0143](0143-a-on-a-subtask-in-the-list-adds-a-sibling.md) and [0145](0145-the-draft-buttons-are-label-pills-that-blink-when-focused.md) §5 and [0151](0151-a-task-is-edited-in-its-own-row-of-the-list.md); amends [0042](0042-the-new-task-input-captures-the-mouse-for-its-date-buttons.md) §2 and §4, [0043](0043-the-new-task-input-offers-the-project-labels-as-toggles.md) §4, [0044](0044-the-new-task-input-opens-the-labels-popup-from-a-more-button.md) §3 and [0130](0130-every-footer-input-takes-the-mouse.md) §1, §2 and §4
- Date: 2026-12-12

## Context

The input of a new task sits in the footer, which takes at most a third of the screen and five rows. The text gets the rows first and the buttons of the dates and the labels only what is left ([0042](0042-the-new-task-input-captures-the-mouse-for-its-date-buttons.md) §4, [0043](0043-the-new-task-input-offers-the-project-labels-as-toggles.md) §4): a long title leaves no room for them, and with no room for all the dates there are no buttons at all. The new task also has no place on the screen until it is saved, when it jumps into its section. The decision is about top-level tasks; the input of a subtask stays in the footer for now.

## Decision

1. **`a` in the list opens a draft row**: a task row, with the check and the project in the views that mix them ([0076](0076-automatic-marks-are-text-and-the-project-leads-the-title.md)), which holds the text being typed, and under it the buttons of the dates and the labels, aligned under the title as the pills of a task are. It grows with the text, wrapped under its first line, and the list scrolls to keep it in sight, with its cursor. The text takes the rows the buttons leave, up to the height of the list, and the buttons take at most four rows. If the dates do not all fit in the list, there are no buttons, as before.
2. **It is drawn where the task will appear.** `ListView::draft_slot` works it out from the rows at every frame and nothing keeps it, so a reload that moves the rows moves it:
   - a task with no date goes first of its project in "No date", which `Grouped::sort` reverses (the server puts the new task last in its project), so in the views of every project it goes before the first task of a project that is not greater than its own;
   - one due today (the Today view) goes after the last task of its project in "Today", which keeps the server's order;
   - with its section folded, under its header;
   - with no section yet, where the section would go, before the first header with a greater key. **There is no header until the task is saved**, which is when it appears;
   - where the view will not show the task (Upcoming, the factory, a search or a label filter), at the end of the open part, before the first section of completed tasks.
3. **The draft is not a row.** The rows, the selection and the folding keep indexing the list's rows, which `check_rows` compares with a fresh build. The view puts the draft among the items it draws, with its gap before it in the comfortable density, and the list follows it instead of the selection while it is open. It has the selection's background and bar, and no line of it belongs to a row: a click on it is a click on the input.
4. **The input is still the modal.** `Modal::Input` and `Modal::AddLabels` of an `InputKind::Add` with no parent hold the text, the focus and the labels as before, and `esc`, `enter` and the saving are as they were. Under the labels popup ([0044](0044-the-new-task-input-opens-the-labels-popup-from-a-more-button.md) §3) the draft stays in the list, and the popup darkens it with the rest. `FrameMap::input_area`, `add_chips` and the cursor come from the list for this input, and the mouse is as in [0130](0130-every-footer-input-takes-the-mouse.md) §1 and §2: a press on the text puts the cursor there and one on a button does what `space` does.
5. **Nothing is darkened while the draft is typed** (`Modal::dims_main`, which is `is_footer_input` but for this input). The draft is in the list, which stays in sight with the other panels, as with the search ([0130](0130-every-footer-input-takes-the-mouse.md) §4). The keys are still held: `is_footer_input` routes the mouse as before.
6. **The footer says the keys and the count.** While the draft is open the footer shows the explanation of its keys, named for the buttons the list drew (it names the dates and the labels only when they are on screen), and the characters used of the title (`n/230`, in the danger colour over the limit), or else the error or the wait of a save, in one or two rows so that the list keeps its room.

## Consequences

- The buttons no longer depend on the footer's cap, and the list can hold a long title.
- The draft is drawn after the list's rows are laid out, so its height changes the scroll of the list with every line typed.
- A frame with no room for the dates has a hint that says `tab dates` only when they are drawn: the footer is worded after the list is drawn.
- The input of a subtask keeps its place in the footer, with the old rules, until it has a draft of its own in the open task.

## Alternatives considered

- **At the end of the open part of the list.** Simpler, but the task jumps to its section when saved, and the draft says nothing about where it goes.
- **Under the selection.** The server has no position to create a task at, so the draft would not be where the task lands.
- **A header for a section that does not exist yet.** A header with a count of zero for a task not saved is a promise the list may not keep (a failed save, a search that hides it).
- **Darkening the rest of the screen**, as the footer's inputs do: it would darken the draft too, which is the thing being typed.
