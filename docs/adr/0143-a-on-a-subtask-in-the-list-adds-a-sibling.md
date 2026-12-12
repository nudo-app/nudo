# 0143. `a` on a subtask in the list adds a sibling

- Status: Accepted; amends [0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md) §2 and §4 and [0140](0140-the-subtask-draft-goes-where-the-subtask-lands-and-closes-once-saved.md) (its last sentence)
- Date: 2026-12-12

## Context

[0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md) made the draft of the list a draft of top-level tasks only, and [0140](0140-the-subtask-draft-goes-where-the-subtask-lands-and-closes-once-saved.md) left the list as it was. So with a subtask selected, `a` opened the draft of a new parent task, in the project of the view and with no parent, which is not what someone looking at a subtask expects. A subtask only hangs under its parent if the parent is in the view, and the draft of a subtask is dropped when the task open in the detail is not its parent.

## Decision

1. **`a` on a subtask in the list, open or completed, creates a sibling:** the same parent and the same project as the subtask, whatever the project of the view. On a parent task, a header or with nothing selected it still creates a parent task; subtasks of the open task are still created from the detail, and `a` with a subtask open in the detail is still an error. This amends 0138 §4 ("no parent").
2. **The draft is drawn where the sibling will land** (`ListView::sibling_draft_slot`), at depth 1 with the tree's elbow: after the last open sibling and before the completed ones, as the server's order and `Grouped` put it; right below the parent when its subtasks are folded. The subtask above it becomes a fork. When the view will not show the task, or the parent is not among its rows (so the subtask is drawn apart from it), the draft goes where a parent would (`draft_slot`), at depth 0. This amends 0138 §2.
3. **In Today the sibling is dated today,** as the parents created there are, or it would not show where the draft is. Elsewhere it has no date.
4. **The input knows which panel draws it** (`InputKind::Add { place: AddPlace }`): the detail drops its draft when the open task is not its parent (0140), and the list's does not, because the list's parent is not the open task. If the parent disappears while typing, the server rejects the save and the text is kept, as with any failure. This amends the last sentence of 0140.

## Consequences

- The draft of the list has a depth, and shows no project at depth 1, as a subtask's row shows none.
- A subtask whose parent is not in the view gets a draft at the top level, like its row.

## Alternatives considered

- **Setting only `parent`.** The draft would have been drawn as a parent and closed on the first reload, as the detail's rule would drop it.
- **Creating the sibling in the detail only.** Leaves the list's `a` doing the one thing nobody wants with a subtask selected.
