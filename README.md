# nudo

Tasks anchored to each repo or directory. Manage them from AI agents (the `nudo` CLI), a terminal UI, a Superlist-style desktop app and, later, your phone. Everything talks to your own server over Tailscale, with configurable backups.

> Early development: the core, the server and the CLI work, locally or against a server; the TUI, Docker images and backups are next. Plan (in Spanish): [docs/PLAN.md](docs/PLAN.md)

## How it works

- `nudod` is the server. It owns a single SQLite database and exposes an HTTP API.
- `nudo` is the client (CLI, and later the TUI). It figures out which project you are in and talks to `nudod`.
- A git repo is a project automatically: any subdirectory belongs to the repo root, and the same remote cloned elsewhere is the same project. A plain directory becomes a project with `nudo init`; its subdirectories belong to it, and projects cannot be nested.

## Build from source

You need Rust. Install it with [rustup](https://rustup.rs) (per user, no sudo):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then, from the repo, install both binaries:

```sh
cargo install --path crates/nudo-cli
cargo install --path crates/nudod
```

They go to `~/.cargo/bin`, which rustup adds to your `PATH` (in `~/.zshenv`, `~/.profile`…). Open a new terminal, or run `source ~/.cargo/env`, and `nudo` works from any directory. Run the same commands again to update.

For development:

```sh
cargo build               # binaries in target/debug/{nudo,nudod}
cargo test                # run the test suite
```

## Local mode (one machine, no server)

Install both binaries side by side and just use `nudo`. When the configured server is on this machine (the default, `http://127.0.0.1:7878`) and is not running, `nudo` starts `nudod` in the background and waits for it. The database lives in `~/.local/share/nudo/nudo.db` and the server log in `~/.local/state/nudo/nudod.log` (both follow `XDG_DATA_HOME` / `XDG_STATE_HOME`).

`nudo stop` stops it (it starts again with the next command). To turn auto-start off, set `NUDO_AUTOSTART=0` or `autostart = false` in the config file. Moving to a server later is a matter of copying `nudo.db` there and pointing `NUDO_SERVER` at it.

## Run the server

```sh
nudod                                             # local only, default database
nudod --listen tailscale:7878 --token <secret>    # reachable over Tailscale
```

| Option | Env var | Default | Meaning |
|---|---|---|---|
| `--db` | `NUDO_DB` | `$XDG_DATA_HOME/nudo/nudo.db` (usually `~/.local/share/nudo/nudo.db`) | SQLite file; created and migrated on start. The full path is logged at startup |
| `--listen` | `NUDO_LISTEN` | `127.0.0.1:7878` | Address to bind. `tailscale:<port>` binds only to this machine's Tailscale IP |
| `--token` | `NUDO_TOKEN` | none | If set, every route except `/health` requires `Authorization: Bearer <token>` |

Check it is up:

```sh
curl http://127.0.0.1:7878/health
```

## Use the CLI

Point `nudo` at your server, either with environment variables or in `~/.config/nudo/config.toml` (or `$XDG_CONFIG_HOME/nudo/config.toml`, or the file in `$NUDO_CONFIG`):

```toml
server = "http://my-server.tailnet.ts.net:7878"   # env: NUDO_SERVER (default http://127.0.0.1:7878)
token = "secret"                                  # env: NUDO_TOKEN
autostart = true                                  # env: NUDO_AUTOSTART (local servers only)
```

Then, from anywhere inside a repo:

```sh
nudo add "Write the Dockerfile" --due tomorrow   # today, friday, +3d, 2026-10-20, mañana, viernes…
nudo add "Pin the base image" --parent ca7389    # subtask (IDs are the last 6 characters shown)
nudo ls                                          # open tasks of this project
nudo ls --all --today                            # every project; also --overdue, --upcoming, --no-date, --done
nudo done ca7389                                 # also: undo, rm, show
nudo edit ca7389 --due friday --notes "…"        # --title, --due, --no-due, --notes
nudo search docker                               # every project
nudo projects
nudo export > backup.json
```

- In a plain directory, run `nudo init` once first. Projects cannot be nested.
- `--inbox` adds a task to the inbox from anywhere.
- `-C <dir>` runs as if started in another directory.
- `--json` prints JSON (errors go to stderr as JSON too), for scripts and agents.

## AI agents

[`skills/nudo/SKILL.md`](skills/nudo/SKILL.md) teaches an agent to manage your tasks through the CLI ("add a task: …", "what's pending here?"). For Claude Code, link it into your skills:

```sh
ln -s "$PWD/skills/nudo" ~/.claude/skills/nudo
```

Any agent can follow the same rules: use `nudo … --json` from the project directory and never touch the database directly.

## HTTP API

| Route | Purpose |
|---|---|
| `GET /health` | Liveness and version (no token needed) |
| `POST /projects/resolve` | Project for an identity resolved by a client (git repos are created on demand) |
| `POST /projects/init` | Turn a plain directory into a project |
| `GET /projects`, `GET /projects/inbox` | Projects with their open task count; the inbox |
| `POST /projects/{id}/paths` | Link a new path to a project (e.g. a moved repo) |
| `GET /tasks?project_id=…&status=open\|completed\|all&due=today\|overdue\|upcoming\|no_date&today=YYYY-MM-DD` | List tasks |
| `POST /tasks`, `GET`/`PATCH`/`DELETE /tasks/{id}` | Create, read, edit, delete |
| `POST /tasks/{id}/complete`, `POST /tasks/{id}/uncomplete` | Toggle done |
| `GET /search?q=…` | Full-text search over titles and notes |
| `GET /events` | Server-sent events for live updates |
| `POST /shutdown` | Stop the server (only from its own machine) |

`{id}` accepts a full task UUID or a short fragment of it (its last characters).
Errors are JSON: `{"error": "...", "code": "not_found" | "no_project" | ...}`.
