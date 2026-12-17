<img src="https://raw.githubusercontent.com/nudo-app/nudo/main/art/banner-light.svg#gh-light-mode-only" alt="nudo: task management for people, agents and software factories. CLI, terminal UI, AI agents, self-hosted, mobile app soon.">
<img src="https://raw.githubusercontent.com/nudo-app/nudo/main/art/banner.svg#gh-dark-mode-only" alt="nudo: task management for people, agents and software factories. CLI, terminal UI, AI agents, self-hosted, mobile app soon.">

<p align="center">
  <a href="https://github.com/nudo-app/nudo/actions/workflows/ci.yml"><img src="https://github.com/nudo-app/nudo/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://crates.io/crates/nudo"><img src="https://img.shields.io/crates/v/nudo" alt="crates.io"></a>
  <a href="https://github.com/nudo-app/nudo/releases/latest"><img src="https://img.shields.io/github/v/release/nudo-app/nudo" alt="Latest release"></a>
  <a href="https://github.com/orgs/nudo-app/packages/container/package/nudod"><img src="https://img.shields.io/badge/ghcr.io-nudo--app%2Fnudod-blue?logo=docker&amp;logoColor=white" alt="Docker image on ghcr.io"></a>
  <a href="#install"><img src="https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-informational" alt="Platforms: macOS, Linux, Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="License: AGPL-3.0"></a>
</p>

