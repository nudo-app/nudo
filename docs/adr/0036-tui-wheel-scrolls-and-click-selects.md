# 0036. The mouse is not the keyboard: the wheel scrolls and the click selects

- Status: Accepted; amended by [0120](0120-j-and-k-reorder-and-only-the-arrows-move.md)
- Date: 2026-11-15

## Context

The wheel sent arrow keys to the panel under the pointer (#540). The same gesture meant three things: in the sidebar it scrolled the views; in the list it moved the selection, and the detail, which follows the selection, opened another task; in the open task it moved the highlight between subtasks and comments, and only scrolled once there was nothing left to highlight. Moving the list's cursor has consequences: `space`, `d`, `e` and `J`/`K` then act on another task, and the task the user was reading leaves the detail.

## Decision

1. **The wheel scrolls the panel under the pointer, and nothing else.** It moves neither the list's selection nor the open task's highlight, and leaves the focus where it is. One notch is `WHEEL_LINES` (3) lines, in the sidebar, the list and the open task alike. The cursor moves with keys and clicks.
2. **The list scrolls in two ways.** Following the selection, as before: each frame scrolls it as little as it takes to keep the selected row in sight. Free (`Scroll::list_free`): it stays where the mouse left it, and the frame only keeps it from passing the last screen, where following stops too, so that switching between the two does not jump.
3. **What leaves it free.** The wheel, and a click on a row: the clicked row is in sight already, and keeping the list still is what lets a double click find the same row under the pointer. A reload (an agent's write arriving through `/events`) and a search answered again after a write leave the list as it is; so do folding and unfolding, which come from clicks.
4. **What brings the selection back.** A key that moves it (even one that cannot, as `j` on the last row), `Home` included; a jump to a task (`select_task`: a link, a new task, back to the parent); another view; another label filter or completed filter; and the rows of another search.
5. **The next page of completed tasks** is asked for when the selection or the last row on screen gets close to the end of the list, so scrolling to the end with the wheel loads it too.
6. **In the open task, a highlighted subtask is brought into sight** by the next frame, as a comment or a link was: after the wheel scrolled it away, `↓`/`↑` bring the highlight back first.

## Alternatives

- **The wheel as the arrow keys, as before.** Familiar from the keyboard, but it changes what the keys act on with a gesture that usually means "look further".
- **Scrolling and dragging the selection along to stay on screen.** The selection would still move without the user choosing a row, which is what this decision avoids.
- **A different step per panel.** One number is easier to learn; the scrollbar drag shares the operation (`App::scroll_list`), not the step.

## Consequences

- The selection or the highlight can be off screen while keys still act on it, as in Finder or VS Code. `d` asks and names the task before deleting it, and `u` undoes `space`.
- After scrolling, the first `j`/`k` snaps the list back to the selection; in the open task the first `↓`/`↑` brings the highlight back. `PageUp`/`PageDown` scroll the open task without touching its items.
- The footer still describes the selection, which may be off screen.
- A missed path back to following would leave the selection out of sight after a jump; the tests cover each one listed in point 4.
