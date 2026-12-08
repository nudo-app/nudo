# 0088. A project's completions arrive in UTC quarter hours

- Status: Accepted
- Date: 2026-12-08

## Context

The dashboard's Stats tab draws tasks completed per day: cards, a chart and a heatmap. The TUI does not have that history: a reload brings the open tasks, the completions since yesterday and only the count of older ones, and `count_tasks` gives totals, not days.

The server cannot group by day. nudod does not know "today" (the client's time zone decides it, `nudod_knows_no_today`), and a day is a local notion: the same instant is on two different days in Madrid and in Lima.

## Decision

1. **`GET /projects/{id}/completions?since=<instant>`** answers `CompletionHistory { slots }`, with `CompletionSlot { start, count }` ordered by `start`. Each slot is a **UTC quarter hour** with at least one completion; empty ones do not travel. `since` is optional and `#[serde(default)]`: without it the answer is the whole history. A project that does not exist is 404.
2. **Why quarter hours.** Every time zone in use is a multiple of 15 minutes from UTC, so a quarter hour never straddles two local days. The client assigns each slot to its local day with its own zone (daylight saving included) and the server never says what day it is. The store groups by `ts - ts.rem_euclid(900)` in Rust and uses no local time.
3. **What counts.** The project's tasks, sub-tasks included, that are completed and not deleted, by their last `completed_at`. There is no event log: reopening a task clears `completed_at`, so it leaves the history, and completing it again counts the new moment. `nudo done --at` counts the given moment. A deleted task does not count and comes back if it is restored; a purged one is lost. A moved task counts in its current project. The inbox is a project like any other.
4. **Only completions.** Created tasks and comments are not in the answer: every card and chart of the tab measures completed tasks, and an active day is a day with at least one completion.
5. **Query.** One `SELECT completed_at` over `tasks_by_project (project_id, deleted_at, completed_at)`, with no per-row work in SQL.
6. **Wire.** API level 6 (`API_VERSION_COMPLETIONS`, [0051](0051-nudod-publishes-an-api-version.md)). The Dart types do not change: the app does not read it. The TUI asks for it in the reload only while the Stats tab is visible.

## Consequences

- `Client::completions` is the only caller of the route; the Stats tab uses it in a later change.
- The history is as long as the tasks that were not purged: a project with many completions sends one entry per quarter hour with activity, not one per task.
- A server below level 6 answers 404 for the route.

## Alternatives considered

- **Days in UTC.** Wrong for everyone away from UTC: a completion at 23:30 in Madrid would land on the next day.
- **The client's zone in the query.** Puts "today" and time zones in the server, against the rule that the client decides it.
- **The completion instants.** Exact, but one entry per task; quarter hours bound the size and lose nothing a day-based view needs.
- **An event log of completions.** Would keep reopened tasks in the history, but it is a new table and a migration for a view that does not need it.
