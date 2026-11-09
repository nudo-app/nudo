# 0002. Rust for the server and the CLI

- Status: Accepted
- Date: 2026-10-19

## Context

Preferred stack: Go or Rust.

You already have on the Mac: `sqlite3`, `tailscale`, Node, `uv`. Go and Rust are not installed. The old skill is not in `~/.claude/skills`, so it is rebuilt from scratch.

The first plan left the choice open: "Rust (Tauri) or Go (Wails)? I recommend **Rust + Tauri**: the same technology covers desktop and mobile."

## Decision

**Stack: Rust on the server and CLI.** The apps use Flutter (see [0020](0020-flutter-for-desktop-and-mobile.md)).

Note (2026-11-09, moved from PLAN.md): as first written on 2026-10-19, this decision read "**Stack: Rust + Tauri.** The same technology covers server, CLI, desktop and mobile." The Tauri half is [0003](0003-tauri-for-the-apps.md), superseded by [0020](0020-flutter-for-desktop-and-mobile.md) on 2026-11-02. This record keeps the half that is still in force. The quotes from the first plan here and below are recovered from commit `894be5a` and translated from Spanish.

## Consequences

Not recorded at the time.

## Alternatives considered

Go, from the first plan: "Alternative in Go: **Wails** (the same concept: Go + web UI). If you prefer Go, `nudo-core` changes to Go with `modernc.org/sqlite` and `chi`. The architecture is the same."