![The nudo terminal UI: the factory view, a task with notes and comments, and the layout narrowing to one panel](https://raw.githubusercontent.com/nudo-app/nudo/main/docs/demo.gif)

## Why nudo

### Where you work

Every repo or directory has its own tasks. You manage them from the terminal, and your AI agents through the CLI, always on the same data.

### Your data stays yours

nudo never sends your tasks anywhere but your own server. They live in one SQLite file that you own.

### Safe in the cloud you trust

nudo backs up your tasks by itself. Point the backups at a Dropbox, iCloud Drive or Google Drive folder to keep a copy off your machine.

### Locally or on your own server

Start on your laptop, no setup. Add your own server to share tasks across machines and agents, and soon your phone: a mobile app for Android and iOS is on the way.

> Early development: the core, the server, the CLI and the terminal UI work, locally or against a server. Roadmap: [ROADMAP.md](ROADMAP.md).

## Features

- **A list per project, found by itself.** A git repo is a project automatically, from any of its subdirectories, and the same remote cloned elsewhere is the same project. A plain directory becomes one with `nudo init`.
- **Real-time updates.** When an agent or another machine changes a task, the terminal UI shows it at once, and so will the mobile app.
- **A terminal UI.** Today, Upcoming and per-project views, mouse support, themes, and eight languages.
- **A CLI for people and agents.** Commands take `--json` for output that agents parse, and the bundled skill teaches your agents to use it.
- **Software factories.** Give a project stages, such as planning, ready, in-progress and on-review, and agents hand tasks to each other and to you.
- **Tasks with room to work.** Subtasks, dependencies, labels, and comments signed by a person or an agent. Due dates in plain words (`tomorrow`, `viernes`), and links to issues and PRs.
- **Notes and comments in Markdown.** The terminal UI renders them, with links you can click, and opens them in your own editor (`$EDITOR`) when you need more room.
- **A standup in one command.** `nudo standup` shows what was done yesterday, and what is overdue or due today.
- **Backups and export.** Automatic, checked backups, and everything as JSON with `nudo export`.

## How it works

- `nudod` (nudo daemon) is the server. It owns a single SQLite database and exposes an HTTP API.
- `nudo` is the client: the CLI, and a terminal UI (`nudo` with no arguments, or `nudo tui`). It figures out which project you are in and talks to `nudod`.

## Privacy and no lock-in

- Your tasks live in one SQLite file, on your machine or on a server you run. No account, no cloud service in between.
- Local mode listens only on `127.0.0.1`. A remote server is yours, reached over your tailnet or behind your own HTTPS proxy.
- No telemetry. The only request nudo makes on its own is a check for a new release on GitHub, at most once a day and from the terminal UI only, which sends none of your data, and you can [turn it off](docs/configuration.md).
- Leave whenever you want: `nudo export` writes everything as JSON, backups are plain SQLite files, and the code is AGPL.

## Choose how to use it

<img src="https://raw.githubusercontent.com/nudo-app/nudo/main/docs/modes-light.svg#gh-light-mode-only" alt="Local: you and your agents talk to nudod on 127.0.0.1, which keeps nudo.db and its backups on your laptop. Remote server: your laptop, desktop and, soon, your phone reach nudod on your own server over Tailscale or HTTPS.">
<img src="https://raw.githubusercontent.com/nudo-app/nudo/main/docs/modes.svg#gh-dark-mode-only" alt="Local: you and your agents talk to nudod on 127.0.0.1, which keeps nudo.db and its backups on your laptop. Remote server: your laptop, desktop and, soon, your phone reach nudod on your own server over Tailscale or HTTPS.">

You can start local and move to a server later. More in [where your data lives](docs/configuration.md#where-files-live) and [Use a remote server](#use-a-remote-server).

## Install

Install both binaries: `nudo` looks for `nudod` next to itself or on your `PATH`, and starts it when nothing answers. Prebuilt binaries exist for macOS and Linux, on arm64 and x86_64, and for Windows on x86_64 (ARM64 is not built yet). Pick one way.

**Homebrew.** On macOS and Linux, from the [nudo tap](https://github.com/nudo-app/homebrew-tap). Homebrew 7 loads formulae only from taps you trust, so trust it first (skip that line if your Homebrew has no `brew trust`):

```sh
brew trust nudo-app/tap
brew install nudo-app/tap/nudo nudo-app/tap/nudod
```

Update with `nudo upgrade`, or `brew upgrade`.

**Installer scripts.** From the [latest Release](https://github.com/nudo-app/nudo/releases/latest), one script per binary. They install into `~/.cargo/bin` (or `$CARGO_HOME/bin`) and add it to your `PATH` if needed:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.sh | sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/nudo-app/nudo/releases/latest/download/nudod-installer.sh | sh
```

**Windows.** In PowerShell, from the [latest Release](https://github.com/nudo-app/nudo/releases/latest), one script per binary. They install into `%USERPROFILE%\.cargo\bin` (or `%CARGO_HOME%\bin`) and add it to your `PATH` if needed; open a new terminal afterwards:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.ps1 | iex"
powershell -ExecutionPolicy Bypass -c "irm https://github.com/nudo-app/nudo/releases/latest/download/nudod-installer.ps1 | iex"
```

You can also unzip `nudo-x86_64-pc-windows-msvc.zip` and `nudod-x86_64-pc-windows-msvc.zip` from the Release into one folder on your `PATH`. `cargo binstall nudo nudod` and `cargo install nudo nudod` work too, but `cargo install` works on Windows only from the first published version that includes Windows support.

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

The binaries go to `~/.cargo/bin`, which rustup and the installer scripts add to your `PATH`. Open a new terminal, or run `source ~/.cargo/env`, and `nudo` works from any directory. To update, run `nudo upgrade`, which uses the channel that installed nudo, or run the same commands again (`cargo binstall` and `cargo install` also take `--force`).

The TUI tells you in its header when a newer version exists, with the command to update it. For that it asks GitHub for the latest release, at most once a day; turn it off with `update_check = false` in `config.toml` or `NUDO_NO_UPDATE_CHECK=1` ([configuration](docs/configuration.md)). It installs nothing by itself: press `u` in the versions dialog (`v`) to run `nudo upgrade` and relaunch the TUI in the same place, and if the binary is updated while the TUI is open, the header shows a `↻` notice and `r` relaunches it.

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

A server lets several machines, and the agents on them, share the same tasks. `nudod` runs in Docker on a machine that stays on, and every other machine pairs with it.

**1. Start it.** In an empty folder on the server, get the two files and make your `.env`:

```sh
mkdir nudo-server && cd nudo-server
curl -fsSLO https://raw.githubusercontent.com/nudo-app/nudo/main/compose.yaml
curl -fsSLO https://raw.githubusercontent.com/nudo-app/nudo/main/.env.example
cp .env.example .env
```

In `.env`, set `NUDO_TOKEN` to the output of `openssl rand -hex 24`, and `NUDO_BIND` to the server's Tailscale IP (`tailscale ip -4`) so your other machines reach it. The other settings are optional ([docs/server.md](docs/server.md#run-with-docker)).

```sh
docker compose up -d
curl http://<tailscale-ip>:7878/health     # {"status":"ok",...}
```

Without Tailscale, keep `NUDO_BIND=127.0.0.1` and put HTTPS in front, with Caddy or nginx: [docs/deploy.md](docs/deploy.md). Never publish the plain HTTP port on a public address.

**2. Bring your local tasks**, if you used nudo locally: follow [docs/server.md](docs/server.md#move-from-local-mode). Do it before pairing, because it replaces the server's database.

**3. Pair each machine.** The server gives the code for the first one:

```sh
docker compose exec nudod /nudod device add laptop --url http://<tailscale-ip>:7878
```

On that machine, with `nudo` [installed](#install), run the line it prints. The code works once, for 10 minutes:

```sh
nudo login http://<tailscale-ip>:7878 ABCD-EFGH
nudo ls --all
```

From then on, any paired machine adds the next one with `nudo device add <name>`, and the admin token never leaves the server. [docs/deploy.md](docs/deploy.md#pairing-devices) covers revoking devices and recovery.

## AI agents

The nudo skill teaches an agent to manage your tasks through the CLI ("add a task: ...", "what's pending here?"). The `nudo` binary carries it and writes it to its data folder every time it runs, so it is always the version of your binary. `nudo skill path` prints where it is; link that folder once into your agent's skills. For Claude Code on macOS and Linux:

```sh
ln -s "$(nudo skill path)" ~/.claude/skills/nudo
```

On Windows, a junction (no admin rights needed):

```powershell
New-Item -ItemType Junction -Path "$HOME\.claude\skills\nudo" -Target (nudo skill path)
```

After you update nudo, its first run leaves the new skill there and the link is up to date by itself.

As an alternative, [`npx skills`](https://github.com/vercel-labs/skills) installs it from this repository into every agent it detects (add `-a claude-code` for just one):

```sh
npx skills add nudo-app/nudo --skill nudo -g
```

This follows `main`, not your installed version; for the skill that matches your nudo, use `nudo skill path`.

To work on the skill itself, link the checkout instead: `ln -s "$PWD/skills/nudo" ~/.claude/skills/nudo` ([`skills/nudo/SKILL.md`](skills/nudo/SKILL.md) is a copy of `crates/nudo-cli/skill/SKILL.md`; a test keeps them equal).

Any agent can follow the same rules: use `nudo ... --json` from the project directory and never touch the database directly.

To build your own software factory with agents on top of nudo's stages, see [docs/agents.md](docs/agents.md).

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
- [docs/agents.md](docs/agents.md): create your own software factory with AI agents on top of nudo.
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
