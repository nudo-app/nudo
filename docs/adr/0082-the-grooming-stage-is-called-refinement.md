# 0082. The grooming stage is called refinement

- Status: Accepted; amends [0072](0072-a-task-has-a-stage.md), [0073](0073-the-theme-says-which-stages-blink.md) and [0081](0081-the-open-stage-hands-a-task-to-agents.md); amended by [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md)
- Date: 2026-12-06

## Context

The `grooming` stage showed in the Spanish catalog as "en grooming", untranslated, and the word is jargon in every language. A first rename to "por refinar" sounded like something that will happen, while the stage is happening right now.

## Decision

1. **The stage value is `refinement`** (`Stage::Refinement`, `"refinement"` on the wire, in the database, in `--stage refinement` and in the `stages.refinement` key of a theme). It is English and the same everywhere, like `on-review`.
2. **The visible label is separate from the value** and means "being prepared right now": `refining` in English, `preparando` in Spanish, and the equivalent in each catalog. Every label stays short, as it goes in every row's pill.
3. **A migration rewrites the stored values**: `V12__stage_refinement.sql` turns `grooming` into `refinement`, deleted tasks included and `updated_at` untouched. A backup from before restores and migrates when the database is opened.
4. **There is no `grooming` alias.** A theme that sets `stages.grooming` stops loading with serde's unknown-field error, and `--stage grooming` is refused by the CLI.
5. **A filter by an unknown stage is an error** (`400 invalid`), not an empty list: an old client or any HTTP client that still asks for `grooming` is told so. A client that predates this record reads `refinement` as `unknown`, as 0072 point 3 says.
6. **`API_VERSION` does not change**, with the same criterion as [0081](0081-the-open-stage-hands-a-task-to-agents.md): no route or field changes.
7. **Three occurrences of the old word stay on purpose**, as they record what was true when they were written: the body of the accepted ADRs 0072, 0073 and 0081 (they are immutable except their Status line), `V11__task_stage.sql` (an applied migration is never edited) and the `WHERE stage = 'grooming'` of V12. Everything else, code, catalogs, docs and tests, says `refinement`.
8. **`tui-error-open-in-stage` is reworded** to quote the stage, as "Está en preparando" does not read: "Its stage is “{ $stage }”: ...".

## Consequences

- `nudod` and the CLI are deployed together. The user's skills outside the repo must switch `--stage grooming` to `--stage refinement` right after.
- When stages become configurable per project, the default one is called `refinement`.

## Alternatives considered

- **Keep `grooming` as the value and translate only the label.** The word would stay in the CLI, the wire and the database.
- **Accept `grooming` as an alias.** The user decided against it: one name, and a clear error for the old one.
