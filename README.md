# nudo

**A to-do list that lives where you work.** Every repo or directory has its own. You manage it from the terminal, and your AI agents manage it through the CLI, always on the same data, with automatic backups.

```
 nudo
╭───────────────────────╮╭─────────────────────────────────────────────────╮
│  ● host:7878          ││ ⏷ Overdue  1                                    │
│────────────────────── ││   ○ Fix something old                    15 Oct │
│  Today              3 ││ ⏷ Today  2                                      │
│  Upcoming           2 ││   ○ Write the Dockerfile                  today │
│  All                6 ││   ○ Review the PR                         today │
│  Inbox                ││       ○ check the changelog                     │
│────────────────────── ││                                                 │
│▌ nudo               5 ││                                                 │
╰───────────────────────╯╰─────────────────────────────────────────────────╯
 ↑↓ ←→ navigate a add x done d due e edit n notes del delete ? help
```

> Early development: the core, the server, the CLI and the terminal UI work, locally or against a server. Roadmap: [ROADMAP.md](ROADMAP.md).

## How it works

- `nudod` is the server. It owns a single SQLite database and exposes an HTTP API.
- `nudo` is the client: the CLI, and a terminal UI (`nudo` with no arguments, or `nudo tui`). It figures out which project you are in and talks to `nudod`.
- A git repo is a project automatically: any subdirectory belongs to the repo root, and the same remote cloned elsewhere is the same project. A plain directory becomes a project with `nudo init`.

## Choose how to use it

| | Local | Remote server |
|---|---|---|
| For | One machine | Several machines, or a server that stays on |
| Server | `nudod` starts by itself on first use | `nudod` runs in Docker or on a VPS |
| Reached over | `127.0.0.1` | Tailscale or HTTPS |
| Setup | Install the two binaries | Install them, run the server, pair each machine |
| Data | `~/.local/share/nudo/nudo.db` | The server's database |

You can start local and move to a server later: copy `nudo.db` there and point `nudo` at it.

## Install

Install both binaries: `nudo` looks for `nudod` next to itself or on your `PATH`, and starts it when nothing answers. Prebuilt binaries exist for macOS and Linux, on arm64 and x86_64. Pick one way.

**Installer scripts.** From the [latest Release](https://github.com/nudo-app/nudo/releases/latest), one script per binary. They install into `~/.cargo/bin` (or `$CARGO_HOME/bin`) and add it to your `PATH` if needed:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.sh | sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/nudo-app/nudo/releases/latest/download/nudod-installer.sh | sh
```

**cargo binstall.** Downloads the same prebuilt binaries, with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

```sh
cargo binstall nudo nudod
```

**cargo install.** Builds from [crates.io](https://crates.io/crates/nudo). You need Rust, which you can install with [rustup](https://rustup.rs) (per user, no sudo):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install nudo nudod
```

**From the repo.** Clone it, then, with Rust installed as above:

```sh
cargo install --path crates/nudo-cli
cargo install --path crates/nudod
```

The binaries go to `~/.cargo/bin`, which rustup and the installer scripts add to your `PATH`. Open a new terminal, or run `source ~/.cargo/env`, and `nudo` works from any directory. To update, run the same commands again (`cargo binstall` and `cargo install` also take `--force`).

## Use it locally

Just use `nudo`. When nothing answers on this machine, it starts `nudod` in the background and waits for it.

```sh
nudo add "Write the Dockerfile" --due tomorrow   # from anywhere inside a repo
nudo ls                                          # open tasks of this project
nudo done ca7389                                 # IDs are the last 6 characters shown
nudo                                             # the terminal UI
nudo stop                                        # stop the background server
```

More in [docs/cli.md](docs/cli.md), [docs/tui.md](docs/tui.md) and [docs/configuration.md](docs/configuration.md).

## Use a remote server

Run the server with Docker Compose:

```sh
cp .env.example .env      # set NUDO_TOKEN (openssl rand -hex 24) and the rest
docker compose up -d
```

Then point each client at it, in `~/.config/nudo/config.toml`:

```toml
server = "https://nudo.example.com"
token = "<the NUDO_TOKEN from .env>"
```

Or pair a new machine with a single-use code, which keeps the admin token off it:

```sh
nudo device add laptop                        # on a machine that already has access
nudo login https://nudo.example.com ABCD-EFGH   # on the new machine
```

[docs/server.md](docs/server.md) lists the server options and the Docker details. [docs/deploy.md](docs/deploy.md) shows how to publish it with Tailscale Serve, Caddy or nginx in front.

## AI agents

[`skills/nudo/SKILL.md`](skills/nudo/SKILL.md) teaches an agent to manage your tasks through the CLI ("add a task: ...", "what's pending here?"). For Claude Code, link it into your skills:

```sh
ln -s "$PWD/skills/nudo" ~/.claude/skills/nudo
```

Any agent can follow the same rules: use `nudo ... --json` from the project directory and never touch the database directly.

## Backups

`nudod` backs up the database by itself, a few minutes after the last change and when it stops. Each backup is checked before it is kept, and the 10 most recent are kept plus one a day for 30 days.

```sh
nudo backup                                       # back up now, show where backups go
nudo config set backup.dir "~/Dropbox/nudo"       # keep them in a synced folder
```

How to restore is in [docs/backups.md](docs/backups.md).

## Documentation

- [docs/cli.md](docs/cli.md): the commands.
- [docs/tui.md](docs/tui.md): the terminal UI.
- [docs/configuration.md](docs/configuration.md): the config file, themes, icons and languages.
- [docs/backups.md](docs/backups.md): backups and restoring.
- [docs/server.md](docs/server.md): running `nudod`, locally or in Docker.
- [docs/deploy.md](docs/deploy.md): publishing a server.
- [docs/api.md](docs/api.md): the HTTP API.
- [docs/development.md](docs/development.md): building and testing.
- [ARCHITECTURE.md](ARCHITECTURE.md), [docs/adr/](docs/adr/README.md) and [ROADMAP.md](ROADMAP.md): how it is built, why, and where it goes.

## License

- The Rust code (`nudod`, `nudo` and the TUI) is under the [GNU AGPL-3.0-or-later](LICENSE).
- The mobile app in `app/`, with `app/packages/nudo_api`, is under the [Mozilla Public License 2.0](app/LICENSE).
- The bundled themes keep the licences of their authors: [THEMES-LICENSES.md](THEMES-LICENSES.md).
- The name and logo "nudo" are covered by the [trademark policy](TRADEMARKS.md).
- Contributions need a signed [CLA](CLA.md).

Copyright 2026 Diego Ponce de León
