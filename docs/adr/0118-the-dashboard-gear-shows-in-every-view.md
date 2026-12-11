# 0118. The dashboard gear shows in every view

- Status: Accepted; amends [0085](0085-the-dashboard-takes-clicks-on-its-own-buttons.md) and [0098](0098-the-list-s-buttons-and-the-stage-marks-are-quieter.md); amended by [0119](0119-today-upcoming-and-all-open-every-projects-dashboard.md)
- Date: 2026-12-11

## Context

[0085](0085-the-dashboard-takes-clicks-on-its-own-buttons.md) §3 and [0098](0098-the-list-s-buttons-and-the-stage-marks-are-quieter.md) §7 show the header's gear only in a project's view. The dashboard key already works in Today, Upcoming and All: it opens the home project's dashboard or, with no home project, the inbox's. The key reached the dashboard but there was no gear to click.

## Decision

1. **The gear shows in every view** that has a dashboard to open, with the list on screen or not as before (0098 §7).
2. **It opens what the key opens.** `App::dashboard_target` is the one place that says which project: the view's project, else the home project, else the inbox. The key (`open_dashboard`) and the header both use it.
3. **With no project to open, the gear is not drawn.** That is a view that is not a project, with neither a home project nor an inbox.

## Consequences

- Clicks and the `frame_map` need no change: the header places the button generically.
- Which project the key opens does not change.
- In the smart views the gear does not say which project it opens; the dashboard's title does.

## Alternatives considered

- **Keep the gear in project views only.** Discarded: the key worked elsewhere, so the button was missing, not the feature.
