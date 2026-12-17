# 0112. A stage is a free id, `refinement` and `wip` are renamed, and `ci` goes

- Status: Accepted; supersedes [0073](0073-the-theme-says-which-stages-blink.md); amends [0072](0072-a-task-has-a-stage.md) §1-3 and §7, [0082](0082-the-grooming-stage-is-called-refinement.md) §1, §2, §4 and §5, [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) §2, [0099](0099-a-completed-task-keeps-the-stage-it-had.md) §3 and [0106](0106-blink-and-the-stage-pill-are-not-settings.md) §1; amended by [0126](0126-the-preparing-stage-is-called-planning.md), [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md) and [2026-12-17-open-is-always-the-first-stage](2026-12-17-open-is-always-the-first-stage.md) (§2)
- Date: 2026-12-11

## Context

The stages were a closed enum in code, in a fixed order, and every new one meant a release of the server, the CLI, the TUI and the app. The next step is for each project to configure its own stages (name, colour, blinking and position), which needs a stage to be a free id. This record is the first step: the type and the renames. The per-project table, its API and validation come in the following changes, and 0073 keeps ruling the code until the TUI part applies the rest.

Seen in use, `refinement` and `wip` are jargon that the catalogs translate away, and `ci` is a stage that nothing in the factory sets: a pull request in review is `on-review` whether or not its checks have run.

## Decision

1. **A stage is a `StageId`**, not a variant of an enum: `[a-z0-9]+(-[a-z0-9]+)*`, up to 32 characters, `Copy`, ordered alphabetically. The stages this build knows are constants (`OPEN`, `NEEDS_INPUT`, `PREPARING`, `READY`, `IN_PROGRESS`, `ON_REVIEW`) and `UNKNOWN` is reserved: it is what a text that is not an id reads as, and the store refuses to write it. On the wire, in the database and on the command line it is the text of the id; the wire does not change shape and `API_VERSION` does not go up. A stage id from a newer server that is valid is kept, not read as `unknown`.
2. **`open` and `needs-input` are mandatory**: they always exist, are never deleted and never change id. Otherwise (name, colour, blinking and position) they are like the other stages.
3. **The default order** is `open`, `needs-input`, and then the template `preparing`, `ready`, `in-progress`, `on-review`. `StageId::FLOW` is that list and the one place of that order until each project has its own.
4. **New ids, and `ci` removed.** `refinement` becomes `preparing`, `wip` becomes `in-progress`, and `ci` folds into `on-review`. `V17__rename_stages.sql` rewrites `stage` and `completed_from`, deleted tasks included and `updated_at` untouched. There is no alias on the command line or in the API: `--stage wip` is refused, and the error of the store lists the valid ids, for the skills that still write the old ones.
5. **Names and colours are editable**, per stage and later per project. The English labels are lowercase, like the rest of the catalog: `preparing`, `ready`, `in progress`, `in review` (this amends the label `refining` of 0082 §2). The other catalogs keep their texts under the new keys (`stage-preparing`, `stage-in-progress`; `stage-ci` goes). A stage the catalog has no key for shows as its id. (The colours can follow a tone or a role of the theme: [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md).)
6. **Finished in the factory** (0099 §3) is any stage that is not `open`, `needs-input`, `preparing`, `ready` nor `unknown`, user stages included, so `in-progress`, `on-review` and any stage a project adds.
7. **The theme's `[stages]`** keeps one key per known stage (`open`, `needs_input`, `preparing`, `ready`, `in_progress`, `on_review`). The old keys are read as aliases (`refinement`, `wip`), which amends 0082 §4, and `ci` is read and ignored, so that users' themes do not stop loading. When stages are per project, the colour and the blinking come from the project and this table is ignored. Blinking is a property of each stage, as 0106 §1 left for the factory. (A stage with a tone takes its colour from the theme's `[tones]` instead: [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md).)
8. **A filter by an id that no stage has is an empty list**, not a `400` (amends 0082 §5): only a text that is not an id is refused.
9. **The factory view** (0097 §2) orders its sections by position in the flow, then any other id alphabetically, and `unknown` last; the completed section stays behind.
10. **Which change applies what.** This change is the id, the migration, the renames and the mechanical adaptation of the CLI and the TUI. Per-project stages, `nudo stage` and the Factory tab are later changes, and 0073 and 0106 keep describing the TUI's theme until then.

## Consequences

- The skills outside this repository write `--stage wip` and `--stage refinement`, and the server refuses them as soon as this lands: they change in step with the deployment, and the new CLI is installed on every machine (an old CLI shows `preparing` and `in-progress` as "unknown").
- A client that predates this record reads the new ids as `unknown`, as 0072 §3 says; the Dart type is now a `String`.
- `Task` grows by the 32 bytes of the id; nothing else changes shape.

## Alternatives considered

- **Keep the enum and add variants.** Per-project stages would still need a release for each one.
- **A `String`.** It would be no longer `Copy`, and the TUI keys its sections by stage.
- **Accept the old ids as aliases on write.** One name per stage and a clear error was preferred, as in 0082.
