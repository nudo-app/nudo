# 0066. `NUDO_TOKEN` has at least 32 characters

- Status: Accepted; amends [0048](0048-devices-pair-with-a-single-use-code.md) and [0050](0050-nudod-names-the-client-by-its-trusted-proxies.md)
- Date: 2026-11-27

## Context

[0048](0048-devices-pair-with-a-single-use-code.md) R3 imports `NUDO_TOKEN` as an admin session, whatever its length; R4 only describes generated tokens. [0050](0050-nudod-names-the-client-by-its-trusted-proxies.md) says that what protects the token is its 256 bits, not the rate limit: a blocked client that sends the right token still gets through. With `NUDO_TOKEN=hunter2` that is false in practice. During a lockout a hit answers 200 and a miss 429, so an attacker guesses at full speed.

## Decision

`nudod` does not start if `NUDO_TOKEN` (or `--token`) has fewer than 32 characters. The check runs in `serve`, before the `bind`, and the error names `NUDO_TOKEN` and suggests `openssl rand -hex 24`. An empty or missing token is still fine: it means there is no token. `device add` does not check it, and neither does `AppState::try_new`, because the tests use short tokens.

It amends R3 of 0048 (the imported token has a minimum length) and the consequence of 0050 that relies on the 256 bits: the operator's token now has at least 32 characters, which is not 256 bits of entropy but does put guessing out of reach.

## Consequences

- A server with a short token must rotate it before this version is deployed, or it will not start.
- The README, `docs/deploy.md`, both `.env.example` files, the `Dockerfile` example and the smoke script use tokens of 32 characters or more.
- Autostart reports a `nudod` that exits at once with the usual "not answering" message and the log path, where the reason is written.

## Alternatives considered

- **Warn and start.** The weakness stays: a log line is not read.
- **Measure the entropy.** More code and false confidence; the length is a floor that `openssl rand -hex 24` clears.
- **Answer 429 without looking up the token.** It would change the lockout design of 0050, which is out of scope.
