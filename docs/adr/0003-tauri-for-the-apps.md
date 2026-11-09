# 0003. Tauri for the desktop and mobile apps

- Status: Superseded by [0020](0020-flutter-for-desktop-and-mobile.md)
- Date: 2026-10-19

Note (2026-11-09, moved from PLAN.md): PLAN.md dropped this decision when Flutter replaced it (#237). It is recovered from the first plan (commit `894be5a`) and translated from Spanish, so that [0020](0020-flutter-for-desktop-and-mobile.md) has a record to supersede.

## Context

The tasks would be managed in two ways: by talking to agents and with a **native app** in the style of Superlist, which also shows the **global view** of all projects. Later on, a mobile app would use the same data over Tailscale.

## Decision

**Stack: Rust + Tauri.** The same technology covers server, CLI, desktop and mobile.

- **Desktop app: Tauri 2.** Backend in Rust (it reuses `nudo-core`/the HTTP client) and a web UI (Svelte or Solid + Tailwind), which is the most faithful way to replicate the Superlist look: dark theme, large type, round checkboxes, collapsible Overdue/Today sections. A light window (~10 MB) and a global shortcut (⌘⇧Space) for quick capture.
- **Mobile (later phase):**
  - Option 1, the cheapest: a **PWA** served by `nudod` itself (the same Tauri web UI). It opens over Tailscale and is added to the home screen. Zero App Store.
  - Option 2: **Tauri 2 mobile** (iOS/Android) with the same codebase. On iOS you need an Apple Developer account to avoid reinstalling every 7 days.
  - In both cases, the app has to be connected to Tailscale on the phone.

## Consequences

The phases put the Tauri desktop app second (Today/Overdue/projects/global views, subtasks, notes, live SSE and a deep link from `nudo`) and mobile last: first the PWA and, if it fell short, Tauri mobile.

## Alternatives considered

- **Wails** in Go: the same concept, Go + web UI (see [0002](0002-rust-for-server-and-cli.md)).
