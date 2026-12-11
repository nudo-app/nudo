# 0126. The preparing stage is called planning

- Status: Accepted; amends [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md) §3, §4, §5 and §6
- Date: 2026-12-11

## Context

The stage in which an agent refines a task is called `preparing`. The user prefers `planning` ("planeando" in Spanish), which says better what happens there.

## Decision

1. **The id `preparing` becomes `planning`** in the template, in `StageId` and `StageDef` and in the default order (`open`, `needs-input`, `planning`, `ready`, `in-progress`, `on-review`).
2. **`V21__rename_preparing_to_planning.sql`** renames each project's stage (keeping its name, colours, blink and position) and its tasks' `stage` and `completed_from`, deleted tasks included. It touches neither `updated_at` nor `stage_entered_at`: the rename is not an edit nor a stage change (0117). Tasks are updated first, because the collision check looks at `project_stages` before the change.
3. **A project that already has a `planning` stage of its own is left as it is**: `preparing` stays there as a user stage. Renaming it would break the primary key of `project_stages` and `nudod` would not start.
4. **No alias**: `preparing` is refused with `stage_not_in_project`, like `wip` in 0112 §4.
5. **`API_VERSION` does not go up**: the wire does not change shape, a stage id is free text (0112 §1).
6. **The label** is `stage-planning` (en `planning`, es `planeando`, de `in Planung`, fr `en planification`, pt-BR `em planejamento`, ru `в планировании`, ja `計画中`, zh-Hans `规划中`), and the factory flow text says "Planning".

## Consequences

- Old backups are renamed when they are opened, because the migration runs when the database is opened.
- Skills outside the repository that write `--stage preparing` fail once the migration is applied: they have to be updated and deployed together with `nudod`.
- Mixed clients show the other side's id untranslated: a new CLI against an unmigrated server shows `preparing`, an old one against a migrated server shows `planning`. An old client can still create `preparing` as a user stage.
- Servers of API level below 12 imply `planning` in `StageDef::LEGACY`; only a level 11 server had `preparing` without a stage table, and for minutes.

## Alternatives

- A `preparing` alias: discarded by the user.
- Merging the two stages on a collision: mixes two stages the user kept apart.
- Raising `API_VERSION`: nothing in the wire needs it.
