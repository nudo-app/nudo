# 0081. The `open` stage hands a task to agents

- Status: Accepted; amends [0072](0072-a-task-has-a-stage.md) and [0073](0073-the-theme-says-which-stages-blink.md); amended by [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md), [0135](0135-the-open-stages-visible-name-is-translated.md), [0082](0082-the-grooming-stage-is-called-refinement.md) and [0083](0083-o-sends-a-ready-task-back-to-open.md)
- Date: 2026-12-06

## Context

[0072](0072-a-task-has-a-stage.md) made the stages the way agents tell where a task is, and left `groomed` as a label that says there is a plan. What tells an agent that it may start on a task is then a label too, with a meaning that only the skills know. Stages are handled by agents, but this one signal comes from the user: it is how they hand a task over.

## Decision

1. **A new stage, `open`** (`Stage::Open`, `"open"` on the wire, in the database and in `--stage open`). It is the user's: setting it gives agents the green light on the task. `grooming` is the next one, where an agent is grooming it. It needs no migration (the column has no `CHECK`, [0072](0072-a-task-has-a-stage.md) point 3) and no `API_VERSION` bump ([0051](0051-nudod-publishes-an-api-version.md) only counts routes and fields): a server that does not know it refuses to write it.
2. **The TUI sets and clears it with `o`**, on the open or highlighted task: with no stage it becomes `open`, and `open` goes back to no stage. In any other stage, `needs-input` included, or on a completed task, it warns in the footer and writes nothing. The change is not in the `u` history: `o` itself takes it back.
3. **The CLI accepts it** in `add`, `edit` and `ls` with `--stage open`.
4. **The sentence of 0072 point 5 about `groomed` no longer holds.** What a label means is not nudo's call; the stage says whether agents may take the task.
5. **Colours.** The mark is cyan (87 dark, 30 light) and does not blink; in `mono` it is grey. This adds to the colours of point 6 of 0073. (Its colour is the tone `blue` now: [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md).)
6. **A theme with no `extends` needs `stages.open`**, as every stage must have a style: one written before this record stops loading until it adds it.
7. **The visible name is `open`** in the 8 catalogs, untranslated, as `CI` is. (Replaced by [0135](0135-the-open-stages-visible-name-is-translated.md): it is translated.)

## Consequences

- The skills that use the `groomed` label change in their own task; until then they keep working.
- The app does not show stages and does not change. Its generated types gain the value.
- When stages become configurable per project, `open` is a reserved one, and its colour here is provisional.

## Alternatives considered

- **Keep `groomed` as the green light.** It leaves the agents' trigger in a label that any client can set or lose.
- **Let `o` act in `needs-input`.** The user decided it is unnecessary: the answer goes in a comment.
