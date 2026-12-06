# 0083. `o` sends a ready task back to open

- Status: Accepted; amends [0081](0081-the-open-stage-hands-a-task-to-agents.md)
- Date: 2026-12-06

## Context

Point 2 of [0081](0081-the-open-stage-hands-a-task-to-agents.md) lets `o` toggle only between no stage and `open`. A `ready` task whose plan the user changes with a comment could not be sent back to `open` from the TUI. While it stays `ready`, a sync that turns ready tasks into forge issues can publish it with the old plan.

## Decision

1. **`o` on a `ready` task moves it to `open`.** From `open`, `o` still clears the stage: it does not go back to `ready`, as `o` has no memory and the change is not in `u`. Going back to `ready` is up to the next refinement or `nudo edit --stage ready`.
2. **Only `ready` is added.** `wip`, `on-review`, `ci`, `needs-input` and `refinement` keep warning in the footer and writing nothing, as does a completed task.
3. **A linked issue does not block.** When a `ready` task goes to `open` and has an issue link whose state is `open` or unknown, the footer names it (`issues/588`) and the write goes ahead.
4. **Adding a comment to a `ready` task suggests `o` in the footer.** There is no dialog. Editing a comment does not suggest it.
5. **The TUI does not touch labels.**

## Consequences

- `Effect::SetStage` carries the reference of the open linked issue and `Effect::AddComment` whether the task is `ready`, as the footer is set from the effect's feedback, and only the main thread knows both.
- `tui-error-open-in-stage` now says that a ready task can be toggled too.

## Alternatives considered

- **A confirmation dialog when commenting on a `ready` task:** rejected, it interrupts writing a comment; a footer hint is enough.
- **Going back from `open` to `ready` with `o`:** rejected, it needs the TUI to remember the previous stage.
