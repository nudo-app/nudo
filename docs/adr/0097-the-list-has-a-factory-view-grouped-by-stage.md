# 0097. The list has a factory view grouped by stage

- Status: Accepted; builds on [0072](0072-a-task-has-a-stage.md); amended by [0098](0098-the-list-s-buttons-and-the-stage-marks-are-quieter.md), [0099](0099-a-completed-task-keeps-the-stage-it-had.md), [0107](0107-the-factory-view-has-no-search.md) and [0108](0108-the-factory-view-switches-with-f-and-links-are-chosen-with-brackets.md); amended by [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md); amended by [0117](0117-each-stage-is-ordered-by-entry.md); amended by [0128](0128-the-factory-view-shows-only-where-there-is-a-factory.md); amended by [0131](0131-the-factory-views-completed-section-follows-c.md); amended by [0149](0149-a-link-opens-the-linked-task-itself.md); amended by [0157](0157-the-factory-view-adds-no-tasks.md); amended by [0164](0164-the-factory-view-hides-empty-stages.md); amended by [0172](0172-the-factory-button-is-in-the-link-colour-while-the-view-is-on.md)
- Date: 2026-12-08

## Context

[0072](0072-a-task-has-a-stage.md) gave a task a stage, and agents move tasks through them. The list still groups by date, so seeing what each stage holds means reading every row's pill. A view for the work in flight, one section per stage, answers "what is in review?" at a glance.

## Decision

1. **A global toggle.** `v`, or the `⚒` button (U+2692, without U+FE0F) on the list's top border, switches the factory view on and off. It is common to every view and project and combines with the current view: Project shows the project's tasks with a stage, Today and Upcoming still filter by date. The button is the leftmost one, drawn as `⚒ ` (two columns) with and without icons, in the warning color while the view is on. A status line says which view is shown.
2. **One section per stage.** Sections follow `Stage::ALL` (a single list in `nudo_core`, in the order of the flow, until each project configures its own stages), each titled with the stage's name and colored with the theme's color for it. The header always shows. The seven known stages are always there, with a count of 0 when they hold nothing (amended by [0164](0164-the-factory-view-hides-empty-stages.md): a stage with no task is hidden); `Unknown` is added, last, only if some task has it.
3. **Only tasks with a stage.** Completed tasks never show, as completing clears the stage. The completed-filter buttons (the one on the list's border and the filter on the header) are not drawn while the view is on; the label filter and the search stay, as they still apply.
4. **Counters and subtasks.** Counters count what is left after the label filter; folding a section does not change its number. Each subtask goes in its own stage's section and nests under its parent only if the parent is in the same one.
5. **Search stays flat.** A search shows its results as usual, without the stage headers, limited to tasks with a stage.
6. **Loading and pagination.** "Loading…" wins over the headers while the first load is on, and the older completed tasks are never paged in: the view does not list them.
7. **Remembered.** `factory` in `tui.json`, next to `ids`.

## Consequences

- (Amended by [0164](0164-the-factory-view-hides-empty-stages.md): only Completed can be empty.) Empty sections are rows like any other: the selection walks them, and folding one changes only its arrow.
- A task with no stage is not listed while the view is on; it shows again when the view is switched off. (A link to it opens it alone in the detail, [0149](0149-a-link-opens-the-linked-task-itself.md).)
- Per-project configurable stages will replace `Stage::ALL`; kanban columns, hiding the stage pill inside its section and sidebar counters are not part of this.

## Alternatives considered

- **Hide empty stages.** (Taken by [0164](0164-the-factory-view-hides-empty-stages.md).) The sections would move as tasks change stage, and a stage with nothing in it says something too.
- **A view of its own (`5`).** It would not combine with the project and date views.
