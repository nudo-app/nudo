# AGENTS.md

Plan and decisions: [docs/PLAN.md](docs/PLAN.md) (in Spanish).

## Language

- All code and comments in English: identifiers, doc comments, error messages, SQL, tests.
- Commit messages and branch names in English.

## Conventions

- Never edit an applied migration; add a new `V<n>__<name>.sql`.
- "Today" comes from the client (its time zone), never from the server.
- Project identity is resolved client-side; the server only receives the result.
- Nothing writes to SQLite except `nudod`; agents go through the `nudo` CLI.
- Wire types live in `nudo_core::{api,model,backup,project}`, and new fields need `#[serde(default)]`. `nudod` and `nudo` never build or read API JSON by hand: the CLI and the TUI call `nudo-cli/src/client.rs`, which has one typed method per route (only the `/events` stream is followed elsewhere, in `tui/live.rs`).
