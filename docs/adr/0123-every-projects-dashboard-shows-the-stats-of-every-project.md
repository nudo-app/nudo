# 0123. Every project's dashboard shows the stats of every project

- Status: Accepted; amended by [0168](0168-the-dashboard-has-no-about-tab.md); amends [0119](0119-today-upcoming-and-all-open-every-projects-dashboard.md) and extends [0088](0088-a-projects-completions-arrive-in-utc-quarter-hours.md)
- Date: 2026-12-11

## Context

[0119](0119-today-upcoming-and-all-open-every-projects-dashboard.md) §3 left the Stats tab out of the dashboard that Today, Upcoming and All open, "until the server can give the completions of every project". [0088](0088-a-projects-completions-arrive-in-utc-quarter-hours.md) defines only `GET /projects/{id}/completions`.

## Decision

1. **`GET /completions?since=` gives the history of every project together**, with the rules of 0088 §2-§4: UTC quarter hours, completed non-deleted tasks and subtasks, by their last `completed_at`, the inbox included. The answer is a `CompletionHistory`, the same as the project's. It is API level 17 (`API_VERSION_ALL_COMPLETIONS`).
2. **The Stats tab goes back into `DashboardTab::GLOBAL`**: Settings, Stats and About. Labels and Factory stay hidden in it. `tab`, `⇧tab`, `1`-`3` and the clicks go through those three.
3. **The cards count every project.** Today, this week, this month, active days, streak, the heat map and the bars come from the global history. Open is the open tasks loaded of every project, and the overdue count is the sum of each project's `overdue_tasks`; the sidebar's counter (`overdue_count`) does not change.
4. **`StatsState::Unsupported` keeps its scope**, so that a server of level 6-16 says "update nudod" for the stats of every project only, and a project's dashboard opened afterwards asks again.
5. **The query has no index of its own.** `tasks_by_project` starts with the project, so the global query scans `tasks`. With the one-year window the TUI asks for and a personal volume that is acceptable; no migration.

## Consequences

- A server below level 17 shows "The server has no stats; update nudod" in the Stats tab of every project's dashboard.
- The Flutter app does not use the route (0088 §6) and is not touched.

## Alternatives considered

- **Add up in the client, project by project.** Discarded: one request per project on each reload.
