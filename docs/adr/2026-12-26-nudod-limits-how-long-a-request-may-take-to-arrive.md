# nudod limits how long a request may take to arrive

- Status: Accepted; amends [0050](0050-nudod-names-the-client-by-its-trusted-proxies.md) and [0057](0057-the-shutdown-waits-ten-seconds-for-open-connections.md)
- Date: 2026-12-26

## Context

Point 5 of 0050 says `nudod` sets no timeouts and the proxy sets them, and points 2 and 3 of 0057 repeat it: no request has a timeout while the server runs, and `header_read_timeout` stays in the proxy. An instance reached without a proxy, such as a local one, then has no limit at all: a client that leaves a request half sent keeps its connection open for as long as it likes, also on `POST /pair`, which needs no session.

## Decision

1. **The body of a request has 30 s in total to arrive.** After that the answer is 408 `request_timeout`, nothing is written and the connection is closed.
2. **The headers of a request have 30 s to arrive**, counted from when the server starts waiting for them. After that the connection is closed with no response, so an idle connection is closed too.
3. **Both limits are constants**, with no configuration.
4. **There is still no limit for the whole request**, for the reason of 0050: it would cut `POST /backup`, which the client allows 600 s. The two limits cover only what the client sends.

## Consequences

- The body limit cuts nothing that our clients do not cut already: the CLI gives up after 10 s and the app stops sending after 30 s. A body of 1 MiB, the largest there is, needs about 35 KB/s.
- `GET /events` and `POST /backup` send no body and are not affected.
- The headers limit needs the connection loop of our own that 0057 set aside, because `axum::serve` does not let it be set. The shutdown behaves as 0057 says, and it still does not wait for a connection that has sent nothing.
- A client or a proxy that reuses an idle connection just as `nudod` closes it sees the request fail without being applied. The CLI drops idle connections after 15 s; for the app and proxies the window is small and accepted.
- A proxy still needs its own timeouts for everything else.

## Alternatives considered

- **Leave both to the proxy.** A server without one stays open to half-sent requests.
- **The `TimeoutLayer` of tower-http.** It limits the whole request, the wait for the write lock and the backup included.
- **The `TimeoutBody` of tower-http.** It restarts with each chunk, so a client that drips bytes never runs it out.
