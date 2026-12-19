# 0101. `nudo` follows `/events` through a shared reader

- Status: Accepted; amends [0018](0018-shared-api-types-no-client-crate.md); amended by [2026-12-19-the-events-stream-resumes-from-a-log-in-the-store](2026-12-19-the-events-stream-resumes-from-a-log-in-the-store.md)
- Date: 2026-12-09

## Context

[0018](0018-shared-api-types-no-client-crate.md) says `nudo` speaks HTTP in `client.rs`, with one typed method per route, and the one exception is the `/events` stream, which the TUI follows in `tui/runtime/live.rs`. A command that follows events for scripts and agents (`nudo watch`, #1017) needs the same transport: the connection, the reconnection with a growing pause, the renewal of the stream, the silence limit and the reasons for being offline. Two copies of it would drift, and `live.rs` is in a layer of the TUI that a command cannot import.

## Decision

1. **The transport moves to `nudo-cli/src/events.rs`.** It holds the connector, `Backoff`, `follow`, the reading of the SSE lines and `Offline`. It reports what happens as `Feed`s: `Connected`, `Opened`, `Disconnected(Offline)`, `Event(EventEnvelope)` and `Unreadable`. It knows nothing of sessions: dropping the events of one's own writes is for the reader.
2. **`tui/runtime/live.rs` stays as the TUI's adapter**: it turns `Feed`s into `LiveEvent`s and drops the events of its own session. Its behaviour does not change.
3. **`nudo watch` is the second reader**, in `commands/watch.rs`.
4. **The rule of 0018 now reads**: the only places of `nudo` that speak HTTP are `client.rs` and `events.rs`; `nudod` and `nudo` still build and read no API JSON by hand.

## Consequences

- `HTTP_FILES` in the architecture test names `events.rs` instead of `live.rs`, and `Offline` lives in `events.rs` (the TUI re-exports it from `shared/live.rs`).
- A third reader of the stream would use `events::follow` and does not need an ADR.

## Alternatives considered

- **Letting `watch` call `tui/runtime/live.rs`.** The command would depend on the TUI, and `live.rs` sends `LiveEvent`s, which have lost the events a command needs.
- **Putting the stream in `client.rs`.** It is one blocking method per route; a connection that never ends and reconnects does not fit it.
