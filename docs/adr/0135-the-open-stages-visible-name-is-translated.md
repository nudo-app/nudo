# 0135. The `open` stage's visible name is translated

- Status: Accepted; amends [0081](0081-the-open-stage-hands-a-task-to-agents.md)
- Date: 2026-12-12

## Context

[0081](0081-the-open-stage-hands-a-task-to-agents.md) point 7 kept the visible name of `open` in English in the 8 catalogs, "as `CI` is". In the Spanish TUI the panel's section then reads "open" while the other stages read "lista", "en curso" or "en revisión", and it looks like a bug. Several TUI messages also name stages by their id (`needs-input`, `open`, `ready`) inside translated sentences.

## Decision

1. **`stage-open` is translated** in the 7 non-English catalogs (es "abierta", pt-BR "aberta", fr "ouverte", de "offen", ru "открыта", ja "オープン", zh-Hans "开放"); English stays "open". This replaces point 7 of 0081.
2. **TUI messages name stages by their translated name**, as the stage list does: `tui-stage-open-set`, `tui-stage-open-set-issue`, `tui-stage-needs-input-set`, `tui-comment-added-ready`, `tui-factory-about` and `tui-error-open-in-stage`.
3. **The Factory tab's counter** of a stage's open tasks uses `tui-count-open` ("3 pendientes"), like the other open-task counters, so `tui-factory-open` is removed from the catalogs.
4. **Unchanged:** the `open` id in `--stage open`, in `--json` and in the skills, and the CLI messages that name the id because it is what `--stage` takes. A project that gave the stage its own name keeps showing that name ([0072](0072-a-task-has-a-stage.md)).

## Consequences

- A test requires every catalog but English to translate `stage-open`.
- A language added later must translate it too.

## Alternatives considered

- **Keep `open` in English.** It is the status quo and reads as an untranslated string.
- **Keep the Factory counter as "abiertas".** The user chose "pendientes", the word of the other counters.
