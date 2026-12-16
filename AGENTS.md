# AGENTS.md

Architecture, code map, budgets and golden paths: [ARCHITECTURE.md](ARCHITECTURE.md). Decisions: [docs/adr/](docs/adr/README.md); a change to an architecture decision starts with a new ADR, named by date and written only for lasting decisions (see its README). Roadmap: [ROADMAP.md](ROADMAP.md).

## Language

- All code and comments in English: identifiers, doc comments, error messages, SQL, tests.
- Commit messages and branch names in English.

## Conventions

- Never edit an applied migration; add a new `V<n>__<name>.sql`.
- "Today" comes from the client (its time zone), never from the server.
- Project identity is resolved client-side; the server only receives the result.
- Nothing writes to SQLite except `nudod`; agents go through the `nudo` CLI.
- User-visible CLI and TUI text goes in the `crates/nudo-cli/i18n/<lang>/nudo.ftl` catalog and is read with `fl!`, never written as a literal; `--json` output is not translated.
- Wire types live in `nudo_core::{api,model,backup,project}`, and new fields need `#[serde(default)]`. `nudod` and `nudo` never build or read API JSON by hand: the CLI and the TUI call `nudo-cli/src/client.rs`, which has one typed method per route (only the `/events` stream is followed elsewhere, in `events.rs`).
