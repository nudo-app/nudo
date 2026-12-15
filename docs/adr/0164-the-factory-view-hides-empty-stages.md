# 0164. The factory view hides empty stages

- Status: Accepted; amends [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md)
- Date: 2026-12-15

## Context

[0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) made every stage a section, with a count of 0 when it held nothing, and rejected hiding the empty ones so that the view had a stable shape. With a flow of six or more stages, most of them are empty most of the time: they take rows and add nothing.

## Decision

1. **A stage has a section only while some task shown is in it.** The count is taken after the label filter ([0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) §4), so a stage the filter leaves at 0 is hidden too. When a stage has tasks again its section comes back in its usual position, which comes from the stage's place in the flow, not from being there. A folded stage that empties comes back folded.
2. **Completed stays.** Its section is always there, even empty, unless `c` is on "hidden", which removes it as before ([0131](0131-the-factory-views-completed-section-follows-c.md)).
3. **The headers always show.** The list drops the header of a lone section; in the factory view it does not, so a single stage keeps its name and Completed alone keeps its title.
4. **An empty factory has its own text.** With `c` on "hidden" and no task in any stage there are no rows. The list then says "Nothing in the factory." instead of "Nothing here. Press a to add a task.", since the factory adds no tasks ([0157](0157-the-factory-view-adds-no-tasks.md)).

## Consequences

- The sections of the view change as tasks move between stages, and so do the rows below them.
- The Factory tab of the dashboard and the other views are not touched: the dashboard still lists every stage.

## Alternatives considered

- **Keep the empty stages.** What 0097 chose; the cost is the room they take.
- **Hide Completed when empty.** The user wants it always visible, as the place where finished work lands.
