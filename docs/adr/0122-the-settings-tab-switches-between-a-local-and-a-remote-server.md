# 0122. The settings tab switches between a local and a remote server

- Status: Accepted; amends [0090](0090-the-settings-tab-checks-a-server-url-before-saving-it.md) and [0093](0093-the-settings-tab-edits-the-backup-settings-of-a-local-nudod.md); amended by [0124](0124-several-remote-servers-are-kept-each-with-its-own-token.md)
- Date: 2026-12-11

## Context

The settings tab's Server row was a typed address (0090). Going from a remote server to the local nudod meant typing `http://127.0.0.1:7878`, and going back meant typing the remote address again, since nothing kept it. With a remote server the tab also showed the backup rows and «Start nudod» read-only, the backup values asked of the server with `GET /backup` (0093), though nothing on this machine can change them and «Start nudod» does nothing there.

## Decision

1. **The Server row shows «Local»** for a nudod on this machine (`autostart::is_local`), or the remote server's address, and `←`/`→`/`space` switch between the two. Going to Local writes the remote address to a new client key, `remote_server` (env `NUDO_REMOTE_SERVER`), and removes `server`, so the default local address is used and nudo starts nudod when it needs it; nothing is checked, since nothing may run there yet. Going back saves `remote_server` as `server` with the check of 0090. Without a remote server kept, the arrows say to type one.
2. **`enter` still types an address**, checked as in 0090. A remote one is saved as both `server` and `remote_server`, so it is the one to come back to. The change still takes effect the next time nudo starts.
3. **With a remote server the tab hides the rows of a local nudod**: the five backup rows and «Start nudod» (`Setting::shown`). Whether the server is local is read from the config the tab shows, not from the server the TUI is connected to, so the rows follow a switch before the restart. The tab no longer asks a remote server for its backup settings (`ServerBackup`, `Load::server_backup` and their read-only rows go).

## Consequences

- One remote server is kept. Several, each with its own token, are a task of their own: a single `token` would not open a second server.
- The backup settings of a remote server are seen and changed only where it runs, as with `nudo config` there.
