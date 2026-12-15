# 0168. The dashboard has no About tab

- Status: Accepted; amends [0119](0119-today-upcoming-and-all-open-every-projects-dashboard.md) and [0123](0123-every-projects-dashboard-shows-the-stats-of-every-project.md)
- Date: 2026-12-15

## Context

[0119](0119-today-upcoming-and-all-open-every-projects-dashboard.md) §3 and [0123](0123-every-projects-dashboard-shows-the-stats-of-every-project.md) §2 fix the tabs of every project's dashboard as Settings, Stats and About. The About tab never had content: it drew only the dimmed text "Pending" in the middle of its body.

## Decision

1. **The About tab is removed.** A project's dashboard has the tabs Settings, Stats, Labels and Factory, in that order.
2. **Every project's dashboard has Settings and Stats** (`GLOBAL`). The digit keys pick a tab by its place: `1`-`2` there and `1`-`4` in a project's dashboard.
3. **The "Pending" fallback goes too.** Every remaining tab has a body, so the dashboard no longer draws placeholder text.
4. **Nothing is persisted.** The tab shown lives in memory, so there is nothing to migrate.

## Consequences

- The `tui-dashboard-tab-about` and `tui-dashboard-empty` keys are removed from the eight catalogs.
- If an About view (version, licences, links) is wanted later, it is a new tab with its own ADR.
