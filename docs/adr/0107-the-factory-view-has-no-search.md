# 0107. The factory view has no search

- Status: Accepted; amends [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md)
- Date: 2026-12-11

## Context

[0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) kept the label filter and the search in the factory view, since both still apply. A search there shows its results flat, without the stage headers ([0097](0097-the-list-has-a-factory-view-grouped-by-stage.md), point 5): it leaves the factory view without switching it off, so the view no longer answers what each stage holds. The label filter keeps the sections and narrows their counters, which is what the view is for: what is in flight for one area or kind of task.

## Decision

1. **No search while the view is on.** The search button is not drawn on the list's top border, `s` and `/` do nothing and the footer does not offer them. The label filter stays.
2. **Turning the view on ends the search under way.** Otherwise it would go on narrowing the list with nothing on screen to clear it.
3. Switched off, the list has its search back as before.

## Consequences

- Point 5 of 0097 no longer applies: there are no search results in the factory view.
- Finding a task by text means switching the view off first.

## Alternatives considered

- **Keep the search, with the stage headers over its results.** The results come from the server, completed tasks among them, and do not map onto the sections and their counters.
- **Hide the label filter too.** It keeps the sections, and a filter set before turning the view on would then narrow the list unseen or be dropped.
