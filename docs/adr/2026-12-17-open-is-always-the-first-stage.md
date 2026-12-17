# `open` is always the first stage

- Status: Accepted; amends [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md) §2
- Date: 2026-12-17

## Context

[0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md) §2 made `open` and `needs-input` mandatory but otherwise like any other stage, position included. In use, `open` is the stage where the user hands a task to agents: it is the entry of the flow, and a stage placed before it (or `open` placed in the middle) makes the factory view and `nudo stage ls` read in an order that means nothing. The position of `needs-input` has no such meaning and stays free.

Projects already stored may have `open` anywhere, so the rule has to hold for data that was written before it.

## Decision

1. **`open` is always the first stage of a project.** It can still be renamed and recoloured, but not moved, and no other stage can be put before it. `needs-input` can still be moved.
2. **The server places it first instead of refusing.** `set_stages` stores the list with `open` first and the others in the order they came; reading a project's stages does the same, so a project stored with `open` elsewhere is read correctly with no migration. There is no new error code and `API_VERSION` does not change: a client that predates this record and sends `open` elsewhere simply gets it first.
3. **The CLI refuses with an `invalid` error.** `nudo stage mv open …`, and `stage add` or `stage mv` with `--before open`, fail with a message saying that `open` always goes first.
4. **The TUI's Factory tab does not move it**: `j`/`k` leave the list unchanged when they would move `open` or swap another stage with it.

## Consequences

- A list saved with `open` out of place is changed by the server, so a reader that compares what it sent with what it reads can see a difference; the two are equal for every client that follows this record.
- The default stages (a project with no rows) already had `open` first, so a list that is only the mandatory stages in the default order is still stored as no rows.
- The skills that say that `open` can be moved are updated (`SKILL.md`).

## Alternatives considered

- **A new error from the server for `open` out of place.** It would force a new `API_VERSION` level, old clients would fail where they work today, and stored data would still need reading.
- **A migration that rewrites the stored positions.** Reading with `open` first gives the same result without touching the data, and covers a write from an older server.
