# Architecture

This document is the map of nudo: what the parts are, where they live, which way the dependencies point, what must stay true, and how to make the usual kinds of change. It describes the code as it is. Where the code is heading, it says so and names the issue that gets it there. It is revised a few times a year, not on every change.

- Vision and roadmap: [docs/PLAN.md](docs/PLAN.md).
- Decisions and their reasons: [docs/adr/](docs/adr/README.md).
- Project rules for agents: [AGENTS.md](AGENTS.md).

## Bird's-eye view

nudo is a to-do list per repo or directory. One server process, `nudod`, owns a SQLite database and serves an HTTP/JSON API plus a server-sent events stream. One client binary, `nudo`, is both the CLI (for people and for AI agents) and a terminal UI. The client works out which project the current directory belongs to and sends the result; the server stores tasks and tells every connected client what changed. Desktop and mobile apps in Flutter are planned as more clients of the same API.

## System map

```text
 AI agents (skills/nudo/)
      │  nudo … --json
      ▼
 ┌─────────────── nudo (crates/nudo-cli) ────────────────┐
 │ CLI: cli.rs → commands/ → output.rs                   │
 │ TUI: tui/ (nudo with no arguments, or nudo tui)       │
 │ both call ▼                                           │
 │ client.rs: one typed method per route (blocking ureq) │
 │ autostart.rs: starts nudod if the local one is down   │
 └────────────┬──────────────────────────▲───────────────┘
              │ HTTP/JSON                │ GET /events (SSE), followed by tui/runtime/live.rs
              ▼                          │
 ┌─────────────── nudod (crates/nudod) ──┴───────────────┐
 │ lib.rs: AppState and the route table                  │
 │ writes.rs: Writer, each write with its event          │
 │ routes/: handlers; error.rs: ApiError                 │
 │ auth.rs: session, or cross_site.rs checks without one │
 │ backup.rs: snapshots after changes and on shutdown    │
 │ purge.rs: purge of deleted tasks, daily               │
 └────────────┬──────────────────────────────────────────┘
              ▼
   nudo_core::Store (store feature) ──► SQLite, WAL mode

 Flutter app (app/, skeleton) ── its own Dart HTTP/SSE client ──► nudod
```

