# 0142. Waiting is dimmed and never a stage colour

- Status: Accepted; amends [0076](0076-automatic-marks-are-text-and-the-project-leads-the-title.md) §2
- Date: 2026-12-12

## Context

[0076](0076-automatic-marks-are-text-and-the-project-leads-the-title.md) §2 fixed the `waiting` pill (a task with an open dependency) in the warning colour. The "in progress" stage is the `warning` tone, so in the list the two shared a colour and could not be told apart at a glance.

## Decision

1. **`waiting` is drawn in the dim colour** (`Theme::dim_color`, the grey of the section headers), both the pill of the list and of the detail's header and the "waiting" label of the detail's dependencies, like the other labels. This amends 0076 §2, which said the warning colour.
2. **An automatic mark that is not a stage does not use a tone colour.** A stage can be any tone, so a mark that shares one reads as that stage.
3. **No new theme role.** No tone of the bundled themes is grey, and a role would not stop a user from giving a stage a grey hex. A test pins that `dim` matches no tone in the bundled themes.

## Consequences

- `FieldCell::label_style` had no other user and is removed: every label is dim.
- Validating user stage colours or user themes against `dim` is not done; the `⏸` mark still sets `waiting` apart from a stage's mark.
- The yellow of "today" and the factory button are not touched.
