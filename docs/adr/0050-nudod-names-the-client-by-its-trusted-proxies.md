# 0050. nudod names the client by its trusted proxies

- Status: Accepted; refines [0049](0049-nudod-speaks-plain-http-behind-a-proxy.md), amended by [0057](0057-the-shutdown-waits-ten-seconds-for-open-connections.md), [0066](0066-nudo-token-has-at-least-32-characters.md) and [2026-12-26-nudod-limits-how-long-a-request-may-take-to-arrive](2026-12-26-nudod-limits-how-long-a-request-may-take-to-arrive.md)
- Date: 2026-11-17

## Context

Behind Tailscale Serve or a reverse proxy ([0049](0049-nudod-speaks-plain-http-behind-a-proxy.md)) every connection reaches `nudod` from the proxy's address, usually loopback. Two things that look at the peer break:

- `POST /shutdown` is accepted only from loopback, so behind a proxy on the machine any client with a session can stop the server.
- Nothing slows down whoever guesses a token or a pairing code ([0048](0048-devices-pair-with-a-single-use-code.md)), and every wrong code takes the database's write lock.

An axum body that is too large is also answered as a plain 400, which a client cannot tell from a malformed one.

## Decision

1. **The client is the peer, unless the peer is a trusted proxy.** `--trusted-proxies` (`NUDO_TRUSTED_PROXIES`) is a list of addresses or networks, loopback (`127.0.0.0/8`, `::1`) by default; a list replaces the default. When the peer is trusted, `X-Forwarded-For` is walked from right to left, skipping trusted addresses: the first one that is not trusted is the client, because everything to its left was written by that client. The header of any other peer is ignored. A request that comes from a trusted proxy beyond loopback without the header is logged with the first failure of its window, because the limit then sees every client behind it as one.
2. **`/shutdown` is accepted only if the resolved client is loopback and the request has no `X-Forwarded-For`.** `nudo stop` keeps working, and anything that went through a proxy is refused even when `--trusted-proxies` is wrong.
3. **A limit on failures, in memory, per resolved address.** IPv4 addresses count each and IPv6 addresses by /64. There are two buckets, each with its own count: a bearer token that does not resolve (401 `unauthorized`) and a pairing code that is not valid (400 `invalid_code`). Ten failures in a fixed window of ten minutes block the address on that surface until the window ends, with 429 `too_many_attempts` and `Retry-After`.
   - `/pair` is checked before its body is read, so a blocked address costs no write lock.
   - A valid bearer is never blocked: the 429 only replaces a 401.
   - `session_revoked` does not count: it is a definite answer and the client's way out is `nudo login`.
   - `/health` and 403 `cross_site` do not count.
   - There is no global cap, and the map is pruned and has a maximum size.
4. **Request bodies are limited to 1 MiB** (the notes of a task are at most 100,000 characters) and a body over it is 413 `payload_too_large`.
5. **`nudod` sets no timeouts.** A timeout layer would cut `POST /backup`, which the client allows 600 s. The proxy sets them.
6. **Logging.** A `warn` for the first failure of an address and surface in a window and another when it is blocked, `debug` for the rest. The line has the address, the method, the path and the code, never the token or the code tried.

## Consequences

- The client tells 429 and 413 apart in `localize`; the TUI takes 429 as an authentication failure and retries every 30 seconds.
- Without a global cap, brute force is slowed only by the number of addresses the attacker has. With 10,000 IPv4 addresses that is about 10^5 attempts every 10 minutes, a success probability of about 10^-7 for a 40-bit code. A global cap would let anyone block pairing.
- The bearer bucket does not slow token guessing: a blocked client that sends the right token still gets through. What protects the token is its 256 bits, not the limit; the bucket only quiets noise and gives the log something to say.
- An attacker with a free IPv6 /48 has 65,536 /64 keys, and past 10,000 entries the oldest window is evicted, so that attacker is limited by the server's throughput and not by the limit: about 10^-6 per 40-bit code, against the 10^-7 of the IPv4 estimate.
- Several people behind one address (CGNAT, an office) share a count, and can keep `/pair` blocked for their neighbours; the way out is another network or waiting.
- A local process can send its own `X-Forwarded-For`. That does not matter: it can already read the token and the database.
- The counters are lost when the server restarts.

## Alternatives considered

- **Always trusting `X-Forwarded-For`.** Anyone could pick the address that is counted, or pass as loopback.
- **The PROXY protocol.** It needs support on both sides, and Tailscale Serve and the usual proxies speak plain HTTP with headers.
- **Tailscale whois.** It ties the limit to one network, and the people who publish `nudod` over public HTTPS would not have it.
- **A global cap.** It lets anyone block pairing and recovery.
- **Persistent counters, connection limits and `fail2ban`.** Left to the deployment, out of this record.
