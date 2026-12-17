<img src="https://raw.githubusercontent.com/nudo-app/nudo/main/art/banner-light.svg#gh-light-mode-only" alt="nudo: task management for people, agents and software factories. CLI, terminal UI, AI agents, self-hosted, mobile app soon.">
<img src="https://raw.githubusercontent.com/nudo-app/nudo/main/art/banner.svg#gh-dark-mode-only" alt="nudo: task management for people, agents and software factories. CLI, terminal UI, AI agents, self-hosted, mobile app soon.">

<p align="center">
  <a href="https://github.com/nudo-app/nudo/actions/workflows/ci.yml"><img src="https://github.com/nudo-app/nudo/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://crates.io/crates/nudo"><img src="https://img.shields.io/crates/v/nudo" alt="crates.io"></a>
  <a href="https://github.com/nudo-app/nudo/releases/latest"><img src="https://img.shields.io/github/v/release/nudo-app/nudo" alt="Latest release"></a>
  <a href="https://github.com/orgs/nudo-app/packages/container/package/nudod"><img src="https://img.shields.io/badge/ghcr.io-nudo--app%2Fnudod-blue?logo=docker&amp;logoColor=white" alt="Docker image on ghcr.io"></a>
  <a href="#install"><img src="https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-informational" alt="Platforms: macOS, Linux, Windows"></a>
  <a href="/LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="License: AGPL-3.0"></a>
</p>

![The nudo terminal UI: the factory view, a task with notes and comments, and the layout narrowing to one panel](https://raw.githubusercontent.com/nudo-app/nudo/main/docs/demo.gif)

> Early development: the core, the server, the CLI and the terminal UI work, locally or against a server. Roadmap: [ROADMAP.md](/ROADMAP.md).

## Features

- **A list per project, found by itself.** A git repo is a project automatically, from any of its subdirectories, and the same remote cloned elsewhere is the same project. A plain directory becomes one with `nudo init`.
- **Real-time updates.** When an agent or another machine changes a task, the terminal UI shows it at once, and so will the mobile app.
- **A terminal UI.** Today, Upcoming and per-project views, and mouse support.
- **22 themes.** `default` and `mono` follow your terminal, light or dark, and 20 more come from well-known families (Catppuccin, Dracula, Nord, Gruvbox...): 7 with a light background and 13 with a dark one. You can also make your own.
- **In your language.** The CLI and the terminal UI speak:
  - 🇬🇧 English
  - 🇪🇸 Español
  - 🇨🇳 简体中文
  - 🇧🇷 Português (Brasil)
  - 🇩🇪 Deutsch
  - 🇫🇷 Français
  - 🇷🇺 Русский
  - 🇯🇵 日本語

  Themes and languages are set in the [configuration](/docs/configuration.md).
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
- No telemetry. The only request nudo makes on its own is a check for a new release on GitHub, at most once a day and from the terminal UI only, which sends none of your data, and you can [turn it off](/docs/configuration.md).
- Leave whenever you want: `nudo export` writes everything as JSON, backups are plain SQLite files, and the code is AGPL.

## Choose how to use it

<img src="https://raw.githubusercontent.com/nudo-app/nudo/main/docs/modes-light.svg#gh-light-mode-only" alt="Local: you and your agents talk to nudod on 127.0.0.1, which keeps nudo.db and its backups on your laptop. Remote server: your laptop, desktop and, soon, your phone reach nudod on your own server over Tailscale or HTTPS.">
<img src="https://raw.githubusercontent.com/nudo-app/nudo/main/docs/modes.svg#gh-dark-mode-only" alt="Local: you and your agents talk to nudod on 127.0.0.1, which keeps nudo.db and its backups on your laptop. Remote server: your laptop, desktop and, soon, your phone reach nudod on your own server over Tailscale or HTTPS.">

You can start local and move to a server later. More in [where your data lives](/docs/configuration.md#where-files-live) and [use a remote server](/docs/server.md).

## Install

Install both binaries: `nudo` starts `nudod` by itself when nothing answers. Other ways (cargo, zip) and details: [docs/install.md](/docs/install.md).

**Homebrew (macOS/Linux):**

```sh
brew trust nudo-app/tap
brew install nudo-app/tap/nudo nudo-app/tap/nudod
```

> Homebrew 7 loads formulae only from taps you trust; skip the first line if your Homebrew has no `brew trust`.

**Installer scripts (macOS/Linux):**

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.sh | sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/nudo-app/nudo/releases/latest/download/nudod-installer.sh | sh
```

> They install into `~/.cargo/bin` and add it to your `PATH`; open a new terminal afterwards.

**Windows (installer scripts):**

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.ps1 | iex"
powershell -ExecutionPolicy Bypass -c "irm https://github.com/nudo-app/nudo/releases/latest/download/nudod-installer.ps1 | iex"
```

> x86_64 only. They install into `%USERPROFILE%\.cargo\bin` and add it to your `PATH`; open a new terminal afterwards.

Update with `nudo upgrade`.

## Use a remote server

To share tasks across machines and agents, run `nudod` on a machine that stays on: [docs/server.md](/docs/server.md).

## AI agents

`nudo` ships a skill that teaches an agent to manage your tasks through the CLI. The binary writes it to its data folder every time it runs, and `nudo skill path` prints where. Link that folder once into your agent's skills; for Claude Code on macOS and Linux:

```sh
ln -s "$(nudo skill path)" ~/.claude/skills/nudo
```

Windows, other agents and working on the skill: [docs/agents.md](/docs/agents.md#the-nudo-skill). To build your own software factory with agents on top of nudo's stages, see [docs/agents.md](/docs/agents.md).

## Documentation

- [docs/install.md](/docs/install.md): every way to install and update nudo.
- [docs/cli.md](/docs/cli.md): the commands.
- [docs/tui.md](/docs/tui.md): the terminal UI.
- [docs/agents.md](/docs/agents.md): create your own software factory with AI agents on top of nudo.
- [docs/configuration.md](/docs/configuration.md): the config file, themes, icons and languages.
- [docs/backups.md](/docs/backups.md): backups and restoring.
- [docs/server.md](/docs/server.md): running `nudod`, locally or in Docker.
- [docs/deploy.md](/docs/deploy.md): publishing a server.
- [docs/api.md](/docs/api.md): the HTTP API.
- [docs/development.md](/docs/development.md): building and testing.
- [ARCHITECTURE.md](/ARCHITECTURE.md), [docs/adr/](/docs/adr/README.md) and [ROADMAP.md](/ROADMAP.md): how it is built, why, and where it goes.

## License

- The Rust code (`nudod`, `nudo` and the TUI) is under the [GNU AGPL-3.0-or-later](/LICENSE).
- The mobile app in `app/`, with `app/packages/nudo_api`, is under the [Mozilla Public License 2.0](/app/LICENSE).
- The bundled themes keep the licences of their authors: [THEMES-LICENSES.md](/THEMES-LICENSES.md).
- The name and logo "nudo" are covered by the [trademark policy](/TRADEMARKS.md).
- Contributions need a signed [CLA](/CLA.md).

Copyright 2026 Diego Ponce de León
