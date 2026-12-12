# 0131. The factory view's completed section follows `c`

- Status: Accepted; amends [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) and [0099](0099-a-completed-task-keeps-the-stage-it-had.md)
- Date: 2026-12-12

## Context

[0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) kept the completed filter out of the factory view, and [0099](0099-a-completed-task-keeps-the-stage-it-had.md) gave the view a "Completed" section fixed to today and yesterday, whatever `c` said, as the TUI loaded no older tasks there. In practice `c` did nothing in the factory, and its button and the filter in the header were gone, which made the view behave differently from every other one.

## Decision

1. **One filter.** The factory's completed section follows the same `c` filter as the usual view, a single field shared by both: today, today and yesterday, all, or hidden. `f` keeps it.
2. **Hidden.** With "hidden" the factory has no completed section at all.
3. **All.** With "all" the factory loads and pages older completed tasks, as the usual view does.
4. **Still the factory's own.** Only the tasks completed from a work stage count ([0099](0099-a-completed-task-keeps-the-stage-it-had.md), point 3). The section is still one, the most recent first.
5. **Button and header.** The completed button on the list's top border and the completed-filter piece of the header show in the factory too. The search button still does not ([0107](0107-the-factory-view-has-no-search.md)).

## Consequences

- 0097 point 3 (no completed-filter buttons in the factory) and point 6 (older completed tasks never paged in) are amended, and so is 0099 point 4 (the fixed window of today and yesterday). The rest of 0097 holds.
- With "all", a page of older tasks may bring nothing the factory shows; the next one is asked for on moving, until none is left.
- The factory's completed section has no "+N more" count: the count of older tasks covers every completed task, not only those finished in the factory.

## Alternatives considered

- Keeping the fixed window: the key and button the user sees in every other view would stay dead here.
- A separate filter for the factory: more state, and two filters that can disagree when `f` is pressed.
