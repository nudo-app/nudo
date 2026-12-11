# 0072. A task has a stage

- Status: Accepted; amends [0038](0038-remote-links-named-by-the-forge.md); amended by [0073](0073-the-theme-says-which-stages-blink.md); amended by [0074](0074-automatic-pills-are-square-and-a-task-shows-its-stage-as-one.md); amended by [0081](0081-the-open-stage-hands-a-task-to-agents.md); amended by [0082](0082-the-grooming-stage-is-called-refinement.md); amended by [0099](0099-a-completed-task-keeps-the-stage-it-had.md); amended by [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md); amended by [0103](0103-a-question-holds-its-task-in-needs-input.md)
- Date: 2026-12-03

## Context

Agents and skills that work on tasks tell where a task is with labels: `wip` while it is implemented, `on-review` while it is reviewed, `blocked` when it waits for an answer. A label is a workaround for that: a task can carry several at once, any of them can be left behind when the work ends, and a client cannot tell them from the labels that classify a task.

Point 13 of [0038](0038-remote-links-named-by-the-forge.md) leaves "in progress" as a state of a task to come before the first transport. It is the same need: the state of the work, not a classification.

## Decision

1. **A task has an optional `stage`**, one at a time: `grooming`, `ready`, `wip`, `on-review`, `ci` or `needs-input`, written in kebab-case. `None` is no stage. The field is `stage`, not `status`, because `status` is already the open/completed filter (`TaskFilter::status`). The stage replaces the "in progress" state of point 13 of 0038: `wip` is it. Start and stop times are not recorded.
2. **`Stage` is an open enum**, like `LinkKind`: `#[serde(other)] Unknown` reads a stage this build does not know, with `x-nudo-unknown = "unknown"` for the generated Dart types ([0067](0067-the-dart-wire-types-are-generated-from-nudo-core.md)). It lives in `nudo_core::model::stage`. `Stage::blink()` says how a client animates it: `wip` and `on-review` swap, `grooming` and `ci` pulse, the others do not.
3. **The column is `stage TEXT` with no `CHECK`** (`V11__task_stage.sql`): a new stage would otherwise need a table rebuild. The store refuses to write `Unknown` (400 `invalid`) and reads any text it does not know as `Unknown`.
4. **Completing clears the stage in the same write**, in all three places that complete a task: `complete_task`, `complete_task_at` and a completion that comes from a forge ([0038](0038-remote-links-named-by-the-forge.md), point 6). Reopening does not restore it, and setting a stage on a completed task is `Invalid`.
5. **The stage is independent of `blocked`**, which dependencies derive ([0059](0059-tasks-depend-on-other-tasks-and-blocked-is-derived.md)): that one means "waits for another task", clears itself and coexists with any stage. `triage` is `grooming`, and the `blocked` label is `needs-input`; neither is a stage of its own. `groomed` stays a label: it says there is a plan.
6. **Wire.** `Task::stage` is always sent (`null` when none) and is `#[serde(default)]`; `NewTask::stage`, `TaskPatch::stage` (absent leaves it alone, `null` clears it) and `TaskFilter::stage` carry it. It is **API level 5** (`API_VERSION_STAGES`, [0051](0051-nudod-publishes-an-api-version.md)).
7. **Colours and blinking.** Colours come from the theme, and `wip` is blue by default. Blinking is fixed per stage in code and can be turned off with `tui.blink`, on by default. Both belong to the TUI, which a later change builds.

## Consequences

- The CLI, the TUI and the app learn the stage in later changes; until then the field travels and nothing sets it.
- Backups are database snapshots, so the stage goes in with them. `/events` does not change: a new stage is a `task_updated`.
- There is no tool that turns the status labels already in use into stages.
- Labels coming from a forge do not become stages.

## Alternatives considered

- **Keep the status labels.** They are many-valued and survive the work they describe.
- **A `CHECK` on the column.** Every new stage would rebuild `tasks`.
- **`blocked` as a stage.** It would duplicate the derived `blocked` of dependencies, which clears itself.
