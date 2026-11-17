# 0051. nudod publishes an API version

- Status: Accepted
- Date: 2026-11-17

## Context

`GET /health` answers `version`, the semver of the build. It is always `0.1.0`, so it says nothing about what the server can do, and a client cannot tell an old server from a new one. The cost shows with [0048](0048-devices-pair-with-a-single-use-code.md): `nudo login` against a server without `POST /pair` gets a 404 `not_found`, which is also what a task that does not exist gets. The Flutter app will have the same problem, and it ships on its own schedule.

A server can also be published under a path (`https://host/nudo/`) by a proxy that strips the prefix. That already works, as long as no request is built with a doubled slash.

## Decision

1. **`/health` carries `api_version`**, an integer. A server that does not send it is level 0. The constant is `nudo_core::api::API_VERSION` and it goes up when a route or a field that clients need appears, never for a fix or a change a client can ignore.
2. **Levels.** 0 is before devices. 1 is «has devices and pairing»: `POST /devices/pairings`, `POST /pair`, `GET /devices` and the revocation of a device.
3. **No `capabilities` and no response header.** One integer, read from `/health`, is the whole contract.
4. **The client refuses before it acts.** `nudo login` and `nudo device …` read `/health` (once per process) and fail with `server_too_old` when the level is lower than they need. The rest of the CLI makes no extra request. The TUI compares levels instead of semvers, and warns when the server's is lower or higher than its own.
5. **A server URL may have a path.** `nudod` knows nothing of it: the proxy strips it. The client keeps the path, drops trailing slashes and refuses a query or a fragment, in one function that every `Client` goes through, so that no request goes to `https://host/nudo//pair`. A URL with a path is never local, so `nudo` neither starts nor stops it.

## Consequences

- A change to the API that clients depend on bumps `API_VERSION` and says so in its own record or PR.
- Level 1 is true only on a server that has every route of level 1. `API_VERSION` became 1 with the pairing routes, before the list and the revocation of devices; the build that has the three is the one that deserves the level, and a release must not ship between them.
- The semver in `/health` stays, for people and for bug reports.

## Alternatives considered

- **`capabilities`, a list of strings.** More to maintain, and one person with a few devices does not need to negotiate features one by one.
- **A version header on every response.** Every route would carry it for something that is read once.
- **The version in the URL (`/v1/...`).** A prefix on every route for a change that has not happened; the integer makes it possible later.
- **Reading the semver.** It never changes, and a patch release must not mean a different API.
