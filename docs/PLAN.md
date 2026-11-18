# nudo: vision and roadmap

How nudo is built today (system map, crates, data model, invariants, budgets and golden paths) is in [ARCHITECTURE.md](../ARCHITECTURE.md). The decisions and their reasons are in [docs/adr/](adr/README.md). This document keeps the vision and the roadmap.

## Context

You want a task list tied to any directory or repo (to the repo root, never to a subdirectory). It would be managed in two ways: by talking to agents ("add task: …", list, check/uncheck) and with a **native app** in the style of Superlist, which opens with `nudo` and also shows the **global view** of all projects. Requirements: backups always guaranteed, subtasks + notes, dates (Today/Overdue) and, later on, a mobile app that uses the same data, over Tailscale or public HTTPS. Preferred stack: Go or Rust.

## Clients

- `nudo` (CLI, single binary):
  - `nudo add "…" [--due hoy|mañana|2026-10-20] [--parent ID]`
  - `nudo ls [--all] [--today] [--overdue] [--json]`
  - `nudo done ID` / `nudo undo ID` / `nudo edit ID` / `nudo rm ID`
  - `nudo` **without arguments** in a terminal opens the **TUI** on the current project; `nudo --all` opens it on the global view.
  - `nudo app [--all]` opens the desktop app (deep link `nudo://project/<key>`).
- **TUI** (`ratatui`): another `nudod` client, inside the same `nudo` binary. It shows the same views as the app (Today/Overdue/project/global) and refreshes live over SSE. Meant for people who live in the console, for example as a side panel in herdr or tmux next to the agent.
- **Desktop and mobile apps: Flutter**, from a single codebase ([0020](adr/0020-flutter-for-desktop-and-mobile.md)). They are `nudod` clients over HTTP and SSE, with their own design in the style of Superlist: dark theme, large type, round checkboxes, collapsible Overdue/Today sections. On desktop, a global shortcut (⌘⇧Space) for quick capture.
- **Agents**: the new skill does not touch SQLite directly; it calls the CLI (`nudo add … --json`). There is a single write path, with validation and outbox. Optionally, `nudo mcp` exposes the same operations as an MCP server (typed tools instead of bash).

### UI (inspired by the screenshot)
- Sidebar: **Today**, **Upcoming**, **All**, **Inbox** and the list of projects with a counter.
- Project order: the server's, shared by the sidebar and `nudo projects`, most used first ([0024](adr/0024-projects-ordered-most-used-first.md)).
- Main view: large title + date, Open/Completed tabs, "New task ⌘N", collapsible sections by date (Overdue/Today/Upcoming/No date), ← 📅 → navigation by day, and ordering by date or manual.
- Task detail: Markdown notes, subtasks and a date picker with natural language ("friday").
- In the global view, each task carries a label with its project.

## Mobile (later phase)
- **Flutter app** (iOS/Android) from the same codebase as the desktop one. On iOS you need an Apple Developer account to avoid reinstalling every 7 days.
- The phone reaches `nudod` through Tailscale Serve or over public HTTPS behind a proxy, and pairs with a single-use code ([0048](adr/0048-devices-pair-with-a-single-use-code.md), [0049](adr/0049-nudod-speaks-plain-http-behind-a-proxy.md)).

## Phases
1. `nudo-core` + `nudod` + CLI + backups (`VACUUM INTO` copies on change, verified with `integrity_check`, in a configurable folder; see [0007](adr/0007-backups-on-change-to-a-folder.md)). Agent skill pointing at the CLI. *(Done.)*
2. TUI (`nudo` in the terminal): Today/Overdue/project/global views, subtasks, notes and live SSE. *(Done.)*
3. `nudod` ready for the internet: devices paired with a single-use code, listed and revoked, behind Tailscale Serve or a proxy ([0048](adr/0048-devices-pair-with-a-single-use-code.md), [0049](adr/0049-nudod-speaks-plain-http-behind-a-proxy.md)).
4. The mobile app for one user (Flutter, iOS and Android). It writes offline through an outbox ([0001](adr/0001-central-server-with-offline-outbox.md)) that sends its queued writes when the network returns; the client chooses the id of a new task, so that a create sent twice makes one task.
5. Multi-user with shared projects ([0012](adr/0012-multi-user-within-an-instance.md)).
6. Push notifications ([0013](adr/0013-push-notifications-through-own-gateway.md)).

