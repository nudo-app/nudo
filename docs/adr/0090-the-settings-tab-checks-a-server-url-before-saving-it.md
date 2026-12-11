# 0090. The settings tab checks a server URL before saving it

- Status: Accepted; amends [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md); amended by [0122](0122-the-settings-tab-switches-between-a-local-and-a-remote-server.md)
- Date: 2026-12-08

## Context

[0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) point 4 leaves room for a free-text row that opens an `Input` over the dashboard. The server URL is one: a wrong value cannot be undone from the TUI, because the next start would not reach any server, and the worker, the live stream and the footer's server label are fixed to the server the TUI started with.

## Decision

1. **`server` is a row of the tab.** `enter` opens an `Input` with the URL, over the dashboard ([0084](0084-the-dashboard-is-a-screen-below-the-modals.md)); `←`/`→` and `space` do nothing on it. A row fixed by `NUDO_SERVER`, or a missing config path, only says so, as the other rows do.
2. **The worker checks the URL before it writes it.** `Effect::SaveServer { url }` runs, in this order: the address (the check of `nudo login`: `http` or `https`, no query or fragment, trailing slashes dropped); `/health` with an anonymous client and a 3 s timeout, which must answer `status == "ok"`; the API level `nudo login` needs (`API_VERSION_DEVICES`); and, when the host is not loopback, the current token on `GET /projects`, where a 401 `unauthorized` or `session_revoked` is refused with ``nudo login <url> <code>``. Only then is `server` saved, with the same `config_file::set` as every row. Nothing is added to `nudod` or to `nudo_core::api`.
3. **A refusal gives the input back.** The footer shows the reason and the `Input` reopens with what was typed.
4. **It applies on the next start.** The effect does not write to the server, and the TUI keeps its worker, its live stream and its label: the message says it applies when `nudo` restarts. Switching servers live, and pairing from the TUI, stay out.

## Consequences

- The footer holds the keys for up to a few seconds while a slow or silent server is asked.
- The token is tried on the new server only when it is not loopback: loopback never needs one ([0049](0049-nudod-speaks-plain-http-behind-a-proxy.md)). A server in open mode accepts any token, so it passes.
- `nudo config set server <url>` and the config file still accept any address; only the tab checks it.

## Alternatives considered

- **Save the typed URL and report a failed check afterwards.** The next start would fail on it.
- **Check on the main thread.** It would freeze the screen for the length of the timeout.
