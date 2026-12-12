# 0136. Closing the last open question sends the task to `open`

- Status: Accepted; amends [0103](0103-a-question-holds-its-task-in-needs-input.md) and [0114](0114-a-task-with-open-questions-can-lose-its-stage.md)
- Date: 2026-12-12

## Context

A question holds its task in `needs-input` ([0103](0103-a-question-holds-its-task-in-needs-input.md)), and answering it did not move the task: leaving stayed manual. The result is that the `needs-input` list keeps tasks whose questions are all answered, so it does not show what is still waiting for an answer, and someone has to move each task by hand for `/grooming` to pick it up again.

## Decision

**Rule:** when a write leaves a task in `needs-input`, not completed, with no open question after it had at least one before, the task moves to `open`, with `stage_entered_at` and `updated_at` set to now. The writes that count are an answer (a comment with `reply_to`), a withdrawal and the deletion of a question. It goes to `open` and not to the stage before, which is not stored: `open` is the green light, mandatory in every project, and the answers are there for whoever picks the task up.

1. **Answering** (amends 0103, point 4): the reply that closes the last open question of a `needs-input` task sends it to `open`. If other questions stay open, nothing moves. An agent's answer counts the same.
2. **Deleting a comment** (amends 0103, point 6): deleting the last open question moves the task to `open` too. Deleting an answer still brings it back to `needs-input`, as before.
3. **Withdrawing** (amends 0103, point 8): withdrawing the last open question moves the task to `open`; the withdrawal runs in one transaction with the move. A question that is already closed still writes nothing.
4. **What does not move.** A parked task (no stage) and a completed one stay as they are (0114, point 2); so does a `needs-input` task that had no open question before the write, and a loose comment without `reply_to`, since the server cannot tell that it answers something: the question is withdrawn instead.
5. **The TUI** (the footer) says "Reply sent: no questions left, the task goes back to open" when an answer sent with a button or a digit closes the last open question. The CLI does not change: `nudo show` already shows the stage, and `task_updated` carries it to the TUI and to `nudo watch`.
6. No API changes and no `API_VERSION` bump.

## Consequences

- `nudo ls --stage needs-input` lists only tasks that still wait for an answer.
- A question asked during `in-progress` sends the task back to `open` once answered, and through grooming again with its plan.
- A client that does not know the rule sees the stage change in `task_updated`, as with any other move.

## Alternatives considered

- **Remembering the stage before `needs-input`.** Out of scope: nothing stores it, and `open` is the right place for a task that has just been answered.
- **Detecting on the server that a loose comment answers a question.** Out of scope: it would be a guess; an explicit `reply_to` or a withdrawal is enough.