Then the Flutter desktop app (the same views, deep link with `nudo app`), the CLI's offline outbox and polish (global shortcut, FTS search, import/export).

## Verification
- `nudo-core` tests: project resolution (repo root, subdirectory, worktree, no remote, moved repo).
- E2E: `nudo add` from a repo subdirectory → it appears under the repo in the CLI and in the app (via SSE) without reloading.
- Offline: cut Tailscale, `nudo add`, reconnect → the task syncs exactly once.
- Backup: delete the test server's DB, restore by copying over it one of the copies from `backup.dir`, and check `integrity_check` and the row count.

## Decisions

Each dated decision has its own record in [docs/adr/](adr/README.md):

- 2026-10-19: [0001](adr/0001-central-server-with-offline-outbox.md) central server with an offline outbox · [0002](adr/0002-rust-for-server-and-cli.md) Rust for the server and the CLI · [0003](adr/0003-tauri-for-the-apps.md) Tauri for the apps (superseded) · [0004](adr/0004-linux-and-docker-reference-server.md) Linux and Docker · [0005](adr/0005-litestream-snapshots-and-restore-test.md) Litestream and snapshots (superseded) · [0006](adr/0006-configurable-backups.md) configurable backups (superseded) · [0007](adr/0007-backups-on-change-to-a-folder.md) backups on change, to a folder · [0008](adr/0008-tui-before-desktop-app.md) a TUI before the desktop app · [0009](adr/0009-local-mode-autostarts-nudod.md) local mode · [0010](adr/0010-project-identity-from-repo-root-and-remote.md) project identity · [0011](adr/0011-directory-projects-need-nudo-init.md) directories without git
- 2026-10-20: [0012](adr/0012-multi-user-within-an-instance.md) multi-user within an instance · [0013](adr/0013-push-notifications-through-own-gateway.md) push notifications
- 2026-10-31: [0014](adr/0014-moved-projects-repaired-with-nudo-link.md) moved projects
- 2026-11-01: [0015](adr/0015-second-machine-link-adds-a-path.md) another machine · [0016](adr/0016-project-delete-is-permanent-and-tui-only.md) deleting a project · [0017](adr/0017-nested-directory-projects.md) nested directory projects · [0018](adr/0018-shared-api-types-no-client-crate.md) shared API types, no client crate · [0019](adr/0019-manual-order-with-server-computed-positions.md) manual order
- 2026-11-02: [0020](adr/0020-flutter-for-desktop-and-mobile.md) Flutter · [0021](adr/0021-languages-fluent-slang-none-in-nudod.md) languages · [0022](adr/0022-tui-worker-thread-without-optimistic-updates.md) TUI worker thread · [0023](adr/0023-identify-a-repo-by-all-its-remotes.md) all the remotes of a repo
- 2026-11-03: [0024](adr/0024-projects-ordered-most-used-first.md) project order
- 2026-11-08: [0025](adr/0025-purge-soft-deleted-tasks-after-90-days.md) purge of deleted tasks
- 2026-11-10: [0029](adr/0029-per-project-labels-with-rgb-colors.md) labels per project, with RGB colors. In the CLI, `-l/--label` (on `add` and `edit`) and `--unlabel` (on `edit`) take one name each and repeat, since names may hold commas; `nudo labels` lists a project's labels with their open tasks, the unused ones too
- 2026-11-17: [0048](adr/0048-devices-pair-with-a-single-use-code.md) devices pair with a single-use code · [0049](adr/0049-nudod-speaks-plain-http-behind-a-proxy.md) nudod speaks plain HTTP behind a proxy
