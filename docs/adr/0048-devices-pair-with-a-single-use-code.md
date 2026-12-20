# 0048. Devices pair with a single-use code

- Status: Accepted (implemented: sessions, R1 to R5, the pairing, the device list, the revocation and the client; the Consequences below that say the client is not yet built are out of date: `nudo login`, `nudo device add`, the QR and the `nudo://pair` link exist); amends [0012](0012-multi-user-within-an-instance.md), amended by [2026-12-20-users-join-an-instance-by-invitation](2026-12-20-users-join-an-instance-by-invitation.md), [0066](0066-nudo-token-has-at-least-32-characters.md) and [0124](0124-several-remote-servers-are-kept-each-with-its-own-token.md)
- Date: 2026-11-17

## Context

[0012](0012-multi-user-within-an-instance.md) decided per-device tokens and left the login method open: password with `argon2`, Tailscale whois or OIDC. The internet phase of the roadmap (phase 3 of [PLAN.md](../PLAN.md)) prepares `nudod` for the internet, and it needs that method now, with the smallest design that works for one person and a few devices. It also has to say when `nudod` asks for a session, because today there is a single optional `NUDO_TOKEN` and a tokenless mode that [0027](0027-tokenless-nudod-refuses-cross-site-requests.md) protects only against browsers.

0012 also names its migration `V2`. That number was taken by `V2__project_keys.sql`, and the migration will be `V7`.

In this record a login session is called a **device** in the API and in the CLI. It has nothing to do with `Nudo-Session-Id` ([0026](0026-full-reloads-with-sse-notices.md)).

## Decision

### No passwords: a device pairs from another one

The open login method of 0012 is closed. There are no passwords. A new device gets its session by redeeming a **single-use code**, which is created by a device that already has access or by the server itself.

1. **The code** lasts 10 minutes and works once. It is created with `POST /devices/pairings` (it takes the name of the new device and answers with the code and when it expires), which needs a session, or with `nudod device add`, which runs on the server and only creates a code. It is shown as text and as a `nudo://pair` link.
2. **Redeeming** is `POST /pair`, with the code only: the name was stored with the code when it was created. It answers with the token of a new session. It is the only route that grants a session without having one (`/health` grants nothing and does not authenticate). It carries the `Nudo-Client` header and refuses a foreign `Origin` ([0027](0027-tokenless-nudod-refuses-cross-site-requests.md)), so a future web client would need its own decision.
3. **Devices** are listed with `GET /devices` and revoked with a route that takes the device's id. Revoking a session also ends its `/events` stream.

### When a session is required

- **R1.** `nudod` requires a bearer that resolves to a session if there is a `NUDO_TOKEN` **or** if any row exists in `sessions`, revoked ones included. Only with no token and no sessions (the open mode) does the tokenless behaviour of 0027 continue. The startup log says why a session is required, and there is no command to go back to open mode: it takes a fresh database or an empty `sessions`. Loopback is never a credential, because Tailscale Serve and reverse proxies forward from `127.0.0.1` ([0049](0049-nudod-speaks-plain-http-behind-a-proxy.md)).
- **R2.** In open mode a pairing cannot be created: `POST /devices/pairings`, `GET /devices` and `DELETE /devices/{id}` answer 403 `auth_disabled`, and `nudod device add` refuses when its environment has no `NUDO_TOKEN` and the database has no session. Sessions are born only on a protected server, so a local `nudod` never starts requiring one by accident. A server that has sessions and loses `NUDO_TOKEN` keeps requiring a session and keeps accepting `nudod device add`, which is the way back in.
- **R3.** `NUDO_TOKEN` is one more session. At startup, if its hash is not in `sessions`, it is inserted as an admin session marked as coming from the environment, with the name `NUDO_TOKEN`. It is idempotent by hash and a revoked session is never revived. If the hash changes, the previous session of that kind is revoked. If the variable disappears nothing is revoked, because autostart launches `nudod` without it when the client has none and, with R1, its absence opens nothing; a leaked token is rotated.
- **R4.** A token is `nudo_` followed by 32 random bytes in unpadded base64url. Only its SHA-256 is stored, under a unique index. No `argon2`: with 256 bits of entropy it is not needed, and a salted hash could not be looked up by index.
- **R5.** Errors: 401 `unauthorized` when the bearer is missing or unknown, and 401 `session_revoked` when its hash exists but the session is revoked. The client explains both and hints `nudo login`.
- **R6.** Naming: these sessions are "devices", as said in the Context.
- **R7.** What stays for the multi-user phase (phase 5) and later, and is still decided by 0012: `owner_id` and `UNIQUE(owner_id, key)`, `project_members`, a second user, `users.name UNIQUE`, assignees and reminders, the filtering of `/events` by user, and any password, Tailscale whois or OIDC login.

### Data

Migration `V7` creates `users` (an initial admin) and `sessions(token_hash, user_id, device_name, created_at, last_used_at, revoked_at, ...)`. Pairings have their own migration, `V8`. Nothing else of 0012's design is built in the internet phase.

## Consequences

- Implemented so far: sessions, when one is required (R1), pairing refused in open mode (R2), the import of `NUDO_TOKEN` (R3), the token format (R4) and the errors (R5), and the server side of the pairing: `POST /devices/pairings`, `POST /pair` and `nudod device add`, and `GET /devices` and `DELETE /devices/{id}` with `nudo device ls` and `nudo device revoke` (a revoked device's `/events` streams end at once). The first redemption of a code makes the server require sessions at once (R1), without a restart. The client (`nudo login`, `nudo device add`, the QR and the `nudo://pair` link) is not yet built.
- The tokenless mode of 0027 applies only while there are no sessions and no `NUDO_TOKEN`.
- One user with several devices is possible without any of the multi-user machinery. A device that is lost is revoked from another one, or from the server.
- Whoever holds a code can pair for 10 minutes: the code has to travel through a channel the owner trusts.
- The shell on the server becomes the root of trust: `nudod device add` needs no session.
- `POST /pair` is the only route that grants a session without having one, and its `Origin` guard leaves out a future web client, which would need a new decision.

## Alternatives considered

- **Password with `argon2` and invitations.** More to build (reset, rate limiting, storage) and a password to leak, for a tool used by one person.
- **Tailscale whois.** It ties access to one network and does not help the people who publish `nudod` over public HTTPS.
- **OIDC.** It needs an identity provider that most installations do not have.
- **Printing a token instead of a code.** A token that is printed and copied lasts for ever and ends up in histories and logs. A code expires and works once.
- **Making the mode depend only on `NUDO_TOKEN`.** Then losing the variable would reopen a server that has devices. R1 closes that.
