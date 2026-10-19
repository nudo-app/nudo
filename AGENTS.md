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
