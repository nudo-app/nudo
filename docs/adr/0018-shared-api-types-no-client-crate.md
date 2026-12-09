# 0018. Shared API types and no nudo-client crate, for now

- Status: Accepted; amended by [0101](0101-nudo-follows-events-through-a-shared-reader.md)
- Date: 2026-11-01

## Context

`nudod` and its Rust clients (the CLI and the TUI) exchange JSON over HTTP, and something has to keep both sides of each route in agreement.

## Decision

Request, response and event types live in `nudo_core::api`, and `Client` has one typed method per route, in a `nudo-cli` module. The `/events` stream is the one exception, followed by the reader in `events.rs` (0101).

## Consequences

The Flutter app will not be a second consumer of `Client`, because it will have its own Dart client.

## Alternatives considered

- A `nudo-client` crate. No crate is extracted because `Client` depends on the auto-start, the configuration and the CLI's errors, so it would end up as "the CLI without clap", with a single consumer. It will be extracted if another Rust consumer appears and its required API is known.
