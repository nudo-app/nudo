# 0009. Local mode starts nudod on demand

- Status: Accepted
- Date: 2026-10-19

## Context

Using nudo on one machine, without a server or Docker.

## Decision

**Local mode, without a server or Docker:** `nudod` runs on the machine itself. If `nudo` does not find the server and the address is local, it starts it in the background and waits for it to answer. Optional: `nudod service install` (launchd/systemd) to keep it always on. `nudo` and `nudod` are distributed together.

## Consequences

- A single writing process is kept and SSE keeps working.

Note (2026-11-09, moved from PLAN.md): `nudod service install` is not implemented as of 2026-11-09.

## Alternatives considered

- Having the CLI write directly to SQLite is discarded.
