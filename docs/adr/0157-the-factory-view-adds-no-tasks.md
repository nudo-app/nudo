# 0157. The factory view adds no tasks

- Status: Accepted; amends [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md)
- Date: 2026-12-14

## Context

[0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) groups the list by stage. With the view on, `a` still opened the draft of a new task, and it appeared at the end of the stage sections, right before "Completed". The view has no place for it: a new task has no stage, so the view would hide it as soon as it was saved.

## Decision

1. **No new task from the list.** With the factory view on and the focus on the list, `a` does nothing and shows no message, like search ([0107](0107-the-factory-view-has-no-search.md)). The footer stops offering `a` there; the `?` help stays the full reference and does not change.
2. **Subtasks from an open detail stay.** The draft goes in the detail, under the open task, so it does not depend on the sections.
3. Switched off, the list adds tasks as before.

## Consequences

- Adding a task while the factory view is on means switching it off first.
- The factory panel of the dashboard is not touched: there `a` adds stages.
- Other views where a new task may not be visible (Upcoming, search, a label filter) are not touched either.

## Alternatives considered

- **Show a message saying why.** It would need a new catalog key in every language for a case the footer already makes clear.
- **Open the draft with a default stage.** The view shows tasks that are in a stage; choosing one for the person is not what they asked for, and `a` in a stage section would need its own meaning.