- **One writer.** Only `nudod` opens the database (tests aside), behind an `Arc<tokio::sync::Mutex<Store>>`, locked with `.await` so a request that waits yields its worker thread, and with `blocking_lock` on blocking threads. Agents use the `nudo` CLI. The CLI never writes SQLite, not even in local mode ([0001](docs/adr/0001-central-server-with-offline-outbox.md), [0009](docs/adr/0009-local-mode-autostarts-nudod.md)).
- **One typed client.** `nudo-cli/src/client.rs` has one blocking method per route, used by the CLI and the TUI. The only exception is the `/events` stream, which `tui/runtime/live.rs` follows on its own long-lived connection ([0018](docs/adr/0018-shared-api-types-no-client-crate.md)).
- **Shared wire types** live in `nudo_core::{api, model, backup, project}`.
- **Live refresh.** The handlers that change a task or a project broadcast a `nudo_core::api::Event` on `GET /events`. See [Sync and refresh](#sync-and-refresh).
- **Local mode.** When the configured server is on this machine (the default, `http://127.0.0.1:7878`) and nobody answers, `Client` starts `nudod` in the background and waits for it (`autostart.rs`, [0009](docs/adr/0009-local-mode-autostarts-nudod.md)).
- **Listening.** By default `nudod` listens on `127.0.0.1:7878` (`--listen`/`NUDO_LISTEN`). With `--listen tailscale:<port>` it listens only on the Tailscale IP. In Docker it listens on `0.0.0.0:7878` behind the published port.
- **Authentication** is a bearer token that resolves to a session, required on all existing routes except `/health` when there is a `NUDO_TOKEN` or any session in the database, revoked ones included; `NUDO_TOKEN` is imported at startup as the admin's session ([0048](docs/adr/0048-devices-pair-with-a-single-use-code.md)). A token that is unknown answers 401 `unauthorized` and one whose session was revoked, 401 `session_revoked`. Each session's `last_used_at` is kept in memory and flushed every 10 minutes and on shutdown without waking the backups. Without a token and without sessions (open mode) the tokenless checks of 0027 apply. Unknown routes and wrong methods answer 404/405 without a token. If `nudod` listens outside loopback in open mode, it warns in the log. A new device gets its session by redeeming a single-use code: `POST /devices/pairings` (needs a session; 403 `auth_disabled` in open mode) creates a code that lasts 10 minutes, and `POST /pair`, the only route that needs no session, exchanges it for a token (400 `invalid_code` for any code that is wrong, expired or used). `/pair` is guarded by `cross_site::refusal` without the `Host` check: a foreign `Origin` or a missing `Nudo-Client` is 403 `cross_site`. The first redemption turns sessions on at runtime (`AppState::session_required` is a `watch`) and ends the `/events` streams that were opened in open mode, which have no session to revoke. `nudod device add <name> [--url]` creates a code from the server's shell and never a token. `POST /shutdown` is accepted only from a resolved loopback client with no `X-Forwarded-For`; bodies are limited to 1 MiB (413 `payload_too_large`); `nudod` sets no request timeouts, and on shutdown open connections get 10 s to finish ([0050](docs/adr/0050-nudod-names-the-client-by-its-trusted-proxies.md), [0057](docs/adr/0057-the-shutdown-waits-ten-seconds-for-open-connections.md)). `GET /devices` lists the sessions that are not revoked with `current` marked (the later of the in-memory and the stored `last_used_at`), and `DELETE /devices/{id}` (an id or a fragment; 404, 409 `ambiguous`; revoking twice or oneself is allowed) revokes one and sends its id on a `broadcast` in `AppState`, which ends that session's `/events` streams at once; both are 403 `auth_disabled` in open mode. The client side is `nudo device add <name>` (a code, as text and as a QR of the link `nudo://pair?server=<url>&code=<code>`, `nudo_core::api::PairLink`, a contract with the Flutter app; on a loopback server a warning instead of the QR) and `nudo login <url> [code]` (redeems it with an anonymous client after checking the API level, and saves `server` and `token` in the config file, warning if `NUDO_SERVER` or `NUDO_TOKEN` will override them). `nudod` speaks plain HTTP behind Tailscale Serve or a proxy, with loopback never a credential; the guide is `docs/deploy.md`, with `deploy/vps/` and `scripts/public-smoke.sh` ([0049](docs/adr/0049-nudod-speaks-plain-http-behind-a-proxy.md)).
- **API version.** `/health` answers `api_version` (0 from a server that does not send it); `nudo_core::api::API_VERSION` goes up when a route or field that clients need appears, level 1 means devices and pairing and level 2 dependencies between tasks and the `unblocked` filter, level 3 (`API_VERSION_CLIENT_IDS`) a client-chosen id on `POST /tasks` (200 for an id that exists, [0068](docs/adr/0068-client-chosen-task-id.md)), level 4 (`API_VERSION_REKEY`) `POST /projects/{id}/rekey` ([0071](docs/adr/0071-a-project-follows-a-repo-whose-remote-changes.md)), level 5 (`API_VERSION_STAGES`) task stages ([0072](docs/adr/0072-a-task-has-a-stage.md)), level 6 (`API_VERSION_COMPLETIONS`) `GET /projects/{id}/completions` ([0088](docs/adr/0088-a-projects-completions-arrive-in-utc-quarter-hours.md)). `Client::require_api_version` refuses with `server_too_old` before `nudo login` and `nudo device`; the TUI warns when the levels differ. The server URL may carry a path (a proxy strips it; nudod does not know it), normalized by `client_settings::normalize_server_url`, and a URL with a path is never local ([0051](docs/adr/0051-nudod-publishes-an-api-version.md)).
- **Without a token** (and no session in the database), `nudod` refuses with 403 `cross_site` the requests a web page in a browser on the same machine could make (`cross_site.rs`, [0027](docs/adr/0027-tokenless-nudod-refuses-cross-site-requests.md)). On a loopback bind the `Host` must be `localhost` or a loopback IP, which stops DNS rebinding. A foreign `Origin` is refused, and every method but `GET` and `HEAD` needs the `Nudo-Client` header that `client.rs` sends on every request. `/health` is exempt.
- **Background work in `nudod`**: backups a few minutes after the last change and on shutdown, after the loops end, with a marker in the folder when the stop was clean ([0007](docs/adr/0007-backups-on-change-to-a-folder.md), [0064](docs/adr/0064-a-clean-shutdown-leaves-a-marker-in-the-backup-folder.md)); the purge of deleted tasks at startup and every 24 hours ([0025](docs/adr/0025-purge-soft-deleted-tasks-after-90-days.md)). A background loop that panics shuts `nudod` down, so that the autostart or the container's restart policy starts it again.
- **Configuration.** One file, `~/.config/nudo/config.toml`, is read by both programs (`nudo_core::config`). Environment variables and flags take precedence.

## Crates and dependency direction

```text
nudo-core ◄── nudod      (features = ["store"])
    ▲
    └──────── nudo-cli   (no store; dev-dependencies: nudod, nudo-core/store)
```

- **`nudo-core`** depends on no other crate of the workspace. Without features it holds the model, the API types, project identity, due-date parsing, the config file and the backup types. The `store` feature adds `rusqlite` (bundled SQLite), `refinery` and `tracing`, and with them `store/`, the migrations and `backup/snapshots.rs`. The `json-schema` feature adds `schemars` and `schema.rs` (the JSON Schema of the types that serialize by hand: `Rgb`, `Task`, `Comment`, `TaskLink` and `TaskRef`); only the generator of the Dart types turns it on ([0067](docs/adr/0067-the-dart-wire-types-are-generated-from-nudo-core.md)).
- **`nudod`** depends on `nudo-core` with `store`, plus `axum` and `tokio`. It is the only crate that enables `store` in its normal dependencies, so clients never link SQLite.
- **`nudo-cli`** (binary `nudo`) depends on `nudo-core` without `store`. It talks HTTP through blocking `ureq` and has no `tokio` outside dev-dependencies ([0022](docs/adr/0022-tui-worker-thread-without-optimistic-updates.md)). `nudod` and `nudo-core/store` are only dev-dependencies: the tests run a real server in the test process and inspect its database. The `autostart` test doubles as the `nudod` that `nudo` starts.
- Nothing depends on `nudo-cli`, and `nudod` never depends on `nudo-cli`.

`crate_dependencies_point_inward` in `crates/nudo-cli/tests/architecture/` checks these rules.

## Code map

Each line comes from the module's own `//!` comment where it has one.

### `crates/nudo-core`

- `lib.rs`: the crate root, the build `VERSION` and `machine_name()`.
- `model.rs`: projects, tasks, labels, comments, remote links (`TaskLink`; `LinkKind` and `LinkState` live in `model/link_kind.rs`), dependencies between tasks (`TaskRef`, `Task::depends_on`, `Task::blocks`, `Task::is_blocked`; `model/dependencies.rs`, [0059](docs/adr/0059-tasks-depend-on-other-tasks-and-blocked-is-derived.md)), their ids (`TaskId`, `ProjectId`, `LabelId`, `CommentId`, `LinkId`), colors (`Rgb`, in `model/rgb.rs`) and their filters, patches, counts and search hits.
- `color.rs`: label colors: the palette new labels take their color from, and the black or white text that reads on any color by APCA contrast ([0029](docs/adr/0029-per-project-labels-with-rgb-colors.md), [0075](docs/adr/0075-pill-text-is-black-or-white-by-apca.md)).
- `api.rs`: types that exist only because of the HTTP API: requests, queries, `Event`, `ErrorBody`, `Health`.
- `project.rs`: project identity, which project a directory belongs to. It runs on the client, the side that sees the file system.
- `remote/`: which issue, pull request or web page a URL names (`parse_item_url`, `item_reference`, `RemoteItem`, `source_of`), and the rule a link's URL follows (`validate_url`) ([0038](docs/adr/0038-remote-links-named-by-the-forge.md), [0094](docs/adr/0094-remote-links-known-forges-any-url-shared-by-tasks.md)). `mod.rs` holds the entry points and 0038's rule, which still goes first on the hosts it knew; `forges.rs` the table of forges (hosts, path shapes, canonical hosts: a forge is a row); `web.rs` the identity and the reference of a web link. Pure, so the store, the CLI and a sync derive the same identity.
- `due.rs`: hand-written dates (`today`, `mañana`, `viernes`, `+3d`, `2026-10-20`…) and completion times, in eight languages at all times.
- `config.rs`: the config file shared by `nudo` and `nudod`, the standard locations and the `KEYS` table that `nudo config` derives from.
- `backup.rs`: snapshot types. `backup/snapshots.rs` (store feature) takes, verifies, lists and prunes them.
- `store/` (store feature): database access for projects, tasks, labels, comments, remote links and sessions, used only by `nudod`. `Store` has one `impl` block per file:
  - `mod.rs`: opening the database and applying the migrations (`open`), or only checking that it is at this version and never migrating it (`open_existing`, for `nudod device add`); the connection settings (every `.transaction()` begins `IMMEDIATE`); and what the other files share (`TASK_COLS`, `task_from_row`, `task_conditions`, `check_text`, `json_ids`).
  - `resolve.rs`: project identity on the server side: which project a resolved directory belongs to, and the paths and keys that lead to each project.
  - `projects.rs`: projects: the inbox, listing, renaming and deleting them.
  - `tasks.rs`: tasks: adding, finding, listing, changing, completing, reordering, deleting and restoring them.
  - `completions.rs`: a project's completion history: the quarter hours of UTC with a completed, non-deleted task, grouped in Rust so that the store never uses local time ([0088](docs/adr/0088-a-projects-completions-arrive-in-utc-quarter-hours.md)).
  - `labels.rs`: labels: listing them, creating them on first use, giving them to tasks, reading them with the tasks (one query per listing) and carrying them over by name when a task moves.
  - `comments.rs`: comments on tasks: adding them, finding one by a fragment of its ID, editing its body ([0041](docs/adr/0041-a-comment-body-can-be-edited.md)), deleting them for good and reading them with the tasks (one query per listing) ([0030](docs/adr/0030-task-comments.md)).
  - `links.rs`: links of tasks to issues and pull requests: linking (and registering the source for the task's project, ADR 0039), detaching by a fragment of the link's ID, finding the task of a URL and reading the live links with the tasks (one query per listing) ([0038](docs/adr/0038-remote-links-named-by-the-forge.md), [0039](docs/adr/0039-remote-links-registration-idempotence-and-wrapping.md)).
  - `dependencies.rs`: dependencies between tasks: adding one (refusing a task that depends on itself and a cycle, deleted tasks included; adding it twice is a no-op), removing one, and reading the live tasks at both ends with the tasks (one query per listing). The `unblocked` filter lives in `task_conditions` ([0059](docs/adr/0059-tasks-depend-on-other-tasks-and-blocked-is-derived.md)).
  - `link_sync.rs`: the sync state rule of remote links: what a remote item's new state (`Store::apply_remote_state`) does to its task, completing it when no live link is open and one is closed or merged, and reopening it when a link opens again, only if the sync completed it. No HTTP route: a transport calls it ([0038](docs/adr/0038-remote-links-named-by-the-forge.md)).
  - `search.rs`: full-text search over task titles and notes, and search by task ID.
  - `purge.rs`: removing soft-deleted tasks for good, and giving the space back.
  - `pairings.rs`: the single-use pairing codes: creating one and redeeming it for a session in one transaction ([0048](docs/adr/0048-devices-pair-with-a-single-use-code.md)).
  - `sessions.rs`: the admin and the per-device sessions: tokens (`generate_token`, `hash_token`), adding, finding by hash or by id fragment, revoking and listing sessions, recording when they were used, and importing `NUDO_TOKEN` as one ([0048](docs/adr/0048-devices-pair-with-a-single-use-code.md)).
  - `ids.rs`: task, project, label, comment and link ids as SQLite text, the hyphenated UUID, link kinds and states as text, and colors as an integer.
- `text.rs`: control characters in user text, which ones the store refuses and how clients escape the ones stored before that rule ([0028](docs/adr/0028-control-characters-refused-in-text-and-escaped-on-output.md)).
- `error.rs`: the crate's `Error` and `Result`, and `Rejection`: the invalid inputs that have a stable `reason` and `args` ([0063](docs/adr/0063-invalid-input-carries-a-stable-reason.md)).
- `migrations/`: `V1__init.sql`, `V2__project_keys.sql`, `V3__labels.sql`, `V4__comments.sql`, `V5__remote_links.sql`, `V6__comment_author.sql`, `V7__users_and_sessions.sql`, `V8__pairings.sql`, `V9__due_time.sql`, `V10__task_dependencies.sql`, embedded with `refinery` and applied by `Store::open`; `Store::open_existing` never migrates.
- `build.rs`: the version string with the commit hash.

### `crates/nudod`

- `main.rs`: calls `cli`.
- `cli.rs`: the command line (database, listen address, token, backups, purge, and `device add`, which creates a pairing code in the database without starting the server and never migrates it), in the library so tests can run it from their own binary.
- `lib.rs`: `AppState`, `router()` with every route in one table and the status-code rules for new routes.
- `writes.rs`: `Writer`, the extractor every write route writes through. Its helpers (`write_task`, `write_in_task`, `edit_comment`, `delete_comment`, `write_dependency` (announces both tasks of the pair), `create_task`, `delete_task`, `write_project`, `delete_project`) lock the store, run the route's store call and send the event that fits before releasing the lock; `Writer::emit` is where every event leaves the server.
- `routes/`: the handlers, one module per area: `projects.rs`, `tasks.rs`, `labels.rs`, `comments.rs`, `devices.rs` (listing and revoking devices, creating a pairing code and redeeming it for a session, [0048](docs/adr/0048-devices-pair-with-a-single-use-code.md)), `links.rs` (a task's remote links: linking, unlinking and finding the task that has an item by its URL; 201 for a new link and 200 for one the task already had), `dependencies.rs` (making a task depend on another and stopping it, [0059](docs/adr/0059-tasks-depend-on-other-tasks-and-blocked-is-derived.md); 201 for a new dependency and 200 for one the task already had; each write announces both tasks as `task_updated`), `events.rs` (the `/events` stream, which ends on shutdown and when its session is revoked) and `server.rs` (health, shutdown and backups).
- `error.rs`: `ApiError`, every failure as a status and a JSON `{"error", "code"}` body with a stable code (plus `entity`/`reference` for a lookup, `reason`/`args` for a `Rejection`), including the 404/405 fallbacks.
- `extract.rs`: extractors for JSON bodies, queries and paths that reject with an `ApiError` instead of axum's `text/plain`.
- `client_ip.rs`: who a request comes from: the peer, or the address `X-Forwarded-For` names when the peer is one of the trusted proxies (`--trusted-proxies`, loopback by default), and `Cidr`.
- `attempts.rs`: the in-memory limit on failures per client address (IPv6 by /64) and surface (bearer, `/pair`): 10 in a fixed 10 minutes, then 429 `too_many_attempts`; a full map evicts windows that do not block first ([0050](docs/adr/0050-nudod-names-the-client-by-its-trusted-proxies.md)).
- `auth.rs`: the middleware in front of the API routes: the session behind the bearer token when `NUDO_TOKEN` is set or the database has a session (401 `unauthorized` or `session_revoked`), the checks of `cross_site.rs` when not ([0048](docs/adr/0048-devices-pair-with-a-single-use-code.md)).
- `sessions.rs`: sessions in the server: finding the session of a bearer token, whether one is required (it turns on when the first pairing is redeemed), and keeping `last_used_at` in memory and flushing it every 10 minutes and on shutdown.
- `cross_site.rs`: what a server without a token refuses, the requests a web page could make: a foreign `Host` on loopback, a foreign `Origin`, and writes without the client header. `POST /pair` uses the same checks, without the `Host`, and its own texts.
- `store_guard.rs`: the lock on the store, which publishes the change counter when a write is done, so the backup loop wakes up (but for `AppState::write_unpublished`, which `last_used_at` uses and which counts as already saved when nothing else was pending). `AppState::store` only reads; `AppState::write_unannounced` writes without an event, for the `Writer` and for the writes that are not announced (resolve, the inbox, the purge).
- `backup.rs`: automatic snapshots, a while after the last change and once more on shutdown (`finish_backups`, called by `serve()` after the loops end, which leaves `.nudo-clean-shutdown` when the drain finished and nothing is unsaved). The store is locked only to copy the database (and to rebuild the live search index when the copy finds it out of sync); the copy is verified and renamed outside the lock.
- `purge.rs`: the purge of soft-deleted tasks.

### `crates/nudo-cli`

- `main.rs`: parses the command line, builds the `Client` and `Ctx`, and `dispatch` hands each command its clap arguments struct.
- `cli.rs`: the clap definitions, one `XArgs` struct per command that takes arguments.
- `client.rs`: the blocking HTTP client, one typed method per route.
- `autostart.rs`: local mode.
- `client_settings.rs`: client settings (server, token, auto-start, language, icons, theme, author) and their precedence; the server URL's normalization and `is_loopback`.
- `qr.rs`: a QR code drawn with block characters, for `nudo device add` (`nudod device add --url` has its own helper, because the two binaries share no rendering code).
- `author.rs`: who a comment is written as, resolved on the client: `--author`, `NUDO_AUTHOR`, the `author` setting, the system user's full name, nothing ([0040](docs/adr/0040-a-comment-carries-the-name-of-whoever-writes-it.md)).
- `config_file.rs`: `nudo config`, which edits the config file and keeps its comments.
- `theme/`: the colours and styles of the TUI as a theme ([0045](docs/adr/0045-the-tui-colours-come-from-an-embedded-theme.md)): the format of the theme file (`file.rs`), its resolution for a light or a dark terminal (`resolve.rs`), loading a theme by name or file with its `extends` chain (`load.rs`, the one place that walks it), listing the themes (`list.rs`, for `nudo theme list`; `nudo theme check` goes through `load.rs`), the embedded `default.toml` and `mono.toml`, and `nearest_256`. The only place, with `tui/shared/theme.rs`, that names a colour.
- `commands/`: one file per area (`tasks.rs`, `reorder.rs` (`nudo reorder`), `comments.rs`, `remote.rs` (`nudo remote add|rm|ls|find`), `projects.rs`, `devices.rs` (`nudo device add|ls|revoke`), `login.rs` (`nudo login`), `standup.rs`, `backup.rs`, `config.rs`, `theme.rs` (`nudo theme list|check`)), each with the `Serialize` types of its outputs. `projects.rs` also holds `nudo labels`, which lists a project's labels. `mod.rs` holds `Ctx` (client, `--json`, directory, today, style) and `Ctx::emit`.
- `output.rs`: `emit`, the one place that prints a command's result, as JSON in the output type's `JsonLayout` (the layout each output has always had) or as text for a person; and the human-readable rendering. `output_links.rs` renders a task's remote links (`nudo remote`, and the links block of `nudo show`). `output_deps.rs` renders a task's dependencies (`nudo dep`, the "Depends on" and "Blocks" blocks of `nudo show` and the blocked mark of `nudo ls`). `output_comments.rs` renders a task's comments with their authors (`nudo comment ls` and `nudo comment edit`, and the comments block of `nudo show`). `output/standup.rs` renders the text of `nudo standup`.
- `json_compat.rs` (tests only): the `--json` bytes of every output type, against the `json!` builders they replaced and literal goldens.
- `error.rs`: the CLI's error type and its `Result`, the only ones that commands, the client and the TUI return. Each variant carries the stable `code` that `--json` reports; a hint and the tasks changed before the error wrap it. It also gives the exit code (ADR 0062).
- `report.rs`: what `main` prints on stderr when a command fails, as text with an optional hint or as one JSON object.
- `i18n.rs`: translation with Fluent and the `fl!` macro. The catalogs are in `i18n/<lang>/nudo.ftl`.
- `cloud.rs`: synced cloud folders on this machine, to suggest a backup folder.
- `width.rs`: display width of text in the terminal.
- `tui/`: the terminal UI, described in [TUI: today and target](#tui-today-and-target).
  - `mod.rs`: terminal setup and restore, and `Tty`, the real terminal of the event loop.
  - `runtime/`: the runtime side: the loop, the messages it carries, the worker thread and the effects it runs, the main-thread side of writes, the live stream, `--follow`, the settings that reload, the system's opener for links and `tui.json`. The only folder that talks to the outside world (ADR 0035).
    - `event_loop.rs`: the loop that runs the TUI: draws a frame, reads the keys that came, takes in what the threads in the background sent, and waits for whatever comes next. It also asks the terminal for its colours again (`Io::terminal_theme`) once input settles after a focus report and every two seconds without input, never with input waiting, so the theme follows a switch between light and dark; a terminal that stays silent is not asked again, and over SSH only the focus asks.
    - `msg.rs`: `BgMsg`, what the threads in the background send (the worker's answers, the live events, the places `--follow` reads, the settings that reload), and `Background`, the one channel they send it through.
    - `effect.rs`: `Effect::run`, which calls the server for an `Effect` (`shared/effect.rs`) on the worker thread and returns a typed `EffectResult` with no text in it, reverting an `Undo` entry among them (`reverted`). `Load` and `Search::run` do the same for reloads and searches.
    - `write.rs`: the main-thread side of a write: `begin` remembers what to put back if it fails (`PendingWrite`), `finish` applies the `EffectResult` and puts it into words, and the editor runs here, on the notes or on a comment (`InEditor`). Every text about a write is built here.
    - `worker.rs`: the thread that runs effects, reloads and searches in order, and answers through the background channel, ending with `Response::Gone` if it dies; `InputQueue` queues the keys that wait for a write.
    - `live.rs`: follows `/events` on its own thread, reconnects with a growing pause and renews the stream every `STREAM_MAX_AGE`, sending `LiveEvent`s through the background channel.
    - `follow.rs`: `--follow FILE`, which opens the project of a directory another program writes to FILE, read on its own thread and sent through the background channel.
    - `settings.rs`: watches the config file and the themes folder on its own thread, by a fingerprint of their paths, dates and lengths that must repeat once before it loads, and sends `BgMsg::Settings` with what `tui.density`, `tui.icons`, `tui.blink`, `tui.stage_pill`, `tui.key_hints`, the author and the theme (loaded with `theme::load`) now say, and the `Snapshot` the dashboard's settings tab shows, or why it could not be read, only if that differs from the last one sent; `save` writes one setting of the tab to the config file, refusing a theme that does not load; `lang` and the other keys still need a restart ([0047](docs/adr/0047-the-tui-reloads-its-theme-and-density-while-open.md), [0087](docs/adr/0087-the-tui-writes-config-toml-from-the-dashboard.md), [0089](docs/adr/0089-the-tui-also-reloads-blink-stage-pill-key-hints-and-author.md)).
    - `server_url.rs`: the check the settings tab makes before it saves a server URL: an `http(s)` address, `/health` answering `ok` within 3 s with an API level `nudo login` accepts, and, off loopback, the current token accepted on `/projects`; `save` then writes `server` ([0090](docs/adr/0090-the-settings-tab-checks-a-server-url-before-saving-it.md)).
    - `label_choices.rs`: the questions asked of the server before a label picker opens: the labels of a task's project, and a project's with their open tasks.
    - `backup_dir.rs`: the backups folder row of the settings tab: the check of a typed folder (absolute, UTF-8, made, and a file written and removed) and the save, which unsets the key for an empty text ([0091](docs/adr/0091-the-settings-tab-edits-the-backups-folder-of-a-local-nudod.md)).
    - `server_keys.rs`: what the config and the environment say about the `nudod` settings of the tab (`backup.enabled`, `backup.dir`, `backup.keep`, `backup.days`, `backup.delay`), and `Effect::RestartLocalServer`, which restarts the local nudod once, a second after the last of them was saved ([0093](docs/adr/0093-the-settings-tab-edits-the-backup-settings-of-a-local-nudod.md)).
    - `opener.rs`: whether the TUI runs over SSH (`over_ssh`), and the system's opener (`open` on macOS, `xdg-open` elsewhere), started on a link's address as its one argument, never through a shell, without waiting for it (ADR 0033).
    - `state.rs`: what the TUI remembers between runs, in `tui.json`.
  - `update/`: what each message does to the state. `mod.rs` has `update(&mut App, Msg) -> Option<Effect>`, which hands a key to what is open over the panels (`modal.rs`), to the project dashboard if it is open (`dashboard.rs` and `dashboard/<tab>.rs`) or to the panel with the focus (`list.rs`, `sidebar.rs`, `detail.rs`), and a click, a drag or the wheel to `mouse.rs`. The handlers are free functions over `&mut App`. `delete_question.rs`: the questions asked before deleting a project or a task, with the tasks or subtasks that go with it, or a comment, read by the handlers and by `runtime/write.rs`.
  - `app.rs`: `App`, a composition of the state slices below, and the operations the update handlers change it through.
  - `app/`: the slices of `App`'s state, one per module, each owning its fields and the invariants between them. Their setters are `pub(super)`: outside `app`, state changes only through `App`'s methods. A slice's module also holds the `impl App` block of the operations that drive only that slice (search, changes, undo in `session.rs`, reorders, folding in `folds.rs`, the label filter in `label_filter.rs`, the links between tasks in `links.rs`, moving the selection and scrolling the panels with the wheel or a scrollbar's drag in `scrolling.rs` (`scroll_to`, `ScrollDrag`), and `App::drawn` in `frame_map.rs`). The types the slices hold have modules of their own here too (`frame_map.rs`, `select.rs`, `task_index.rs`), and so do the constructors of an `Effect` that read the app (`effects.rs`: `Effect::set_done(app, …)` and the like).
    - `data.rs`: what the server sent: projects, tasks (with their `TaskIndex`), the older completed ones counted, the paths on this machine, and the latest search results (`Data`).
    - `list.rs`: what the list shows (view, completed filter, label filter, folded sections and parent tasks, today), the rows built from that and the data, and the selection (`ListView`, `Row`, `Subtasks`, `SectionKey`), where a view with a single section is drawn with no header over its tasks and cannot be folded; `list/grouped.rs` sorts the tasks a view shows into sections and under their parents (`Grouped`). `list/siblings.rs` finds the top-level tasks of a task's section, for moving it among them with `J`/`K` (`Siblings`). `list/folds.rs` restores the folded parent tasks that a past session left (`ListView::set_folded`). `folds.rs`: the `impl App` that folds a section or the subtasks of a task. `label_filter.rs`: the labels a task must have to show (`LabelFilter`: all of them, by name ignoring ASCII case; a subtask also shows under a parent that has them), and the `impl App` that opens its picker, sets it and clears it; only the screen changes.
    - `search.rs`: what is searched for and when it goes out (`SearchState`), and the `Search` it asks for (`Search::of`); `reorders.rs`: the `J`/`K` moves not saved yet (`Reorders`); `detail.rs`: the open task, what is highlighted in it (`DetailItem`: a subtask, a comment or a link, and whether the next frame brings it into sight) (`Detail`); `changes.rs`: what other clients changed, highlighted or counted for the footer (`Changes`). `outbox.rs`: the text to put on the clipboard and the address to open that the event loop takes once each (`Outbox`; `App::copy_to_clipboard`, `App::take_clipboard`, `App::take_link_to_open`).
    - `chrome.rs`: theme, icons, the server and its connection, the sidebar, the panel that takes the whole screen, the short ids of the tasks, the footer message and the animation clocks (`Chrome`), and the `impl App` that shows or hides those ids; `maximize.rs`: the `impl App` that puts the list or the open task over the whole screen (`z`) and shows or hides the sidebar (`b`); `session.rs`: the first load, leaving, undo and the home project (`Session`, `LoadState`).
    - `views.rs`: the views the list can show and the completed filter (`View`, `CompletedFilter`); `modal.rs`: what is open over the panels (`Modal`, `Input`, `InputKind`, `is_interrupt`) and `App::key_action` (the action of a key, with `l` on the open task in focus turned into `L`), `App::key_may_write` and `App::key_quits`; `dashboard.rs`: the project dashboard, a layer below the modals (`Dashboard`, `DashboardTab`, ADR 0084), with the focus and the snapshot of its settings tab (ADR 0087); the rows of that tab are `Setting` and `Snapshot` in `shared/settings.rs`; `focus.rs`: the panel with the keys, what they act on and what the footer hints depend on (`Focus`, `Target`, `Viewpoint`, `HintContext`, `App::hint_context`).
    - `frame_map.rs`: what a frame drew, for the state to take in with `App::drawn`: where each panel is, for the mouse (`FrameMap`, `PanelMap`, `Nav`, `HeaderButton`: the gear, the search and its `✕`, each label of the filter and the `✕` that clears them, the completed tasks' filter and its `✕`, and the buttons on the list's top edge that choose the completed tasks, filter by labels and search; the dashboard's « and tabs while it is open; the popup open over the panels and the rows of a label picker, `FrameMap::popup` and `FrameMap::popup_rows`; the rows of the list and the subtasks and comments of the open task line by line, the button that adds a comment, and each scrollbar as a `PanelScroll` in `scrollbars`, with the thumb math ratatui keeps private and its inverse, for dragging it, ADR 0037), and how far each panel and popup is scrolled (`Scroll` and the offsets of the open task and of what is open over the panels). The list either follows the selection or, with `Scroll::list_free`, stays where the wheel or a click left it, kept only from passing the end (ADR 0036).
    - `select.rs`: selecting text with the mouse, in the task detail or in the list (`Selection`; `App` holds the one there is, `App::text_selection`, and this module the `impl App` that reads and changes it), and where the links are in the detail (`Link`, its `LinkPiece`s on each row and where it leads, `LinkTo`: another task or a web, mail or file address).
    - `links.rs`: the `impl App` that finds the short ids in a task's notes and comments that name one other loaded or found task (`App::task_refs`); nothing goes to the server. Following one (`App::follow_link`) opens that task, changing the view, the completed tasks shown, the search, the label filter or the folds as needed, and pushes where the TUI was on the `History` that `-` goes back through (`App::go_back`). `f`/`F` choose one of the links the last frame drew, to a task or a web, mail or file link (`App::step_link`, a `DetailItem::Link` by its place among them), and `enter` follows it (`App::follow_chosen_link`). A web, mail or file link, clicked or chosen, is left for the event loop to open (`App::open_link`, `App::take_link_to_open`), or copied over SSH (ADR 0033).
    - `local_paths.rs`: the `impl App` that looks, outside drawing, for the paths written in the open task's notes and comments (`App::resolve_local_paths`, after each message and each reload), keeps which of them exist in a cache, and adds the ones that do to `TaskRefs` as `file://` addresses ([0080](docs/adr/0080-local-paths-that-exist-are-file-links.md)).
    - `task_index.rs`: tasks found by id without walking the list, and the place of a task among its siblings (`TaskIndex`).
    - `testing.rs`: test-only stand-ins for state no test can reach the way production does.
  - `view/`: drawing, one widget per panel, each built from props that hold only what it shows. `mod.rs` has `draw`, the one part of the view that reads `&App`: it lays the panels out, builds their props from the state, and puts what they drew together into the `FrameMap` it returns.
    - `header.rs`: the top line, the view on the left and, on the right, only news (`Header`): the state while the connection is not up, the API-level warning and the spinner, which is laid out last so that it never decides between one line and two; connected and idle the right side is empty. It also gives the server's line for the sidebar (`header::sidebar_connection`). It holds where its buttons landed. `header_filter.rs`: what the list is searched and filtered by (`FilterProps`), in pieces that never split: the search, typed there with the cursor in it, the labels of the filter as pills and which completed tasks show, each with the `✕` that clears it (the buttons only while the list is on screen). They go at the right of the view's line when they fit there, and else flow onto lines of their own below, a whole piece at a time; a search wider than its line shows the part around its cursor, with a `…` for each side cut.
    - `sidebar.rs`: the logo, the version, the server (under the version, from `header::sidebar_connection`) and the views with their counts, the current one marked (`SidebarView`); a short sidebar scrolls, bringing the current view's own line into sight when it changes (and the logo with it when both fit); `logo.rs`: the logo at its top, drawn a stroke at a time.
    - `list.rs`: the list, scrolled by lines to keep the selection in sight (`TaskList`).
    - `pills.rs`: the pills of a task row (`Pill`, with its `PillKind`: a label's pill is rounded with icons, the app's stage, due and `waiting` are bare text after a mark, ADR 0074 and 0076), and its label ones.
    - `row_layout.rs`: how tall each row of the list is, without building it, with the project before the title in the views of every project (ADR 0076) (`ListRows`, which reads tasks and project names through a `TaskSource`; `App` is the TUI's).
    - `task_row.rs`: a row of the list as drawn, built only for the rows on screen.
    - `detail.rs`: the open task (`DetailPane`); `detail_fields.rs`: how a field's value wraps beside its label, with a linked task's title flowing under its id and a delete button at the end of each dependency's first row (`DetailButton::DeleteDependency`, asking as `del` does); `detail_table.rs`: its fields (id, project, parent, dependencies, dates, links) as a table in a rounded frame, a label column and a value column, whose rows are `Join::Table` and `Join::Layout` (ADR 0070), and without the frame in under 27 columns; `detail_margin.rs`: moves the boxes of the detail a column out into its margin once drawn (`reach_the_margin`), but only the lines the detail lists as its own, the table, the tabs of its sections and the rules across it (`Edge`), never guessing from the characters, so a quote or a table of the notes stays where it is; the dependencies field is labelled "waiting" (`tui-field-waiting`, in the warning colour) while the task waits, through `FieldCell::label_style`; `detail_section.rs`: the title of its subtasks, notes and comments on a tab like a folder's, on a rule across the detail, with a counter and a button; its rows are `Join::Layout`, not copied (ADR 0070); `detail_subtasks.rs`: its subtasks under their header, spaced like the list's tasks in the comfortable density, whose gaps belong on a click to the same subtask as the list's (`gap_owner` in `panel.rs`); `detail_labels.rs`: its labels' pills under the title, and where each one is on screen, for a click to take it off, and its subtasks' pills under theirs, or after their title in the comfortable density when they all fit; `detail_links.rs`: where the links, to other tasks and web, mail and file links, are among its lines; `detail_remotes.rs`: its links to issues, pull requests and web pages after the fields, each as its short reference (`issues/N`, `pulls/N`, `CB-6015`) in the link colour and as an OSC 8 hyperlink, a bulleted list when there are several, with the remote's state, in yellow when it disagrees with the task's own; `detail_comments.rs`: its comments after the notes, oldest first with the newest at the end (ADR 0096), each with its author (in a color of its own, deeper on a light terminal), its local date and time, the pencil and trash buttons at the end of the byline and its Markdown body, under a tab with the button that adds one; a rule with the same button closes the section, shown only once the tab is out of sight (ADR 0077). The highlighted comment has a faint background over its lines, which the detail paints, and either it or a highlighted subtask is scrolled into sight when the highlight has just moved to it. A comment that arrives while the reader is below the tab does not move what is on screen (`CommentAnchor`). With a comment highlighted, `e` opens its body in the multiline input (`InputKind::EditComment`), or in `$VISUAL`/`$EDITOR` when it spans lines, like the notes (`Effect::EditInEditor`), and `del` asks before deleting it (`update/detail.rs`).
    - `footer.rs`: the open input or question, a message, or the key hints (`Footer`), those of the search while it is typed in the header (`tui-search-hint`); `hints.rs`: which hints show and how many fit.
    - `panel.rs`: what the sidebar, the list and the detail share: the frame, the selection bar against it, the scrollbar and the buttons across its top edge (the nav button, the one that puts a panel over the whole screen, the sidebar's fold button, and the list's buttons that choose the completed tasks, filter by labels and search, `list_buttons`); `panels.rs`: which panels a frame draws and where (`Panels`), beside each other or one alone, maximized with `z`, and cut at the right edge when narrower than a panel.
    - `markdown.rs`: the notes of the task detail, Markdown rendered as styled lines, with links, bare URLs, the short ids of known tasks and the local paths that exist underlined, and tables; `markdown_table.rs`: a table's column widths and its grid rows, or the stacked `Header: value` lines when the columns do not fit; `markdown_code.rs`: the tokens of a fenced code block that names a language, by category, cached by block apart from the theme and the width (ADR 0056); `markdown_inline.rs`: task titles as inline Markdown on one line; `hyperlink.rs`: the links the terminal opens itself (OSC 8): which destinations can be one, where their text lands on the rows, and the sequence each of their cells carries once drawn (ADR 0032; a plain click opens them too, ADR 0033), and `dot_underlines`, which dots every underlined cell of the frame on its way to the terminal (ADR 0079); `icons.rs`: the Nerd Font icons of the `tui.icons` setting.
  - `components/`: pieces with their own state and keys, tested without `App`. `mod.rs` has `Outcome<T>`, what a component did with a key, and the selection bar the view shares with them (`with_selection_bar`); `panel.rs` is the frame of the popups (`Panel`: no border, the theme's `popup` surface, a heading with `esc`, an optional subtitle and search field, and the keys on the bottom row, 60 columns wide), which `label_picker.rs`, `picker.rs` and `help.rs` draw their rows in; `text_input.rs` is the text field of the inputs (`TextInput`), in the footer, or in the header for the search; `picker.rs` is the popup that chooses a destination (`Destination`: a project, a parent task, the top level or a task to depend on) by typing part of its name (`Picker`), for `m` (which moves under another task, out of the parent or to another project, ADR 0052), `g` (projects only) and `D` (the open tasks loaded, to make the task depend on one, ADR 0059); `label_picker.rs` is the popup that checks and unchecks a task's labels, or creates one (`LabelPicker`), for `L` (and `l` with the open task in focus), the labels to filter the list by (`LabelPurpose::Filter`), for `l`, and the labels of a task being added (`LabelPurpose::Draft`), for the «more…» button of the new-task input; `confirm.rs` is a yes/no question in the footer with the action a yes returns (`Confirm`); `help.rs` is the help popup, scrolled while it does not fit (`Help`).
  - `shared/`: the leaves, read by more than one of the state, the update handlers, the components, the view and the runtime, and importing nothing from the TUI but each other.
    - The vocabulary the layers share (ADR 0035), as data, its behaviour in the layer it belongs to: `effect.rs` (`Effect`, the work a key handler asks of the outside world with its data already read from the app, and `Effect::writes`; the data of a `Search`), `undo.rs` (what `u` can take back, computed from the task before a change and the task the server answers with: `Undo::between`, and `Undo::labels` for the labels a change asked for), `msg.rs` (`Msg`, what the user did: a key, a click, a drag or the wheel with when it came, pasted text; and `read`, which tells what a terminal event is to the event loop), `live.rs` (what the live stream announced: `TaskChange`, `ChangeKind`, and `Offline`, why it is down).
    - `keymap.rs`: the key table that key handling, the footer hints and the help popup all read.
    - `text.rs` (wrapping and truncating), `theme.rs`, `dates.rs`, `at_date.rs` (the `@date` that can end a new task's title), `anim.rs` (when the spinner and the sidebar logo move, read by both `App::tick` and the view), `pill.rs` (a short label in a colored box, such as a label, drawn by the view and by the label picker), `links.rs` (bare URLs, short ids and local paths in text, `TaskRefs`, the short ids that name a known task and the paths that exist, and `OpenUrl`, the only kind of address the terminal is sent as a hyperlink or the system's opener is handed, made only by `OpenUrl::parse`), `layout.rs` (the panels' widths and least widths, `SIDEBAR_MIN_WIDTH` among them, read by the event loop and the view).
  - `tests/`: TUI logic and rendering without a terminal or a server.

Tests live next to the code they test: `nudo-core/tests/` (store, backups, project resolution), `nudod/tests/api.rs` (every route, in the test process), `nudo-cli/tests/cli.rs` (the binary against a real `nudod`), `nudo-cli/tests/autostart.rs`, the round-trip tests inside `client.rs`, and `nudo-cli/src/tui/tests/`. `nudo-cli/tests/architecture/` holds the fitness tests for the rules in this document.

Files over the size budget (see [Rules and budgets](#rules-and-budgets)) are the exceptions listed in `BUDGETS` (`nudo-cli/tests/architecture/budgets.rs`), each ratcheted down.

## Data model

From the migrations in `crates/nudo-core/migrations/`:

- `projects(id, key UNIQUE, name, kind, created_at, updated_at, archived_at)`. `kind` is `git`, `dir` or `inbox`.
- `project_keys(key PRIMARY KEY, project_id)`: more keys of a project besides `projects.key`, the other remotes of a repo ([0023](docs/adr/0023-identify-a-repo-by-all-its-remotes.md)). A key points to a single project.
- `project_paths(machine, path, project_id)`, keyed by `(machine, path)`: the known paths of each project, per machine. A path points to a single project ([0010](docs/adr/0010-project-identity-from-repo-root-and-remote.md), [0015](docs/adr/0015-second-machine-link-adds-a-path.md)).
- `tasks(id, project_id, parent_id, title, notes_md, due_date, due_time, completed_at, position, created_at, updated_at, deleted_at)`.
  - `parent_id`: subtasks, one level in the UIs; the schema allows more.
  - `position` (`REAL`): manual order among siblings, computed by the server ([0019](docs/adr/0019-manual-order-with-server-computed-positions.md)).
  - `deleted_at`: soft delete. Deleted tasks are hidden from every client and purged after 90 days ([0025](docs/adr/0025-purge-soft-deleted-tasks-after-90-days.md)). Deleting a project is permanent ([0016](docs/adr/0016-project-delete-is-permanent-and-tui-only.md)).
  - `due_date` is a date without a time. `due_time` is an optional local wall-clock time (`HH:MM:SS` text, minute precision) of that day, only set with a `due_date`; `due_date` stays the day for views, sections, filters and the overdue count ([0054](docs/adr/0054-a-due-date-with-a-time-is-a-local-wall-clock-time.md)).
- `labels(id, project_id, name, color, description, created_at, updated_at)`, unique by `(project_id, name COLLATE NOCASE)`: the labels of each project ([0029](docs/adr/0029-per-project-labels-with-rgb-colors.md)). `color` is `0xRRGGBB` as an `INTEGER`, sent as `"rrggbb"` on the wire. A label is created the first time a task of its project names it and stays when no task has it.
- `task_labels(task_id, label_id)`, keyed by both: the labels of each task, always of the task's project. Rows go with their task or label (`ON DELETE CASCADE`).
- `comments(id, task_id, body_md, author, created_at)`: comments on tasks, Markdown, read oldest first and sent inside each task ([0030](docs/adr/0030-task-comments.md)), each with the free-text name of whoever wrote it, empty for none ([0040](docs/adr/0040-a-comment-carries-the-name-of-whoever-writes-it.md)). Deleted for good, and with their task (`ON DELETE CASCADE`).
- `task_links(id, task_id, source, kind, remote_id, url, title, state, state_at, completed_task_at, created_at, updated_at, detached_at)`, unique by `(source, kind, remote_id)`: the links of tasks to remote items ([0038](docs/adr/0038-remote-links-named-by-the-forge.md)). An item belongs to one task for good: detaching sets `detached_at` and leaves the row as a tombstone, which linking the item again reuses. Only live links are sent, inside each task, oldest first. Rows go with their task (`ON DELETE CASCADE`). `state`, `state_at` and `completed_task_at` are for a sync, which does not exist yet; `Store::apply_remote_state` holds the rule it will apply.
- `task_dependencies(task_id, depends_on_id, created_at)`, primary key `(task_id, depends_on_id)`, `task_id <> depends_on_id`: the task `task_id` waits for `depends_on_id` ([0059](docs/adr/0059-tasks-depend-on-other-tasks-and-blocked-is-derived.md)). Rows go with either task when it is purged and with its project (`ON DELETE CASCADE`); soft-deleting a task leaves them, and reads skip the deleted ones. "Blocked" is derived: an open task with a live, open dependency.
- `project_remotes(source PRIMARY KEY, project_id)`: the sources a sync would import into each project, registered when a link is added ([0039](docs/adr/0039-remote-links-registration-idempotence-and-wrapping.md)). Rows go with their project (`ON DELETE CASCADE`).
- `users` (an initial admin, created when the first session is) and `sessions(token_hash UNIQUE, user_id, device_name, from_env, created_at, last_used_at, revoked_at)`, one row per device or for `NUDO_TOKEN` (migration `V7`, [0048](docs/adr/0048-devices-pair-with-a-single-use-code.md)); only the SHA-256 of a token is stored. `pairings(code_hash UNIQUE, device_name, created_at, expires_at, used_at)`, the single-use codes (8 characters of Crockford base32, 10 minutes; migration `V8`): only the hash of the normalised code is stored, and it is redeemed with one `UPDATE ... WHERE used_at IS NULL AND expires_at > now` in the transaction that creates the session. Creating a code deletes the used and expired ones.
- `tasks_fts`: an FTS5 external-content table over `title` and `notes_md`, kept in sync by triggers, with `unicode61 remove_diacritics 2`.
- IDs are UUIDv7 text and timestamps are UTC text ([0001](docs/adr/0001-central-server-with-offline-outbox.md)). In the code a task id is a `TaskId`, a project id a `ProjectId`, a label id a `LabelId`, a comment id a `CommentId` and a link id a `LinkId`, written the same way.
- Measured on 2026-11-15 (#533), on a copy of the production snapshot (682 tasks) and on that copy grown to 5,419 tasks (3,000 open, 2,000 completed, 419 deleted): no index is added for the task list orders, for `deleted_at`, or for `project_id` in `project_paths`/`project_keys`. At 5,419 tasks the slowest list query, every open task in `ORDER BY project_id, position, id`, takes about 6 ms, most of it reading the 3,000 rows; an index on `(project_id, position, id)` made it no faster. A completed page of 100 takes under 2 ms, and the purge about 3 ms. `delete_project` on a project of 2,332 tasks takes about 40 ms before the commit. That time goes to deleting the tasks and their `tasks_fts` entries, and the search index alone accounts for about 14 ms of it. The scans of `project_paths` and `project_keys` take about 0.1 ms each, and indexes on them changed nothing. Re-measure before adding one of these indexes.

## Sync and refresh

- Every change is an HTTP request to `nudod`. The handler writes through a `Writer` (`nudod/src/writes.rs`), which runs the store call and broadcasts, still under the store lock so events go out in commit order, an `Event` (`TaskCreated`, `TaskUpdated`, `TaskDeleted`, `ProjectUpdated`, `ProjectDeleted`) to every `/events` subscriber; a subscriber that fell behind gets `Resync`. Three writes send nothing: `POST /projects/resolve` and `GET /projects/inbox`, which may create a project, and the purge, because deleted tasks are already hidden. The CLI does not follow events.
- `nudo` sends a `Nudo-Session-Id` header on every request (`api::SESSION_HEADER`, added in `Client::prepare`): one UUID per process, a TUI run or a CLI command. The `Writer` echoes it as `session_id` in the data of the events the request causes (`api::EventEnvelope`). A missing or malformed header is ignored. It is not a credential.
- The TUI follows `/events` in `tui/runtime/live.rs` and drops the events whose `session_id` is its own: the reload after its own write already shows them. An event without `session_id`, from an older server or a client that sends none, counts as someone else's; with a server too old to echo it, the TUI highlights its own changes too.
- Every other event is a notice that the data is stale. The event loop asks the worker for a full reload once the notices have stopped for 300 ms, and at most 1 s after the first of them (`Reloads`, `RELOAD_DEBOUNCE` and `RELOAD_CAP` in `tui/runtime/event_loop.rs`). Reloads coalesce: at most one is on its way and one more is wanted. There is no client cache patched by events: a reload replaces the data.
- Every reload and every write takes the next number of the worker's generation counter (`tui/runtime/worker.rs`). A reload's answer is applied only while its number is still the latest and its `Load` still matches the view; otherwise it is dropped and another reload is wanted. A task change from another client is tagged with the number of the next reload (`Worker::next_generation`) and highlighted once a reload of that number or a later one lands.
- The TUI's writes go through `tui/runtime/worker.rs`, one thread, in order. Keys that may write wait in `InputQueue` for the write before them and its reload; moving around and typing go ahead. A `space` on the task whose toggle is still on its way, with nothing waiting, is dropped, so a held key does not queue toggles. If the reload after a write fails, one more is asked for. Updates are not optimistic, except `J`/`K`, which move the task on screen at once and put it back if the write fails ([0019](docs/adr/0019-manual-order-with-server-computed-positions.md)).
- Decisions: [0022](docs/adr/0022-tui-worker-thread-without-optimistic-updates.md) and [0026](docs/adr/0026-full-reloads-with-sse-notices.md).

## Invariants

| Invariant | Decision | Checked by |
|---|---|---|
| Only `nudod` writes SQLite, its `nudod device add` subcommand included; agents go through the `nudo` CLI. | [0009](docs/adr/0009-local-mode-autostarts-nudod.md) | Partly: `crate_dependencies_point_inward` (`nudo-cli/tests/architecture/`) checks that only `nudod` enables the `store` feature in normal dependencies. |
| Never edit an applied migration; add a new `V<n>__<name>.sql`. | | `applied_migrations_are_unchanged` (`nudo-cli/tests/architecture/`) compares them with a list of hashes. At runtime, refinery refuses to run when an applied migration changed. |
| "Today" comes from the client (its time zone), never from the server. `nudod` knows no "today"; the purge counts elapsed time, which is not a calendar day. | [0021](docs/adr/0021-languages-fluent-slang-none-in-nudod.md), [0025](docs/adr/0025-purge-soft-deleted-tasks-after-90-days.md) | `nudod_knows_no_today` (`nudo-cli/tests/architecture/`), a text scan: `nudod/src` and `nudo-core/src/store` name neither `Local` nor `due::`. |
| Project identity is resolved client-side (`nudo_core::project`); the server only receives the result. | [0010](docs/adr/0010-project-identity-from-repo-root-and-remote.md) | `the_server_does_not_resolve_project_identity` (`nudo-cli/tests/architecture/`), a text scan: `nudod/src` and `nudo-core/src/store` name neither `project::resolve`, `resolve_with` nor `process::Command`, except the allowlisted `tailscale` call. |
| User-visible CLI and TUI text lives in `crates/nudo-cli/i18n/<lang>/nudo.ftl` and is read with `fl!`. `--json` is not translated. `nudod` and the database know no language. | [0021](docs/adr/0021-languages-fluent-slang-none-in-nudod.md) | `fl!` checks ids and arguments against the English catalog at compile time. `i18n::tests::every_language_matches_the_english_ids_and_variables`. Literals: nothing yet. |
| Wire types live in `nudo_core::{api,model,backup,project}`, and new fields need `#[serde(default)]`. `nudod` and `nudo` never build or read API JSON by hand. The CLI and the TUI call `client.rs`, which has one typed method per route; only `tui/runtime/live.rs` follows `/events` on its own. | [0018](docs/adr/0018-shared-api-types-no-client-crate.md) | `#[serde(default)]`: `wire_types_accept_their_minimal_payloads` and `every_wire_type_has_a_minimal_payload` (`nudo-cli/tests/architecture/`). The rest, by text scans in the same folder: `only_the_client_speaks_http` (in `nudo-cli`, only `client.rs` and `tui/runtime/live.rs` name `ureq`) and `nudod_builds_no_json_by_hand` (no `json!` or `serde_json::Value` in `nudod/src` outside tests). |
| Tasks are soft-deleted. The only permanent deletes are deleting a project and the purge. Comments are not tasks: they are deleted for good ([0030](docs/adr/0030-task-comments.md)). | [0001](docs/adr/0001-central-server-with-offline-outbox.md), [0016](docs/adr/0016-project-delete-is-permanent-and-tui-only.md), [0025](docs/adr/0025-purge-soft-deleted-tasks-after-90-days.md) | Store tests in `nudo-core/tests/store.rs` (delete, restore, purge). |
| Without a token (and no session in the database, [0048](docs/adr/0048-devices-pair-with-a-single-use-code.md)), `nudod` refuses what a web page could send: a foreign `Host` on a loopback bind, a foreign `Origin`, a write without `Nudo-Client` (`nudo_core::api::CLIENT_HEADER`). Every client sends that header on every request. | [0027](docs/adr/0027-tokenless-nudod-refuses-cross-site-requests.md) | `nudod/tests/api.rs` (`a_tokenless_*`, `tokenless_writes_need_the_client_header`, `with_a_token_*`), the unit tests in `nudod/src/cross_site.rs`, and `every_request_carries_the_client_header_the_session_and_the_token` in `client.rs`. |
| Stored text has no control characters: titles and project names none at all (nor bidi overrides and isolates), notes only line breaks and tabs (`nudo_core::text`). Text from before the rule is never printed raw: the CLI escapes each field as `\u{1b}` (`escape_line`, `escape_notes`, `i18n::project_name`), and ratatui drops control characters in the TUI. | [0028](docs/adr/0028-control-characters-refused-in-text-and-escaped-on-output.md) | Store tests in `nudo-core/tests/store.rs`, `store/tasks.rs` and `store/search.rs`, `control_characters_*` in `nudod/tests/api.rs`, `text_stored_before_the_rule_prints_escaped_and_can_still_be_edited` in `nudo-cli/tests/cli.rs`, and `tui/tests/control_chars.rs`. New output paths that skip the escape: nothing yet. |
| Every error carries a stable `code` (`ErrorBody.code` on the API, the CLI's `Error` for `--json`). The wording may change; the code does not. Backup failures carry no path or SQLite text either (`BackupError::client_message`); the detail stays in the log. A refusal with a named `reason` also carries its `args`, so that a client words it in its own language. | [0021](docs/adr/0021-languages-fluent-slang-none-in-nudod.md) | Codes asserted in `nudod/tests/api.rs` and `nudo-cli/tests/cli.rs`. |

## What deliberately does not exist

- **An async client or `tokio` in `nudo`.** One worker thread with blocking `ureq` ([0022](docs/adr/0022-tui-worker-thread-without-optimistic-updates.md)).
- **A `nudo-client` crate.** `Client` stays a module of `nudo-cli` until a second Rust consumer appears ([0018](docs/adr/0018-shared-api-types-no-client-crate.md)).
- **Optimistic updates** in the TUI, apart from the `J`/`K` reorder ([0022](docs/adr/0022-tui-worker-thread-without-optimistic-updates.md), [0019](docs/adr/0019-manual-order-with-server-computed-positions.md), [0026](docs/adr/0026-full-reloads-with-sse-notices.md)).
- **CLI writes to SQLite**, even in local mode ([0009](docs/adr/0009-local-mode-autostarts-nudod.md)).
- **A CLI command that deletes a project**, so that an agent cannot delete one ([0016](docs/adr/0016-project-delete-is-permanent-and-tui-only.md)).
- **A `.nudo` marker file** in projects ([0014](docs/adr/0014-moved-projects-repaired-with-nudo-link.md)).
- **A project hierarchy.** Nested directory projects are independent; the nearest wins ([0017](docs/adr/0017-nested-directory-projects.md)).
- **Merging projects** that share a key ([0023](docs/adr/0023-identify-a-repo-by-all-its-remotes.md)).
- **Languages in `nudod`** ([0021](docs/adr/0021-languages-fluent-slang-none-in-nudod.md)).
- **A normalized client cache** patched by responses or events: the TUI reloads in full ([0026](docs/adr/0026-full-reloads-with-sse-notices.md)).

Decided but not built yet: the offline outbox ([0001](docs/adr/0001-central-server-with-offline-outbox.md)), multi-user ([0012](docs/adr/0012-multi-user-within-an-instance.md)), push notifications ([0013](docs/adr/0013-push-notifications-through-own-gateway.md)) and the Flutter desktop app ([0020](docs/adr/0020-flutter-for-desktop-and-mobile.md)). The mobile app exists as a skeleton ([0069](docs/adr/0069-app-stack.md)): `app/` (Flutter, layers `presentation` / `domain` / `services` / `infrastructure`, Riverpod, auto_route) and `app/packages/nudo_api/` (pure Dart: the wire types, generated from `nudo-core` by `crates/nudo-core/tests/dart_types.rs` and committed in `lib/src/wire/`, with their fixtures in `test/fixtures/wire/`; the client and SSE are not there yet; `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types` regenerates them, then `dart run build_runner build` and `dart format` in the package); CI runs Rust or Flutter only when their files change, with `check` as the gate.

## TUI: today and target

### Today

```text
terminal events ─► runtime/event_loop.rs ─► msg::read → Msg → InputQueue → update(&mut App, Msg)
                        │                   (update/: Modal, keymap::Action)
                        │                         │ changes state     │ returns Option<Effect>
                        │                         ▼                   ▼
                        │                   view::draw(&App)    worker.rs: InputQueue, Worker
                        │                   → FrameMap              write::begin(&Effect) → PendingWrite
                        │                   → App::drawn            Effect::run(&Client) → EffectResult, on the worker thread
                        │                                           write::finish(EffectResult) → App, text with fl!
worker.rs ── answers ───┤ BgMsg, through one channel (Background),
live.rs ── events ──────┤ drained each time the loop wakes up
follow.rs ── projects ──┤
settings.rs ── density, theme ─┘
```

- `App` (`app.rs`) holds all the state, as a composition of slices (`app/`), every field private. The view, the worker and the tests read a slice through its getter (`app.list().view()`, `app.chrome().theme()`); they and the update handlers change state only through `App`'s methods. The rows of the list are kept rather than built at every key, and `ListView` owns everything they are built from: every change to one of its fields rebuilds them before it returns, a change to the `Data` they are built from returns a `#[must_use]` `RowsStale` that only `App::data_changed` takes (rebuilding them), and every rebuild returns a `#[must_use]` `RowsChanged` that only `App::rows_changed` takes (keeping the open task on the selection). Dropping either token is a warning, which fails CI. A debug build checks the rows against a fresh build whenever the view or a test reads them (`App::rows`). What is open over the panels is one `Modal` (`None`, `Input`, `Confirm`, `Help`, `Pick`, `Labels`, `AddLabels`), and `update::dispatch_key` hands the key to it first (`update/modal.rs`). Each variant holds a component: an `Input` keeps what the input is for (`InputKind`) and hands the keys to a `TextInput`; `Modal::Confirm` holds a `Confirm<Effect>`, built by `delete_question` and opened with `App::ask`; `Modal::Help` holds a `Help`; `Modal::Pick` holds a `Picker`, which keeps what choosing a project does (`Purpose`) and the names it shows, renamed by `App::set_data` on every reload. `update/modal.rs` takes the component out of the `Modal` while it handles the key, acts on the `Outcome` and puts it back while it stays open, and the view draws them through the component.
- Input goes through `Msg` (`shared/msg.rs`). The event loop reads each terminal event with `msg::read`, and `InputQueue` (`runtime/worker.rs`) holds the messages and hands each one to `update::update` once it can go through. With nothing open over the panels, `update` turns a key into an `Action` and hands it to the module of the panel with the focus: `list.rs` sends each group of actions to a function of its own, `sidebar.rs` and `detail.rs` handle their own keys and send the rest to `list.rs`. Every key ends the text selected in the detail, and the detail follows the selection after every key and click. The handlers are free functions over `&mut App`: they read through its getters and change state only through its operations (`set_focus`, `open`, `take_modal`, `set_view`, `move_selection`, …), never through a field, so `App` and its slices depend on nothing in `update/`. A click, a drag or the wheel goes to `mouse.rs`, against the panels of the last frame (`App::frame_map`), and only with nothing open over them (the new-task input is one exception, ADR 0042: it captures the mouse for the row of date buttons below it, `FrameMap::add_chips`, and a left click on one does what `space` does (writes its date, or toggles its label), while any other click and the wheel are ignored; the dashboard is the other, ADR 0085: with no modal over it, a left click on its « closes it and one on a tab or on the `‹`/`›` beside them shows that tab, `mouse::dashboard` against `FrameMap::dashboard_close` and `FrameMap::dashboard_tabs`, and anything else is ignored; a popup, `Modal::is_popup`, is a third, ADR 0086: a press outside it, `FrameMap::popup`, does what `esc` does, one on a row of a label picker, `FrameMap::popup_rows`, checks or unchecks it (or creates the label on the row that creates one), any other press inside it does nothing and the wheel reaches it as `↑` and `↓`, with nothing behind it getting the mouse; and the search input, typed in the header, is the last: a press closes it, keeping what is searched for, and then acts as with nothing open, so `App::mouse_may_write` lets it wait for the writes before it, while the wheel scrolls under it and leaves it open): `mouse` sends each kind of event to a function of its own. The wheel scrolls the panel under it by `WHEEL_LINES` and never moves the selection, the highlight or the focus (ADR 0036): the list stays where it is until a key or a jump brings the selection back, and a click on one of its rows leaves it there too, so that a double click finds the same row; a press acts on the button or the panel under it (`press_nav`, `press_sidebar`, `press_list`, `press_detail`), and on a row of the list or a subtask of the open task one click selects or highlights it and a double click opens it, one click on a comment of the open task highlights it, and one anywhere else but the scrollbars takes the highlight off, and one on the button of its comments opens the input of a new one, while one click on the `⏵`/`⏷` marker of a task with subtasks folds or unfolds them, and a click on a button of the header or of the list's top edge (`FrameMap::header`) opens the dashboard (the gear), opens the search again or clears it, opens the label filter, takes a label off it or clears it, or moves the completed tasks' filter on (as `c`) or hides them; dragging over the open task selects its text, and letting go copies it; dragging over the id or the title of a task of the list does the same on the text each task drew (`FrameMap::list_text`, `update/mouse_list.rs`, ADR 0060), kept inside that task, with the list still, and a `TextPanel` in the `Selection` keeps one panel's selection out of the other; letting go where it was pressed, on the short id of another task in its text, follows that link (`App::follow_link`), and on a web, mail or file link, with no modifier held, opens it (`App::open_link`). A press on a scrollbar's track (`FrameMap::scrollbar_at`) holds it instead (ADR 0037): dragging scrolls its panel with `App::scroll_to`, as the wheel does, and letting go, another press, something opening over the panels or the scrollbar going away lets go of it; `msg::read` lets pointer moves through only while one is held, as a move without the button also lets go.
- What the threads in the background send is a `BgMsg` (`runtime/msg.rs`): the worker's `Response`s, the live stream's `LiveEvent`s, the places `--follow` reads and the settings that reload. They all come through one channel, `Background`, which the event loop drains each time it wakes up, in the order they came: `Worker::receive` takes in an answer, `on_live` a live event, `App::follow` a place and `App::set_density` and `App::set_theme` (with the theme `restyled`) the reloaded density and theme (a failed reload only says so in the footer), and then `Worker::send_due` sends what is due. The worker thread holds a guard that sends `Response::Gone` as it ends, a panic included, so its death is a message, never a channel that disconnects. Keys are not among them: they are read on the loop's own thread, so that `$EDITOR` gets them while it runs, and the loop's one wait is for keys, as long as `Timers::wait` says (`BUSY_POLL` while work is on its way, so that it shows when it arrives).
- `shared/keymap.rs` maps keys to `Action`s. The key handler turns an action into an `Effect` (`shared/effect.rs`) with everything it needs read from the app (the task before a change, a project's name, the parsed date; `app/effects.rs`). `runtime/worker.rs` runs it on the worker thread with `Effect::run` (`runtime/effect.rs`) and holds back the keys whose `Action::may_write` is true while a write is on its way (`InputQueue`). The typed `EffectResult` comes back to `write::finish` (`runtime/write.rs`), which applies it and builds the footer text; `Undo` entries are computed from the task before and after (`Undo::between`).
- The view (`view/`) only reads `&App`, and only in `view/mod.rs`: each panel is a widget drawn from its own props (`HeaderProps`, `SidebarView`, `TaskList`, `DetailPane`, `FooterProps`), so it can be tested with a plain `Buffer` and no `App`. `view::draw` returns a `FrameMap` (`app/frame_map.rs`): where it drew each panel, for the mouse, and the scroll offsets it settled for what it drew (the selection in sight, the end not passed). The event loop gets it from `Io::draw` and hands it straight to `App::drawn`, which keeps the offsets (the list's and the sidebar's in `App`, the open task's in its `Detail`, an input's, the picker's and the help's in their component) and the map for the clicks. Nothing in `App` or its components is a `Cell` or a `RefCell`.
- The event loop (`runtime/event_loop.rs`) reaches the terminal, the clipboard, the editor, the system's opener, `tui.json` and the date only through the `Io` trait; `Tty` in `mod.rs` is the real one. What it decides (how long to wait for keys, when live events reload, what each event does) is in pure functions of the app and the time.
- Tests in `tui/tests/` build an `App` with the `Fixture` builder (`tui/tests/fixture.rs`), hand it messages with `Fixture::update` and `Fixture::press`, or with `handle_key`, `handle_mouse` and `handle_paste` (the `Drive` trait of `tui/tests/mod.rs`), each one `Msg` through `update` as the input queue sends it, and render with ratatui's `TestBackend` through one `draw` helper (`tui/tests/mod.rs`) that hands each frame to `App::drawn`, as the event loop does. They never write a field of `App`, whose fields are private: data goes in through the worker's load result (`Loaded::apply`), the settings, the terminal width and the load state through the setters `tui::run`, the event loop and the worker call, the few states no test reaches that way (such as the connection) through the test-only stand-ins in `tui/app/testing.rs`, and the rest through keys. `tui_tests_do_not_write_app_fields` (`nudo-cli/tests/architecture/`) checks it. The event loop itself runs in `tui/tests/event_loop.rs` on `FakeIo` (`tui/tests/fake_io.rs`), a scripted terminal over a real worker and an in-process `nudod`.

### Target (the destination, not the first step)

```text
crates/nudo-cli/src/tui/
  mod.rs          terminal setup and restore
  event_loop.rs   collect Msg → update → effects → draw
  shared/         enum Msg (inputs) and enum Effect (outputs), with the other leaves
  state/          state slices, each owning its invariants: data, list, detail, search, reorder, chrome
  update/         one file per focus: list, sidebar, detail, mouse
  components/     state + handle_key + widget + tests: text_input, picker, label_picker, confirm, help, and panel, the frame of the popups
  view/           pure widgets that don't write state: sidebar, list, detail, footer, header
  worker.rs       I/O thread: Effect → Msg
  live.rs follow.rs settings.rs   Msg producers
  keymap.rs theme.rs text.rs markdown.rs markdown_inline.rs markdown_table.rs select.rs pill.rs dates.rs anim.rs   (leaves)
```

#471 put the runtime side in `tui/runtime/`, the leaves in `tui/shared/`, the types the slices hold in `tui/app/` and the view-only helpers in `tui/view/`, leaving only `mod.rs` and `app.rs` at the top of `tui/`.

T12 (#414) put the slices under `tui/app/` rather than `state/`: the module `state` already held what is remembered between runs (now in `tui/runtime/`), and as children of `app` the slices can keep their setters `pub(super)`.

T13 (#415) kept two kinds of message: `Msg`, what the user does, which `update` takes without the worker or the clock, and `BgMsg`, what the worker, `live.rs` and `follow.rs` send, which the event loop takes, as an answer needs the `Worker`. The effects are `Effect`, in `effect.rs` (T18, #420). #529 made the role folders layers (ADR 0035): `Msg`, `Effect` and the rest of the vocabulary they share moved to `shared/`, and only `runtime/` talks to the outside world.

The milestone issues that move the code there:

| Issue | What it moves |
|---|---|
| #404 (T05) | A `Fixture` builder, so tests stop writing `App` fields. |
| #405 (T26) | The event loop's decisions into pure, tested functions. |
| #406 (T27) | `Action::may_write` into the keymap table; `written_by` and `Job::writes` made exhaustive. |
| #407 (T06) | The names in the [glossary](#tui-and-cli). |
| #408, #409, #410 (T07–T09) | `components/`: text input, project picker, confirmations and help. |
| #411 (T10) | Drawing returns a `FrameMap` instead of writing `Cell`/`RefCell`; animation timing to `anim.rs`. |
| #412 (T22) | Snapshots of the key screens, before the render moves. |
| #413 (T11) | `ui.rs` into `view/`, one widget per panel. |
| #414 (T12) | `App` into slices under `app/`, with `ListView` owning the rows. |
| #415 (T13) | Input through `Msg` and the `update/` handlers; the worker's answers, the live events and `--follow` through one channel of `BgMsg`. |
| #416 (T14), #418 (T16) | The sync decision ([0026](docs/adr/0026-full-reloads-with-sse-notices.md)) and its implementation: events as reload notices, stale reloads discarded by generation, own writes recognised by a session id. |
| #419 (T17) | The worker's flags that exclude each other into `ReloadState`, `ReloadWanted` and `WriteState`. |
| #420 (T18) | `Command` and `Job` merged into one `Effect`. |

## Rules and budgets

- **One direction: the role folders are layers** (ADR 0035). A module imports from its own folder and from those below it: `shared/` from nothing, `components/` from `shared/`, `app/` from both, `update/` and `view/` from those three, `runtime/` from everything but `view/`, and `tui/mod.rs`, the one that draws, from everything. Only `runtime/` (and `tui/mod.rs`) names `crate::client`, `ureq`, `std::fs`, `std::process` or `std::net`. `update` does no I/O and returns `Effect`s. The view writes nothing: it returns what it settled (scroll offsets and the frame's geometry, today's `FrameMap`) and the state takes it in explicitly, never through a hidden `Cell`/`RefCell`.
- **One type per concept**: a key is an `Action`, an event is a `Msg`, an effect is an `Effect`. No parallel enums.
- **At most 3 `bool`s per struct.** More states mean an explicit state machine.
- **Domain names** from the [glossary](#glossary), not metaphors.
- **Budgets**: a file ≤ 600 lines of code; a function ≤ 60 lines (warning) and ≤ 100 (error); cognitive complexity ≤ 15; ≤ 5 parameters.
- **SonarQube's strict rules**: an `if … else if` chain ends in `else` (rust:S126), and output goes through a locked handle with `write!`, never `println!`/`eprintln!` (rust:S106).
- **Tests** drive logic through a `Fixture` and views through snapshots, never through private fields.
- **Each validation is tested in the layer that holds it**: the matrix of cases goes in the store or in `nudo_core::api`; in the API (`nudod/tests/api.rs`), the happy path and one rejection per route; in the CLI, only its own checks and the translated text.
- **Every rule that can be mechanised becomes a lint or a test.**

What enforces each rule (lints in the root `Cargo.toml`, thresholds in `clippy.toml`, architecture tests in `crates/nudo-cli/tests/architecture/`):

- **File lines**: the architecture tests (`budgets.rs`) cap every production file of `crates/*/src` at 600 code lines (files under `tests/` and `#[cfg(test)]` modules left out), with the exceptions in `BUDGETS` ratcheted down, and every file of `tui/view/` at 400.
- **Function lines**: clippy's `too_many_lines` over 100. The warning at 60 is review only.
- **Cognitive complexity ≤ 15**: the architecture test `complexity.rs`, which runs `rust-code-analysis-cli` over every function of every crate, tests and build scripts included. It is the same measure as SonarQube's except in rare cases: its 2023 Rust grammar predates let chains, so a function that uses one may be under-counted, and SonarQube stays the cross-check. Clippy's own `cognitive_complexity` over 25 is a second net that counts differently.
- **`bool`s**: clippy's `struct_excessive_bools` and `fn_params_excessive_bools`, over 3.
- **≤ 5 parameters**: review only. Clippy's `too_many_arguments` stays at its default of 7.
- **SonarQube's strict rules**: clippy's restriction lints `else_if_without_else`, `print_stdout` and `print_stderr`.
- **One direction**: the architecture tests classify the TUI modules by their folder, with no list kept by hand (`tui/tests/` is skipped, `tui/mod.rs` is the root, `app.rs` is `app/`). `tui_layers.rs` resolves every `use` and every `crate::tui::…` or `super::…` path of each module and checks it against the table of layers, and keeps the outside world in `runtime/`; `view.rs` keeps the state (everything but `view/` and the root) from holding a `Cell`/`RefCell` and every module from being declared with `#[path]`; `tui_layout.rs` keeps the top of `tui/` to `mod.rs` and `app.rs`, every other module in the folder of its role.
- **Tests**: an architecture test keeps the TUI tests from writing `App` fields.
- **One type per concept** and **domain names**: review.

A one-off exception to a lint is an `#[expect(clippy::…, reason)]` at the site; when the item breaks a budget, the reason names the issue that fixes it, and that fix deletes it. Until the target TUI exists, the first rules describe where changes should head, not what `app.rs` does today.

## Glossary

### Domain

| Term | Meaning | In the code |
|---|---|---|
| Project | What tasks belong to: a whole git repo, a directory after `nudo init`, or the Inbox. | `model::Project`, `ProjectKind::{Git, Dir, Inbox}` |
| Key | A project's stable identity: the normalized remote URL (`forgejo/xleon/foo`), or the absolute path of a directory or a repo without a remote. | `projects.key`, `project_keys` |
| Identity | What the client resolves for a directory and sends: key, other keys (remotes), name, kind and root. | `project::ProjectIdentity` |
| Path, machine | Where a project lives on one machine, named by its hostname. Paths are per machine. | `project_paths`, `machine_name()` |
| Inbox | The project for tasks without one. It cannot be deleted. | `ProjectKind::Inbox` |
| Task | A title, Markdown notes, an optional due date and a position. | `model::Task` |
| Subtask | A task with a parent; one level in the UIs. | `Task::parent_id` |
| Open, completed | Whether `completed_at` is set. | `Task::completed_at` |
| Deleted | Soft-deleted: hidden everywhere, purged after 90 days. | `Task::deleted_at` |
| Due date | A calendar date, typed by hand in eight languages, with an optional local wall-clock time. | `Task::due_date`, `Task::due_time`, `nudo_core::due` |
| Overdue | Open, with a due date before today. | |
| Today | The client's local date, never the server's. | `Ctx::today`, `App::today` |
| View | What the TUI list shows: Today (overdue and due today, every project), Upcoming (due after today, by date), All, Inbox, or one project. | `tui::app::View` |
| Label | A name and a color that tasks of one project share, like a forge's labels. Unique per project, ignoring ASCII case; a moved task keeps its labels by name. | `model::Label`, `nudo_core::color` |
| Comment | A Markdown note under a task, apart from its notes, oldest first. Deleted for good; adding one doesn't change the task's `updated_at`. | `model::Comment`, `Task::comments` |
| Dependency | A task waits for another ("A depends on B", "B blocks A"), in any project and without cycles. A task is blocked while a live dependency is open; that is derived, never stored. Adding or removing one doesn't change `updated_at`. | `model::TaskRef`, `Task::depends_on`, `Task::blocks`, `task_dependencies` |
| Remote link | A task's link to an issue or pull request of a forge, or to a web page (`LinkKind::Link`, source `web:<host>`, no state, no remote behind it). An item belongs to one task; a detached link stays as a tombstone, and only live links are sent. Adding or detaching one doesn't change the task's `updated_at`. | `model::TaskLink`, `Task::links`, `task_links` |
| Source | The repo a remote item lives in, as the forge names it: `<service>:<host>/<owner>/<repo>`, lowercase, derived from the item's URL. | `TaskLink::source`, `remote::parse_item_url`, `project_remotes` |
| Position, anchor | Manual order among siblings, computed by the server from a neighbour (`after` or `before`). | `Task::position`, `api::Anchor` |
| Task id, project id | A UUIDv7, the hyphenated text of the UUID on the wire, in `--json` and in SQLite. Two types, so that one can't be passed for the other. | `model::TaskId`, `model::ProjectId` |
| Link id | A UUIDv7 that names a remote link, looked up by its full value or a fragment. | `model::LinkId` |
| Short id | The last 6 characters of a task, comment or link id, shown by the CLI and accepted as a prefix. | `model::short_id` |
| Event | A change `nudod` announces on `/events`. | `api::Event` |
| Snapshot | A backup: a standalone SQLite file `nudo-<UTC timestamp>.db` in `backup.dir`. | `nudo_core::backup` |
| Purge | Removing tasks deleted longer than `--purge-after` days ago. | `nudod/src/purge.rs` |

### TUI and CLI

Names of the client's own concepts. Before T06 (#407) they were metaphors or misleading names: `Done`, `Start`, `Turns`/`Taken`, `Flight`, `Sent`, `Elsewhere`, `Place`, `Hits`/`PanelHits`, `covers()`, and the modules `config.rs` and `settings.rs`. Some older records, such as [0022](docs/adr/0022-tui-worker-thread-without-optimistic-updates.md), still use the old names. Before T17 (#419) the worker's states were loose flags: `finding`, `found`, `wanted`, `asked`, `writing`, `writes`, `after` and `failed`.

| Term | Meaning | In the code |
|---|---|---|
| Completed filter | Which completed tasks the list shows; `c` steps through them. | `tui::app::CompletedFilter` |
| Load state | State of the first load. Nothing else on screen means anything until it is ready. | `tui::app::LoadState` |
| Input queue | Keys, pastes and clicks waiting for the write before them; draining it handles what can go through. | `tui::runtime::worker::InputQueue` |
| Reload state | The worker's reload side: idle, finding the home before the first load, or one reload on its way. | `tui::runtime::worker::ReloadState` |
| Reload in flight | The reload on its way: what it asked for and its generation. | `tui::runtime::worker::ReloadInFlight` |
| Reload wanted | Whether a reload is due, and whether the user asked for it with `r` on the failure screen; an automatic one never replaces the user's. | `tui::runtime::worker::ReloadWanted` |
| Write state | The worker's write side: idle, one write on its way, or the reload that shows it, which counts as part of the write. | `tui::runtime::worker::WriteState` |
| Server had its chance | The first request has ended, so a local server has had its chance to start; the live stream waits for it. | `Worker::server_had_its_chance` |
| Session id | One UUID per `nudo` process, sent in `Nudo-Session-Id` and echoed in the events of its writes, so that the TUI tells its own writes from others'. Unrelated to the per-device login sessions of [0012](docs/adr/0012-multi-user-within-an-instance.md) and [0048](docs/adr/0048-devices-pair-with-a-single-use-code.md). | `SESSION` in `client.rs`, `api::SESSION_HEADER`, `EventEnvelope::session_id` |
| Notice | A live event taken only as "the data is stale": it asks for a debounced reload, and a task event says which task to highlight. | `tui::runtime::live::LiveEvent`, `tui::runtime::event_loop::Reloads` |
| Generation | The number each reload and each write takes from the worker's counter. A reload's answer is applied only while its number is the latest. | `Worker::next_generation`, `ReloadInFlight` |
| Effect | Work a key handler asks of the outside world, with its data already read from the app; the worker runs it through `client.rs`. Reloads and the editor are effects the input queue carries out itself. | `tui::runtime::effect::Effect` |
| Effect result | What an effect that worked brings back from the worker, typed and without text: the feedback, the undo entry, the task to select, the question to ask before deleting. | `tui::runtime::effect::EffectResult` |
| Feedback | What an effect that worked tells the user in the footer, put into words on the main thread. Not a live notice. | `tui::runtime::effect::Feedback`, `tui::runtime::write::feedback_text` |
| Pending write | What is remembered of a write on its way, to put things back on screen if it fails. | `tui::runtime::write::PendingWrite` |
| Offscreen changes | Changes outside the visible list, counted per project for the footer. | `OffscreenChanges` in `tui/app/changes.rs` |
| Viewpoint | Where the user is, to tell afterwards whether they moved on. | `tui::app::Viewpoint` |
| Frame map | What the last frame drew: where each panel is and what each of its lines stands for, for the mouse, and the scroll offsets it settled. Returned by `view::draw`, kept by `App::drawn`. | `tui::app::frame_map::FrameMap`, `PanelMap`, `PanelScroll` |
| Client settings | Server, token, auto-start, language, icons, theme and author, with their precedence. | `nudo-cli/src/client_settings.rs` |
| Config file | Reading and editing the config file (`nudo config`). | `nudo-cli/src/config_file.rs` |

## Golden paths

One recipe per kind of change, written for the target state. Each one says what to do until the target exists. The catalogs are `crates/nudo-cli/i18n/<lang>/nudo.ftl` for `en` and the other 7 languages: `de`, `es`, `fr`, `ja`, `pt-BR`, `ru`, `zh-Hans`.

### UC1: add a key action

1. `shared/keymap.rs`: a variant in `Action` and a table row with the key, help, hint and whether it writes.
2. One arm in `update/<focus>.rs` that only changes state or returns an `Effect`.
3. If it writes, an `Effect` variant executed in `runtime/worker.rs` through a `client.rs` method.
4. Texts in `i18n/en/nudo.ftl` and the other 7 languages.
5. A test with `Msg::Key` on a `Fixture`, and a snapshot if the screen changes.

Not: new fields in a central struct, loose `bool`s, logic in the view.

Until the target exists: whether an action writes is the `Writes` column of its row. The arm goes in `update/list.rs`, in the function of its group of actions or one of its own (in `sidebar.rs` or `detail.rs` if it only acts there), and returns an `Effect`, built with its data already read from the app. A new kind of write is one `Effect` variant (`shared/effect.rs`) with its arms in `Effect::writes` there and in `Effect::run` (`runtime/effect.rs`), which the compiler points at, and a constructor in `app/effects.rs` if it needs the task as the app has it, and a `Feedback` variant with its text in `write::feedback_text` only if it says something new; `write::begin`, `write::finish`, the worker and `Undo` stay as they are. State the action needs goes in the slice of `app/` that owns it, behind a `pub(super)` setter that an `App` operation calls for the handler, never in a new field of `App`; a field the rows are built from goes in `ListView`, whose setters rebuild them, or in `Data`, whose setters return a `RowsStale`. The test goes in `tui/tests/`, with `fixture()` (or `Fixture::standard()` and its builder), `Fixture::press` (or `Fixture::update` with a `Msg`) and `render`, and the slice gets a unit test of its own.

### UC2: add a popup or mode

1. `components/<name>.rs`: a state struct, `handle_key(&mut self, KeyEvent) -> Outcome<T>` (`components/mod.rs`), and one way to draw it: a widget, or the lines to draw when the caller lays them out, as `TextInput::lines` does for the footer.
2. One variant in `Modal`.
3. Render it in `view/` through the component's widget; a popup draws in a `Panel` (`components/panel.rs`) rather than in a frame of its own.
4. Component tests without `App`.

Not: another 4-field variant in `Modal` with its `match` in `update/modal.rs`.

A full-screen mode that opens modals of its own is a layer of `App` below them, not a variant of `Modal` (ADR 0084, the dashboard).

Until the target exists: the popup is a component as in step 1 (as `Confirm`, `Help` and `Picker` are), held by a variant of `Modal`; `update/modal.rs` hands it the keys and acts on its `Outcome`, and `view::draw` calls its widget (or `Footer::new`, in `view/footer.rs`, its lines).

### UC3: add a task field

1. A new migration `V<n>__<name>.sql` (never edit an applied one), and its line in `MIGRATIONS` in `nudo-cli/tests/architecture/migrations.rs` (the test prints it).
2. `nudo_core::model::Task` with `#[serde(default)]`.
3. `store/mod.rs`: `TASK_COLS` and `task_from_row`. If it is editable, `TaskPatch` and `update_task` in `store/tasks.rs`.
4. Nothing in `nudod` or `client.rs`.
5. Show it in `output.rs` and in the detail view, with i18n.
6. Tests in the store, `nudod/tests/api.rs` and the CLI/TUI.

This path works as written today.

### UC4: add an API route

1. Request/response types in `nudo_core::api` with `#[serde(default)]`, each with a minimal payload in `nudo-cli/tests/architecture/wire.rs`.
2. A `Store` method. Logic and validation live here, not in the handler.
3. A thin handler in `nudod/src/routes/<area>.rs` that extracts and responds, and its line in the route table in `router()` (`nudod/src/lib.rs`). A read calls `state.store()`; a write takes a `Writer` and calls the helper for what it changes, which sends the event (`nudod/src/writes.rs`). New routes follow the status-code rules at the top of `nudod/src/lib.rs`.
4. A write route also gets a variant in `WriteRoute` in `nudod/tests/api.rs`, which checks that it emits exactly one event.
5. A typed method in `client.rs`.
6. `oneshot` tests in `nudod/tests/api.rs` and round-trip tests for the client.

This path works as written today. The client's round-trip tests are in the `tests` module of `client.rs`.

### UC5: add a CLI command

1. A variant in `cli::Command` with an `XArgs` struct, and its arm in `main::dispatch`.
2. A method on `Ctx` in `commands/<area>.rs` taking `&XArgs`.
3. A `Serialize` struct for `--json` that implements `output::JsonOutput` (layout `Pretty` for new outputs), and an `output.rs` function for humans, both through `Ctx::emit`.
4. `.ftl` texts, and errors with a stable `code`: an `error::Error`, with `Error::Refused` for a check made by the CLI itself.
5. A test in `tests/cli.rs`, and the output's layout in `json_output_keeps_its_layout`.

### UC6: change an architecture decision

1. Write an ADR first ([docs/adr/README.md](docs/adr/README.md)).
2. If it replaces another, mark the old one "Superseded by NNNN" without deleting it.
3. Update this document if the map or an invariant changes.
4. Then the code and, if it can be mechanised, a test that pins the new rule.

Not: changing sync, threads or layers without an ADR.

## Changing this document

This document describes the code as it is, plus the target marked as such. Update it when the map, a layer, an invariant or a golden path changes; small changes inside a module do not need it. A new or changed decision goes to [docs/adr/](docs/adr/README.md) first. What can be checked goes into tests and CI (`crates/nudo-cli/tests/architecture/` for the architecture rules), not into prose here or in AGENTS.md.
