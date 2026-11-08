# nudo — per-project task manager: plan

## Context
You want a task list tied to any directory or repo (to the repo root, never to a subdirectory). It would be managed in two ways: by talking to agents ("add task: …", list, check/uncheck) and with a **native app** in the style of Superlist, which opens with `nudo` and also shows the **global view** of all projects. Requirements: backups always guaranteed, subtasks + notes, dates (Today/Overdue) and, later on, a mobile app that uses the same data over Tailscale. Preferred stack: Go or Rust.

You already have on the Mac: `sqlite3`, `tailscale`, Node, `uv`. Go and Rust are not installed. The old skill is not in `~/.claude/skills`, so it is rebuilt from scratch.

---

## 1. Where the database lives: comparison

| Option | How it works | Pros | Cons |
|---|---|---|---|
| **A. Central server** | SQLite on your server + HTTP API (`nudod`). The CLI, the desktop app and the phone connect over Tailscale. | A single source of truth. Mobile comes "for free". Backups happen in one place. | No writes without a network (fixed with an offline queue). There is a service to maintain. |
| **B. Local SQLite + replica** | DB on the Mac, and Litestream replicates it continuously to the server or to S3. | The simplest. Very fast. Continuous backup. | Single writer: the phone **cannot** write. Mobile would mean migrating to A or C later. |
| **C. Local-first with sync** | Each device has its own SQLite and they sync (custom op-log, cr-sqlite, libSQL/sqld with embedded replicas). | Works offline everywhere. Instant. | Considerably more complex: conflicts, merges and debugging. Overkill for a single user. |

**Recommendation: A with an offline "outbox".** Your server already exists and mobile is a goal, so a single source of truth on the server is the natural choice. The CLI stores writes in a local queue (`~/.local/state/nudo/outbox.jsonl`) when there is no connection and resends them when it returns. That way an "add task" made offline is never lost.
To keep doors open: **UUIDv7** IDs and `updated_at`/`deleted_at` (soft delete) on all tables (deleted tasks are purged after 90 days, see Decisions 2026-11-08). With those, moving to C later would be feasible without redoing the schema.

> Warning about your previous approach: a *live* SQLite in a synced folder (kDrive, Dropbox…) can get corrupted when the sync copies the file mid-write. It works as a destination for *snapshots*, not as the location of the active DB.

## 2. Backups (non-negotiable)
> Revised in "Decisions": backups become configurable, with snapshots built into `nudod`, a destination via rclone and optional Litestream.

Three layers on the server:
1. **Litestream**: continuous WAL replication (an RPO of seconds) to an S3-compatible bucket (Backblaze B2, Cloudflare R2 or MinIO on another machine).
2. **Daily snapshots** with `VACUUM INTO` (consistent, without stopping the service), with 7 days / 4 weeks / 12 months of retention. A destination other than Litestream's (for example, copying with rclone to kDrive).
3. **Automatic weekly restore test**: restore the latest backup to a temporary file, run `PRAGMA integrity_check` and count rows. If it fails, send an alert (ntfy, email or Telegram).

Extra: `nudo export --json` for a readable, versionable dump whenever you want one.

