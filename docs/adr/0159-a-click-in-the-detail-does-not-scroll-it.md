# 0159. A click in the detail does not scroll it

- Status: Accepted; amends [0036](0036-tui-wheel-scrolls-and-click-selects.md)
- Date: 2026-12-14

## Context

[0036](0036-tui-wheel-scrolls-and-click-selects.md) §3 says a click on the list selects without moving what is on screen, because what was clicked is already in sight. The detail did not follow it: a click on the option of a question, on its send button, on a comment's buttons or on a dependency highlighted the comment and turned on `reveal`, which on the next frame places a comment taller than the panel from its header. Picking an option at the end of a long question threw the options out of sight, so the reader could not tell whether the pick had registered. The keyboard was not affected: digits and `enter` pick and send without highlighting.

## Decision

1. **A click in the detail highlights without scrolling.** A click on a button among the comments (answer option, send, edit, delete, reply, delete dependency) and a click on a comment or a dependency highlight it and leave the scroll where it is (`Detail::highlight_in_sight`).
2. **The keyboard still reveals.** `up` and `down` highlight a comment and bring it into sight from its first line, as before.
3. **Subtasks do not change.** A click on a subtask keeps revealing it, so the half lines of the comfortable density stay as they are.

## Consequences

- Picking an option of a question taller than the panel keeps the options in view with the pick marked.
- A digit that picks an option that is out of view still does not scroll to it; that is left as it is.

## Alternatives considered

- **Make `reveal` keep the scroll when the comment is taller than the panel.** It would also change how `up` and `down` walk through a tall comment, which is not what is wrong.
