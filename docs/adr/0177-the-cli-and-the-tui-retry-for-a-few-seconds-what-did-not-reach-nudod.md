# 0177. The CLI and the TUI retry for a few seconds what did not reach nudod

- Status: Accepted; amends [0068](0068-client-chosen-task-id.md)
- Date: 2026-12-16

## Context

The offline outbox of [0001](0001-central-server-with-offline-outbox.md) is not built, so a request that arrives while nudod restarts (an upgrade, a nightly reboot) fails in the CLI and in the TUI. The hosted service will restart nudod on every deploy. A request is safe to send again only if nudod never got it: [0068](0068-client-chosen-task-id.md) says the CLI and the TUI send no task id, so none of their writes is idempotent.

Behind a proxy the status tells part of the story. nudod itself never answers 502, 503 or 504. Caddy answers 503 when it has no upstream to pass the request to, but 502 when the upstream reset the connection, which can happen after it read the request, and 504 when the upstream took too long, which is always after.

## Decision

`Client::send`, through which every route but `/events` goes, sends a request again after pauses of 0.25, 0.5, 1 and 2 s (3.75 s in all) when nudod did not take it:

- **Reads (GET):** any failure to reach nudod (refused, reset, unreachable host, connect timeout), and a 502, 503 or 504.
- **Writes (POST, PATCH, PUT, DELETE):** only a connection that never opened, and a 503.
- **Never:** a read timeout or any other answer, for every method.

Some requests are sent once: the `health` polls of the autostart, `POST /shutdown`, the check of a server URL in the TUI, and the requests with a long timeout of their own (`POST /backup`, the export). The autostart runs first, as before: a local nudod that is down is started, not waited for.

When the retries run out, the error keeps its variant and its `code`, so `--json` does not change, and its message says that nudod did not come back in that time.

It amends 0068: the CLI and the TUI still send no task id, but they do send again a write that never left.

## Consequences

- A command against a server that is down for good waits 3.75 s before it fails. The TUI does not freeze: its requests run on the worker.
- A write that gets a 502 or 504 from a proxy while nudod restarts still fails. Holding it is the proxy's job, which knows whether it reached the upstream (`lb_try_duration` in Caddy, with the hosted service).
- `/events` keeps its own reconnection.

## Alternatives considered

- **Retry writes after a 502 too.** A reset after the request was read would apply it twice.
- **Send the task id of 0068 and retry `POST /tasks` after anything.** It covers one route of many; left to the outbox.
- **The full outbox of 0001.** A queue of writes and a local cache to read without the network is a decision of its own.
