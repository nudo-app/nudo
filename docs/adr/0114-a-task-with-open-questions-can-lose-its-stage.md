# 0114. A task with open questions can lose its stage

- Status: Accepted; amends [0083](0083-o-sends-a-ready-task-back-to-open.md) and [0103](0103-a-question-holds-its-task-in-needs-input.md); amended by [0136](0136-closing-the-last-open-question-sends-the-task-to-open.md)
- Date: 2026-12-11

## Context

A task in `needs-input` could not leave the factory ([0103](0103-a-question-holds-its-task-in-needs-input.md), point 4): the server refused any other stage, `null` included, while a question was open, and the TUI's `o` did nothing there ([0083](0083-o-sends-a-ready-task-back-to-open.md)). When the answer is complex and the user wants to leave it for later, the only way out was completing the task.

## Decision

A task without a stage is treated like a completed one: it can hold open questions without effect (it is parked).

**Invariant:** a live, uncompleted task *with a stage* that has open questions is in `needs-input`. A task without a stage is outside the rule.

1. **Changing the stage** of a task with open questions to `null` is allowed (it amends 0103, point 4); to `needs-input` too. Any other stage is still refused with `409 open_questions`. The questions stay open and the ⁇ mark stays visible.
2. **`hold_for_questions` runs only when an open question appears**, so a note, an answer or deleting a note never moves a parked task (closing the last open question of a `needs-input` task moves it to `open`, [0136](0136-closing-the-last-open-question-sends-the-task-to-open.md)). Creating a question on a task without a stage moves it to `needs-input`; deleting an answer (the task has more open questions than before) does as well (amends 0103, point 6). Reopening a completed task with open questions still takes it to `needs-input`.
3. **`o` in the TUI** (amends 0083, point 2): in `needs-input` it clears the stage, with or without open questions; on a task without a stage and with open questions it sends it to `needs-input`, not to `open`. The footer then says the task is back in `needs-input`.
4. No API changes and no `API_VERSION` bump.

## Consequences

- `nudo ls --stage needs-input` does not list parked tasks; `nudo ls` and the TUI still mark them with ⁇.
- `/grooming` and `/factory` filter by stage, so they do not pick up parked tasks.
- A TUI with stale data that sends `open` to a task with a new question gets the usual `open_questions` error in the footer.

## Alternatives considered

- **Withdrawing the questions when parking.** Discarded: the user would lose the mark that the task awaits their answer.
- **Remembering the stage before `needs-input`.** Out of scope: the TUI and the server do not keep it.
