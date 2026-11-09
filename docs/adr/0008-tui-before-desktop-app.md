# 0008. A TUI before the desktop app

- Status: Accepted
- Date: 2026-10-19

## Context

In the first plan, `nudo` without arguments opened the desktop app on the current project (deep link `nudo://project/<key>`), and the desktop app was phase 2 (recovered from commit `894be5a`, translated from Spanish).

## Decision

**TUI before the desktop app** (phase 2). In a terminal, `nudo` without arguments opens the TUI; the desktop app opens with `nudo app`.

Note (2026-11-09, moved from PLAN.md): first written as "TUI before Tauri"; the wording changed when [0020](0020-flutter-for-desktop-and-mobile.md) replaced Tauri.

## Consequences

Not recorded at the time.

Note (2026-11-09, moved from PLAN.md): `nudo app` does not exist as of 2026-11-09, because there is no desktop app yet.

## Alternatives considered

Not recorded at the time.
