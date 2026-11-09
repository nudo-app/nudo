# 0022. The TUI does not block on the server: one worker thread, no optimistic updates

- Status: Accepted, amended by [0026](0026-full-reloads-with-sse-notices.md)
- Date: 2026-11-02

## Context

The TUI made its server calls on the event loop, so it stopped drawing and reading keys while the server answered (#274 moved them to the worker).

## Decision

**The TUI does not block on the server: one worker thread, channels, no optimistic updates.** `tui/worker.rs` runs every request in order on a thread, as `tui/live.rs` already did for `/events`, and `nudo` keeps `ureq` with no `tokio`.

- **Keys:** each key must read the state the previous one left, so keys that may write wait in `Turns` for the write before them and its reload. Moving around and typing go ahead.
- **Own writes:** the first live event of a task this session wrote does not reload again while a reload that began after the write ended is on its way. Any other event reloads.

## Consequences

- **Limit:** `ureq` cannot cancel a request, so a dead server holds the queue for the client timeout.

## Alternatives considered

- An async client: it would change `client.rs` and every CLI command for nothing they need. The hard part, keys arriving while a request is in flight, is the same either way.
- Optimistic updates: they would need rollback and reconciling with reloads and SSE, for about 100 ms on a normal connection.
