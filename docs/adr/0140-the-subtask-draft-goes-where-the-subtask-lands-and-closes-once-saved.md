# 0140. The subtask draft goes where the subtask lands and closes once saved

- Status: Accepted, amended by [0143](0143-a-on-a-subtask-in-the-list-adds-a-sibling.md); amends [0139](0139-the-new-subtask-is-typed-in-a-draft-row-of-the-detail.md) §1 and §4
- Date: 2026-12-12

## Context

[0139](0139-the-new-subtask-is-typed-in-a-draft-row-of-the-detail.md) drew the draft of a new subtask after the last subtask of the detail, and kept it open and empty after saving. But the server gives a new subtask the last position among its siblings (`next_position`), and the detail shows the open subtasks by position and then the completed ones, most recent first. The new subtask therefore shows after the last open one and before the first completed one, not at the end: with only completed subtasks it shows first, while the draft was at the bottom. And the draft that stayed open after Enter was no longer the draft of anything the user had asked for.

## Decision

1. **The draft goes where the new subtask will land:** after the last open subtask and before the completed ones; at the top when there are no open ones. The server's order does not change. In the comfortable density the draft has its gap before it and a faint rule after it, when something follows. This amends 0139 §1.
2. **Enter always closes the draft,** the subtask's too (`take_added` closes every `InputKind::Add`). When the reload arrives the new subtask is highlighted and brought into view, as a new task of the list is. If the write fails, the draft reopens with its text (`restore_added`), as in the list. This amends 0139 §4.
3. **The footer's hints are the task's** (`tui-prompt-add-hint`, `-dates-hint`, `-labels-hint`): "enter adds another" is no longer true, so the subtask-specific hints are removed.

The list of top-level tasks and its draft (0138) do not change.

## Consequences

- Adding several subtasks takes an `a` for each.
- The draft is not always the last row of the section, so the lines after it (the completed subtasks) are laid out after the draft.

## Alternatives considered

- **Letting the client choose the position of the new subtask, or having the server put new ones first.** `NewTask` has no position, and changing the server's order would change the CLI's too; it would need its own decision.
- **Keeping the draft at the end and highlighting nothing.** It would keep showing the input where the subtask does not appear.