## 3. Project identity ("what the task is tied to")
- Inside a repo: `git rev-parse --show-toplevel`. In a worktree, it resolves to the main repo with `--git-common-dir`.
- **Stable key**: the normalized URL of the `origin` remote (`git@forgejo:xleon/foo.git` → `forgejo/xleon/foo`). That way the same repo cloned to another path or machine is the same project. A repo without a remote or a plain directory uses the absolute path. **Remote names** (decided 2026-11-02): nobody has to rename a remote. A repo with an `origin` uses it alone; without one, every remote identifies it (`upstream` only if it is the only one, so a fork does not land in the original's project). The client sends them all and the server finds the project by any of them and remembers the rest in `project_keys`, so clones with different remote names share a project when they share a URL. A key that belongs to another project stays there: projects are never merged. Discarded: the root commit, because forks and templates share it.
- `project_paths` table with aliases: if you move the repo, the new path is associated with the existing project.
- **Moved projects** (decided 2026-10-31): a directory or a repo without a remote is identified only by its path, so moving it disconnects it. It is repaired by hand with `nudo link <project>`, which replaces the old path. The client detects dead paths, because the server cannot see the disk, and suggests `link` if the directory name matches, before `nudo init` or a repo without a remote creates a duplicate. A dead path is only a hint (it may be an unmounted disk): nothing changes on its own. **Another machine** (decided 2026-11-01): if the project has no path on this machine, `nudo link <project>` adds the current directory instead of moving; `nudo init` with a key that already exists fails with `project_exists` (409) and points to `link`, without attaching on its own. `POST /projects/{id}/paths` rejects a path belonging to another project with `path_taken`. Discarded: a `.nudo` marker file (it litters every project and copying the folder would duplicate the identity), inodes (they do not survive syncing between machines) and watching the file system (it does not see what moved while nudo was stopped).
- **Inbox** tray for tasks without a project, for example those created from the phone.
- **Deleting a project** (decided 2026-11-01): only from the TUI sidebar, with no CLI command, so that an agent cannot delete an entire project. It is a **permanent** delete, the exception to soft delete: it removes the rows from `tasks` (including those already deleted), `project_paths` and `projects`, and after that it can only be recovered from a backup. With a soft delete the project would keep its unique `key`, so a repo opened again would resolve to the hidden project and its old tasks. That is why a git repo becomes a project again, empty, the next time it is resolved, and a directory needs another `nudo init`: this is expected and not prevented. The TUI asks first if there are tasks, using the server's count because it only has some of the completed ones loaded; with no tasks it deletes directly. The Inbox cannot be deleted.
- **Directories without git** (decided 2026-10-19): they only become a project after `nudo init`, so that projects are not created by accident. From a subdirectory it walks up to the nearest project, as git does with `.git`. **Directories can be nested in one another** (decided 2026-11-01; before that, `nudo init` failed if a parent directory was already a project), but a git repo does not allow directory projects inside it, because a repo's project is the whole repo: the nearest project wins and `nudo init` warns if there are projects above or below, but there is no hierarchy and each one keeps its tasks. Forbidding it protected nothing: a git repo inside a directory project was already its own project, and running `init` in the parent after the child was already allowed. Since paths are per machine, on a machine without the child's `init` its directories still fall into the parent. If a directory with a project inside becomes a repo, the repo takes over its subdirectories and the child's tasks only show in the global views: nudo does not prevent `git init`, and this already happened before this change. Outside any project, `nudo add` fails and suggests `nudo init` or `--inbox`.

## 4. Data model (draft)
```
projects(id, key, name, kind[git|dir|inbox], created_at, updated_at, archived_at)
project_paths(path, project_id, machine)
tasks(id, project_id, parent_id NULL, title, notes_md, due_date NULL,
      completed_at NULL, position, created_at, updated_at, deleted_at)
```
- `parent_id`: subtasks (one level, like Superlist; the schema allows more).
- `position`: manual order (fractional indexing to avoid renumbering). `POST /tasks/{id}/reorder` receives the neighbor (`after` or `before`, a sibling with the same project and parent) and the server computes the position: the midpoint between the two neighbors, or one past the end. If the gap runs out (`f64`), it renumbers the siblings in the same transaction. In the TUI, `J`/`K` move one place, only where the order comes from `position`: project view, outside Overdue and Upcoming (which go by date); subtasks, in any view. The No date section shows `position` reversed, so the newest task comes first. The task moves on screen at once, and the new place is saved as a single write once the keys have stopped for a moment (or before a key that writes or quits); if that write fails, the task goes back to where it was.
- FTS5 over `title` and `notes_md` for search.

## 5. Architecture (Rust on the server and CLI, Flutter in the apps)
A Cargo *workspace* with a shared core:
- `nudo-core`: model, migrations (`rusqlite` + `refinery`) and business logic.
- `nudod` (server): REST/JSON API with `axum` over SQLite in WAL mode. By default it listens on `127.0.0.1:7878` (`--listen`/`NUDO_LISTEN`); with `--listen tailscale:<port>` it listens only on the Tailscale IP, and in Docker on `0.0.0.0:7878` behind the published port. Authentication is an optional *bearer* token (`--token`/`NUDO_TOKEN`) required on all existing routes except `/health` (unknown routes and wrong methods answer 404/405 without a token); if it listens outside loopback without a token, it warns in the log. Per-device tokens and the login method (Tailscale whois among the options) are in "Decisions (2026-10-20)". It also serves an SSE endpoint `/events` so that the apps refresh live when an agent adds a task.
- `nudo` (CLI, single binary):
  - `nudo add "…" [--due hoy|mañana|2026-10-20] [--parent ID]`
  - `nudo ls [--all] [--today] [--overdue] [--json]`
  - `nudo done ID` / `nudo undo ID` / `nudo edit ID` / `nudo rm ID`
  - `nudo` **without arguments** in a terminal opens the **TUI** on the current project; `nudo --all` opens it on the global view.
  - `nudo app [--all]` opens the desktop app (deep link `nudo://project/<key>`).
- **TUI** (`ratatui`): another `nudod` client, inside the same `nudo` binary. It shows the same views as the app (Today/Overdue/project/global) and refreshes live over SSE. Meant for people who live in the console, for example as a side panel in herdr or tmux next to the agent.
- **Desktop and mobile apps: Flutter**, from a single codebase (see "Decisions (2026-11-02)"). They are `nudod` clients over HTTP and SSE, with their own design in the style of Superlist: dark theme, large type, round checkboxes, collapsible Overdue/Today sections. On desktop, a global shortcut (⌘⇧Space) for quick capture.
- **Agents**: the new skill does not touch SQLite directly; it calls the CLI (`nudo add … --json`). There is a single write path, with validation and outbox. Optionally, `nudo mcp` exposes the same operations as an MCP server (typed tools instead of bash).

### UI (inspired by the screenshot)
- Sidebar: **Today**, **Upcoming**, **All**, **Inbox** and the list of projects with a counter.
- Project order (decided 2026-11-03), the server's, shared by the sidebar and `nudo projects`: most used first. Inbox first; then projects with open tasks by last activity (the newest `updated_at` among their non-deleted tasks: created, edited, completed, moved…); then projects without open tasks by their newest completion, empty ones last; ties by name.
- Main view: large title + date, Open/Completed tabs, "New task ⌘N", collapsible sections by date (Overdue/Today/Upcoming/No date), ← 📅 → navigation by day, and ordering by date or manual.
- Task detail: Markdown notes, subtasks and a date picker with natural language ("friday").
- In the global view, each task carries a label with its project.

## 6. Mobile (later phase)
- **Flutter app** (iOS/Android) from the same codebase as the desktop one. On iOS you need an Apple Developer account to avoid reinstalling every 7 days.
- The app has to be connected to Tailscale on the phone, unless `nudod` is published over HTTPS (see "Decisions (2026-10-20)").

## 7. Phases
1. `nudo-core` + `nudod` + CLI + backups (`VACUUM INTO` copies on change, verified with `integrity_check`, in a configurable folder; see "Decisions"). Agent skill pointing at the CLI. *(Done.)*
2. TUI (`nudo` in the terminal): Today/Overdue/project/global views, subtasks, notes and live SSE. *(Done.)*
3. Flutter desktop app (the same views) + deep link with `nudo app`.
4. Offline outbox and polish: global shortcut, FTS search, import/export.
5. Mobile: the Flutter app on iOS and Android.

## 8. Verification
- `nudo-core` tests: project resolution (repo root, subdirectory, worktree, no remote, moved repo).
- E2E: `nudo add` from a repo subdirectory → it appears under the repo in the CLI and in the app (via SSE) without reloading.
- Offline: cut Tailscale, `nudo add`, reconnect → the task syncs exactly once.
- Backup: delete the test server's DB, restore by copying over it one of the copies from `backup.dir`, and check `integrity_check` and the row count.

## Decisions (2026-10-19)
- **Stack: Rust on the server and CLI.** The apps use Flutter (see "Decisions (2026-11-02)").
- **Server: Linux + Docker.** The project will be published on GitHub, so the reference install is a Docker image with `docker-compose.yml`, plus the standalone binary for those who do not use Docker. The server is still called `nudod`.
- **Configurable backups**, because each user will choose their destination. This replaces §2:
  1. `nudod` itself takes periodic snapshots with `VACUUM INTO` (configurable interval and retention) in a local folder. It works with no configuration.
  2. Optional external destination through **rclone** (kDrive over WebDAV, S3, B2, R2, SFTP…), set in the configuration.
  3. **Optional Litestream**, as an extra compose service, off by default, for those who want an RPO of seconds.
  4. Built-in periodic restore test, with an alert if it fails.
- **Backups, final design (2026-10-19)**, designed first for the casual user in local mode:
  - `nudod` makes copies with `VACUUM INTO` **when there are changes**: a few minutes after the last change and on shutdown. Each copy is written separately, renamed when finished and verified with `PRAGMA integrity_check`; verifying each copy replaces the weekly restore test.
  - The destination is a **folder** (`backup.dir`). By default, `backups/` next to the database. To get copies off the machine, it is enough to point at a folder that is already synced (iCloud, Dropbox, kDrive…). Retention: the last 10 plus one per day for 30 days.
  - **Shared configuration:** `~/.config/nudo/config.toml` is read by `nudo` and `nudod` (`[backup]` section); it can also be set with environment variables (Docker) or with `nudo config set backup.dir …`. `nudo backup` makes a copy, shows the status and suggests cloud folders if the copies are only on the local disk.
  - rclone and Litestream remain advanced options for later.
- **My copies**: `backup.dir` pointing to where I already copy to kDrive on the host.
- **TUI before the desktop app** (phase 2). In a terminal, `nudo` without arguments opens the TUI; the desktop app opens with `nudo app`.
- **Local mode, without a server or Docker:** `nudod` runs on the machine itself. If `nudo` does not find the server and the address is local, it starts it in the background and waits for it to answer. A single writing process is kept and SSE keeps working. Optional: `nudod service install` (launchd/systemd) to keep it always on. Having the CLI write directly to SQLite is discarded. `nudo` and `nudod` are distributed together.

## Decisions (2026-10-20)
- **Multi-user within an instance** (a prerequisite for notifications):
  - **Users and sessions:** a `users` table (with `is_admin`) and a **per-device token** instead of the global `NUDO_TOKEN`: `sessions(token_hash, user_id, device_name, created_at, last_used_at, revoked_at)`. Each device can be revoked without touching the others. Agents use the CLI's token and act as its user. In local mode (loopback) there is an implicit user and no login is needed.
  - **Open: the login method.** Options: password (`argon2`) with single-use invitations created by the admin, Tailscale whois (tailnet user → nudo user) or OIDC (Authelia, Authentik…). All of them end up issuing the same per-device token, so the rest of the design does not depend on this decision.
  - **Shared projects:** each project has an owner and members. Each user has their Inbox and their private projects; sharing a project turns it into a common list that all members see and edit (for example, a team on the same repo).
    ```
    projects(..., owner_id)                      -- key unique per user: UNIQUE(owner_id, key)
    project_members(project_id, user_id, role)   -- role: owner | editor
    project_paths(user_id, machine, path, project_id)
    tasks(..., created_by, assignee_id NULL, completed_by NULL)
    reminders(task_id, from_user, to_user, remind_at, sent_at)
    ```
  - **Assigning** a task to a member (`assignee_id`) and **reminders** between users are the events that will generate notifications. `created_by` and `completed_by` make it possible to show who did what.
  - **Project resolution:** the key is looked up among the projects accessible to the user, and there can be at most one per key. If the recipient of a shared project already has another with the same key, it is rejected with a clear error; they are not merged, because there is no real use case.
  - Sharing **individual tasks** outside a shared project is left for later (`task_shares` and a "Shared with me" view).
  - **Code:** `Store` operations receive the acting user and filter by access from a single point (`accessible_projects(user)`). The `nudod` middleware resolves the user from the token. **The `/events` SSE filters events by user**; today it emits them to everyone. "Today" still comes from the client, backups still copy the whole database and, with simultaneous edits, the last write wins (`updated_at`).
  - **Migration** (`V2`): creates an initial admin user, assigns all existing data to it and changes `UNIQUE(key)` to `UNIQUE(owner_id, key)`. If `NUDO_TOKEN` exists, it becomes a session of that admin, so current clients keep working.
  - **Access:** Tailscale (sharing the node) as now, or public HTTPS behind a reverse proxy. The latter becomes reasonable with accounts and per-device tokens, and will probably be the norm for those who use the store apps.
  - Federation between instances: out of scope.
- **Push notifications in the mobile apps (multi-user):** alerts when someone shares a task with you or sends you a reminder.
  - **Scope:** the multi-user setup within an instance described above. Sharing between different instances would be federation and stays out; if it ever becomes necessary, it will be decided separately.
  - **Own push gateway**, hosted by me, as Matrix (Sygnal), Nextcloud and Bitwarden do. The APNs (`.p8`) and FCM credentials belong to whoever publishes the apps and cannot go inside each self-hosted `nudod`. The flow:
    1. The app registers with APNs/FCM and sends its token to the `nudod` where it has an account.
    2. `nudod` stores the tokens (`device_tokens`: token, user, platform, date) and, when there is an event, makes a `POST` to the gateway. It only needs outbound internet access.
    3. The gateway, the only place with the credentials, forwards to APNs (`a2`) or FCM HTTP v1 (`gcp_auth` + `reqwest`) and returns the errors so that `nudod` deletes dead tokens (`410 Unregistered`, `UNREGISTERED`).
  - Sends go out from an **outbox** processed in the background, so that an APNs/FCM failure does not break the request that originated them.
  - **Abuse:** send limits by IP and by token, and **instance registration** (each `nudod` gets an id and a secret on install) to be able to set quotas and block.
  - **Privacy:** **minimal payload** from the start (`{instance, event_id}`). The app fetches the details from its `nudod` (on iOS, with a *Notification Service Extension*). Later, end-to-end encryption with a public key that the app gives to its `nudod` (RFC 8291 model), without changing the architecture.
  - On Android, **UnifiedPush** can be an optional alternative for those who do not want to go through the gateway or Google.
  - **Cost:** APNs and FCM are free. The gateway fits on a small VPS (~€5/month). Apple Developer ($99/year) and Google Play ($25 once) have to be paid anyway to publish the apps.
  - Open: choose how the APNs/FCM registration is integrated into the Flutter app. The iOS *Notification Service Extension* is written in Swift.

## Decisions (2026-11-01)
- **Shared API types and no `nudo-client` crate, for now.** Request, response and event types live in `nudo_core::api`, and `Client` has one typed method per route, in a `nudo-cli` module. No crate is extracted because `Client` depends on the auto-start, the configuration and the CLI's errors, so it would end up as "the CLI without clap", with a single consumer. The Flutter app will not be that second consumer, because it will have its own Dart client. It will be extracted if another Rust consumer appears and its required API is known.

## Decisions (2026-11-02)
- **Flutter for desktop and mobile, from a single codebase. Tauri is definitively discarded.** This replaces what was decided about Tauri on 2026-10-19.
  - **Why:** the mobile app is the most important one, so the technology is chosen for it. Tauri uses a WebView on mobile and has no official remote push plugin, which notifications need. With Flutter, the apps share code and no third technology is needed just for the desktop. I also have a lot of experience with Flutter.
  - **Design:** its own, in the style of Superlist, without trying to imitate system controls. Flutter draws its own widgets and Cupertino does not include Liquid Glass.
  - **Consequences:** the apps connect to `nudod` with a Dart HTTP/SSE client. The PWA is discarded because it reused Tauri's web UI.
  - **Open:** how the `nudo_core::api` types reach Dart. The preferred option is to generate them from Rust so they are not maintained by hand.
- **Languages: Fluent in the terminal, slang in Flutter, none in `nudod`.** The CLI and the TUI translate with `i18n-embed` (Fluent) and a catalog embedded in `nudo` (`crates/nudo-cli/i18n/<lang>/nudo.ftl`), with English as the fallback. The Flutter apps will use slang with their own catalog. `nudod` and the database know nothing about languages, like they know nothing about "today": the only thing shared with the clients is the stable `code` of `ErrorBody`. `--json` is never translated.
- **The TUI does not block on the server: one worker thread, channels, no optimistic updates.** `tui/worker.rs` runs every request in order on a thread, as `tui/live.rs` already did for `/events`, and `nudo` keeps `ureq` with no `tokio`.
  - **Why:** an async client would change `client.rs` and every CLI command for nothing they need. The hard part, keys arriving while a request is in flight, is the same either way.
  - **Keys:** each key must read the state the previous one left, so keys that may write wait in `Turns` for the write before them and its reload. Moving around and typing go ahead.
  - **Own writes:** the first live event of a task this session wrote does not reload again while a reload that began after the write ended is on its way. Any other event reloads.
  - **No optimistic updates:** they would need rollback and reconciling with reloads and SSE, for about 100 ms on a normal connection.
  - **Limit:** `ureq` cannot cancel a request, so a dead server holds the queue for the client timeout.

## Decisions (2026-11-08)
- **`nudod` purges soft-deleted tasks after 90 days.** Deleted tasks used to stay in the database forever. Now `nudod` removes, once at startup and then every 24 hours on its own timer, the tasks whose `deleted_at` is older than `--purge-after` / `NUDO_PURGE_AFTER` days (90 by default, `0` disables it), and logs how many. A parent and its subtasks go in the same statement, and a deleted task that still has a subtask not being purged is kept, so `parent_id` never dangles. The `tasks_fts` trigger cleans the search index. Projects are not affected: their delete is already permanent. No `/events` event is sent, because deleted tasks are already hidden from every client. After the purge a task can only come back from a backup, like a deleted project.
  - **Why so long:** future offline clients will need deleted rows as tombstones for longer than they can stay disconnected.
  - **`VACUUM`, not `auto_vacuum = INCREMENTAL`:** after a purge that removed rows, a full `VACUUM` and a WAL checkpoint shrink the file. If it fails (for example `SQLITE_BUSY`), it is logged and the next purge tries again. Switching an existing database to incremental auto-vacuum needs a full `VACUUM` once anyway, which cannot run inside a refinery migration.
  - **Server clock:** the retention is elapsed time, not a calendar day, so the server's UTC clock is fine here; "today comes from the client" does not apply.
