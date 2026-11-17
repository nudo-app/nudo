# 0049. nudod speaks plain HTTP behind a proxy

- Status: Accepted (not implemented); refines [0012](0012-multi-user-within-an-instance.md)
- Date: 2026-11-17

## Context

[0012](0012-multi-user-within-an-instance.md) says `nudod` can be reached over Tailscale or over public HTTPS behind a reverse proxy, and that the second becomes reasonable with per-device tokens ([0048](0048-devices-pair-with-a-single-use-code.md)). It does not say who provides the HTTPS, nor what `nudod` may infer from where a request comes from.

## Decision

1. **`nudod` does not terminate TLS.** It speaks plain HTTP. HTTPS comes from Tailscale Serve or from a reverse proxy (Caddy, nginx), which forwards to `nudod`.
2. **Loopback is never a credential.** A proxy on the same machine forwards from `127.0.0.1`, so a request from loopback says nothing about who sent it. Access depends on the session of [0048](0048-devices-pair-with-a-single-use-code.md), never on the peer address.
3. **The `/events` stream needs an unbuffered proxy.** A proxy that buffers responses holds the events back. The recipes for Caddy and nginx belong to the deployment guide, not to this record.

This changes nothing of what 0012 decided under "Access".

## Consequences

- Not implemented as of 2026-11-17: nothing in `nudod` changes for this record, and the deployment guide has yet to be written.
- Certificates, renewal and HTTP/2 are the proxy's job.
- A deployment that exposes plain HTTP on a public interface sends tokens in the clear. The guide has to say so.

## Alternatives considered

- **TLS inside `nudod`.** More code and more configuration (certificates, renewal), when Tailscale Serve and the usual proxies already do it.
- **Trusting loopback.** It is wrong behind any proxy on the same machine, which is the usual deployment.
