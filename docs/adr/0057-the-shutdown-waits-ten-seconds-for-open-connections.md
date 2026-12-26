# 0057. The shutdown waits ten seconds for open connections

- Status: Accepted; amends [0050](0050-nudod-names-the-client-by-its-trusted-proxies.md). Amended by [2026-12-26-nudod-limits-how-long-a-request-may-take-to-arrive](2026-12-26-nudod-limits-how-long-a-request-may-take-to-arrive.md)
- Date: 2026-11-27

## Context

Point 5 of [0050](0050-nudod-names-the-client-by-its-trusted-proxies.md) says `nudod` sets no timeouts, because a timeout layer would cut `POST /backup`, which the client allows 600 s. The proxy sets them.

The graceful shutdown waits for every open connection with no limit, and `axum::serve` does not configure hyper's header read timeout. A slow or stuck connection therefore holds the shutdown until the supervisor gives up and sends SIGKILL (the compose files allow 30 s with `stop_grace_period`), and the last snapshot of the backup loop, which runs after the server stops, is lost.

## Decision

1. **Once a shutdown is requested (signal or `POST /shutdown`), open connections have `DRAIN_TIMEOUT`, 10 s, to finish.** After that `nudod` logs a warning and stops waiting for them: the background loops are awaited and the backup loop takes its last snapshot. Connections still open are not closed at that moment; they close when the runtime shuts down as `nudod` exits.
2. **The timeout applies only to the shutdown.** No request has a timeout while the server runs, so point 5 of 0050 holds for them. `POST /backup` runs in `spawn_blocking` and is not cut by it.
3. **`header_read_timeout` stays in the proxy.** Setting it would mean replacing `axum::serve` with a connection loop of our own.

## Consequences

- The wait for connections ends 10 s after the request, which leaves the final snapshot room within the 30 s grace period of the compose files.
- A request still running after 10 s is abandoned when the process exits. A mutation already started finishes if it is on a blocking thread, but its client does not see the answer.

## Alternatives considered

- **No limit.** A stuck connection holds the shutdown until SIGKILL and the final snapshot is lost.
- **A request-timeout layer.** It would cut `POST /backup`, which the client allows 600 s, and it would break point 5 of 0050 for every request instead of only at shutdown.
- **A connection loop of our own with `hyper_util`, to set `header_read_timeout`.** It replaces `axum::serve` for a limit the proxy already sets.
