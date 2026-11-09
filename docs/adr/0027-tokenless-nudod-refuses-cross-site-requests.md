# 0027. A nudod without a token refuses cross-site and DNS-rebinding requests

- Status: Accepted
- Date: 2026-11-09

## Context

In local mode `nudod` listens on `127.0.0.1:7878` with no token ([0009](0009-local-mode-autostarts-nudod.md)). Until now it checked neither `Origin` nor `Host`. A browser on the same machine connects from loopback too, so any web page open in it can reach the server:

- **Simple requests** need no CORS preflight: a `GET`, a `HEAD`, or a `POST` with a text, form or multipart body. The page cannot read the answer, but a write lands. The audit of 2026-11-09 (commit `4485354`, finding P1.6) sent `POST /shutdown` with `Origin: https://evil.example`, `Content-Type: text/plain` and no token. The answer was `202`, and the server stopped.
- **DNS rebinding**: the attacker's domain starts resolving to `127.0.0.1`, so the browser takes nudod for the page's own origin. The page can then read every answer and send any request, custom headers and JSON included. The audit's `GET /tasks` with `Host: attacker.example` got `200`, which is the precondition. The full attack was not reproduced end to end.
- Requests that need a preflight (`PATCH`, `DELETE`, JSON bodies) were already blocked, because nudod answers no preflight.

Visiting a malicious page while nudod runs is enough. The certain outcome is a stopped server, which autostart brings back. The possible one, with rebinding, is reading, changing or deleting every task and note.

## Decision

Only when **no token is configured**, the middleware in front of the API routes (`authorize` in `crates/nudod/src/lib.rs`, with the checks in `crates/nudod/src/cross_site.rs`) answers **403 with code `cross_site`** when any of these holds:

1. **Host**, only when nudod listens on a loopback address: a `Host` header, or the authority in an absolute-form request line (`GET http://host/tasks`), is not `localhost` in any case or a loopback IP literal (`127.0.0.0/8`, `[::1]`). Any port is accepted. A request with neither passes, because a browser always sends a `Host`. This is the check that stops rebinding: the rebound request carries the attacker's domain there.
2. **Origin**: an `Origin` header is present and is not `http` or `https` with a host as in 1 and any port. `Origin: null` is refused. Under the Fetch standard, browsers send an `Origin` on cross-origin `fetch` requests and on every request whose method is neither `GET` nor `HEAD`, same-origin ones included. So this check also stops writes from a rebound page where the Host check is off.
3. **Client header**: the method is not `GET` or `HEAD`, and the request has no `Nudo-Client` header. Any value is accepted, including an empty one. A page can only add a custom header to a cross-site request after a preflight, which fails.

And around them:

- `client.rs` sends `Nudo-Client: nudo/<version>` on every request, from `Client::prepare`, next to the bearer. The name is `nudo_core::api::CLIENT_HEADER`. It has no `X-` prefix, like `Nudo-Session-Id` in [0026](0026-full-reloads-with-sse-notices.md) ([RFC 6648](https://www.rfc-editor.org/rfc/rfc6648)).
- `/health` is outside the middleware, so none of this applies to it: the container healthcheck and autostart use it. Unknown routes and wrong methods still answer 404 and 405.
- **With a token nothing changes.** A browser cannot attach the bearer to a cross-site request. Deployments with a token are reached by other names (a tailnet name behind Tailscale Serve, a reverse proxy), and they keep working unchanged.
- **The Host check is on unless the server opts out** with `AppState::with_any_host()`. `nudod` opts out when its bind address is not loopback: `--listen tailscale:<port>`, `0.0.0.0` in Docker, a LAN address. There, clients use a tailnet or LAN name. The Origin and client-header checks still apply.
- The code is `cross_site`, not `forbidden`. `nudo stop` reads `forbidden` from `/shutdown` as "this server runs in a container", which would mislead here.
- Refusals are logged at `debug` only, so a page that keeps trying cannot grow the log of an autostarted server. At startup, one `info` line says what a server without a token refuses.

## Consequences

- **An older `nudo` gets 403 `cross_site` on every write** to a newer nudod without a token. Locally both come from the same install, because `nudo` autostarts the `nudod` next to it, and remote servers have a token. So there is no compatibility window. A newer `nudo` against an older nudod is fine: the server ignores the header.
- **Scripts that write to a server without a token** must send the header, e.g. `curl -H 'Nudo-Client: curl' -X POST …`.
- **A local server without a token reached by another name**, such as an `/etc/hosts` alias or `mymac.local`, now answers 403 on every route but `/health`. The message says to use `localhost` or a loopback IP, or to set a token.
- **Other clients must send the header too**, including the planned Flutter apps ([0020](0020-flutter-for-desktop-and-mobile.md)). A client that runs as a web page served from elsewhere cannot use a server without a token at all. It would need a token, and CORS, which nudod does not have.
- **Beyond loopback without a token the server stays open** to anyone who can reach it, as the existing startup warning says. Cross-site writes from browsers are refused there too. But a page rebound to that address can still read through `GET`, because the Host check is off. The answer there is a token.
- **A `GET` without an `Origin` still reaches a server without a token**, for example from an `<img>` tag. The page cannot read the answer. Only `GET /projects/inbox` has an effect: it creates the inbox if it is missing.
- **The CLI has no catalog entry for `cross_site`.** It never triggers it in normal use, and for codes without an entry `Error::localized` shows the server's English message.

## Alternatives considered

- **A local token**, generated on first run and stored in the config file with `0600` permissions. The audit offered it as the stronger option. It is kept as the fallback if these checks prove insufficient. It costs more: `nudo` and the `nudod` it starts must agree on the token, and every tool that talks to the local server needs it.
- **CORS alone.** It does nothing for simple requests, which the browser sends without asking.
- **`Sec-Fetch-Site`.** Older browsers do not send it, so it cannot be required. It would only be an extra signal.
- **Reusing `Nudo-Session-Id`** ([0026](0026-full-reloads-with-sse-notices.md)) as the required header. It is not built yet (#418), and 0026 says a missing or malformed session id is never rejected.
- **The Host check beyond loopback too.** It would refuse the tailnet name and the address that Docker publishes.
- **Requiring `Content-Type: application/json` on writes** instead of a header. Several writes have no body (`POST /shutdown`, `POST /tasks/{id}/complete`, `DELETE`), and one header covers every route the same way.
