# 0119. Today, Upcoming and All open every project's dashboard

- Status: Accepted; amended by [0123](0123-every-projects-dashboard-shows-the-stats-of-every-project.md) and [0168](0168-the-dashboard-has-no-about-tab.md); amends [0118](0118-the-dashboard-gear-shows-in-every-view.md)
- Date: 2026-12-11

## Context

[0118](0118-the-dashboard-gear-shows-in-every-view.md) §2 opens, from Today, Upcoming and All, the dashboard of the home project, or of the inbox without one. Those views show every project, but the dashboard they open is titled with one of them and its Labels and Factory tabs edit it: from All, the gear opened `nudo`.

## Decision

1. **A dashboard has a scope** (`DashboardScope`): a project, from its view, or every project, from Today, Upcoming and All. `App::dashboard_target` goes: the view decides the scope alone, with no home project or inbox to fall back on.
2. **Every project's dashboard is titled as the All view**, with no path and no git mark.
3. **It shows only the tabs that are not of one project** (`DashboardTab::GLOBAL`): Settings and About. Labels and Factory edit a project, and Stats counts one until the server can give the completions of every project. `tab`, `⇧tab`, the number keys and the clicks go through those tabs only.
4. **The tab chosen last is kept.** One that the scope has not, such as Factory, shows the scope's first tab instead, and the project's dashboard opens on it again.
5. **The gear shows in every view**, since every view has a dashboard (0118 §3 no longer applies).

## Consequences

- The home project's dashboard opens only from its own view.
- The Stats tab of every project's dashboard comes with a server route that gives the completions of every project together, in a task of its own.

## Alternatives considered

- **Keep Labels and Factory with a notice** that they belong to a project's dashboard. Discarded: tabs that can only say they do nothing.
- **Keep them on the home project** with the All title. Discarded: a title and tabs about different things.
