# 0124. Several remote servers are kept, each with its own token

- Status: Accepted; amends [0122](0122-the-settings-tab-switches-between-a-local-and-a-remote-server.md) and [0048](0048-devices-pair-with-a-single-use-code.md)
- Date: 2026-12-11

## Context

The config file holds one `token`, and 0122 keeps one remote server (`remote_server`). With a second remote server the single token would not open it: switching ends in `needs_pairing`. The check the Settings tab makes before saving a server URL (0090) also tried the token of the client in use, not the one the destination needs.

## Decision

1. **The remote servers are `[[remote]]` entries** of the config file, each with a `url` (required) and, optionally, a `token` of its own:

   ```toml
   server = "https://host.example:7878"   # the active one; without it, Local
   token = "…"                            # optional: the default token (older configs, local nudod)

   [[remote]]
   url = "https://host.example:7878"
   token = "…"

   [[remote]]
   url = "https://other.example:8443"     # no token of its own: uses `token`, or has to be paired
   ```

   Entries are compared by normalized URL; with duplicates the first one wins. `remote` is a list of tables, not a key: `nudo config get|set|unset remote` explains it.
2. **The token in use for a server** is `NUDO_TOKEN`, else the `token` of its entry, else the loose `token`. `Config::token()` is that for `server`, so every client of the CLI and the TUI inherits it.
3. **`remote_server` is no longer written, but still read.** The remotes are the `[[remote]]` entries, then `remote_server`, then `server` if it is remote, without repeats and with no token of their own. The next write of the list materializes those entries in `[[remote]]` and deletes `remote_server`, in the same write. Nothing rewrites the file at startup.
4. **`nudo login` stores the token in its URL's entry** and sets `server`, in one write; it no longer writes the loose `token`, and an existing one is left alone. A second login to the same URL updates the entry.
5. **The Settings tab's check tries the destination's token**, the one kept for that URL, and no longer the one of the client in use.
6. **The Server row of the Settings tab** (a follow-up of this decision): `←`/`→` go through Local and each remote, `enter` adds one, and `d` removes the chosen one after asking. If the check of a remote fails, the cursor stays on it so it can be removed.
7. **Removing a remote only deletes it from the local config.** It does not revoke the device on the server: that is `nudo device rm` there.

## Consequences

- Several remote servers, each with its own token, can be kept and switched between.
- An older config keeps working unchanged: its `token` is the default for every server.
- A removed remote leaves its device paired on the server until it is revoked there.
- Discarded: a token per URL in a separate table. It would split a server's URL and its token in two places that have to be kept in step.
