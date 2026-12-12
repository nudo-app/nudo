# nudo

**A to-do list that lives where you work.** Every repo or directory has its own. You manage it from the terminal and your AI agents through the CLI, always on the same data, on your own server, with automatic backups.

Tasks anchored to each repo or directory. Manage them from AI agents (the `nudo` CLI), a terminal UI, a Superlist-style desktop app and, later, your phone. Everything talks to your own server over Tailscale, with configurable backups.

> Early development: the core, the server and the CLI work, locally or against a server; backups are automatic, Docker is supported, and there is a terminal UI. Vision and roadmap: [docs/PLAN.md](docs/PLAN.md) · Architecture: [ARCHITECTURE.md](ARCHITECTURE.md) · Decisions: [docs/adr/](docs/adr/README.md)

## How it works

- `nudod` is the server. It owns a single SQLite database and exposes an HTTP API.
- `nudo` is the client: the CLI, and a terminal UI (`nudo` with no arguments, or `nudo tui`). It figures out which project you are in and talks to `nudod`.
- A git repo is a project automatically: any subdirectory belongs to the repo root, and the same remote cloned elsewhere is the same project. A plain directory becomes a project with `nudo init`; its subdirectories belong to it, and the nearest project wins, so a directory project can sit inside another one. A git repo is one project as a whole: nothing inside it can become a project, beyond a repo of its own.

How the pieces fit together, and the rules that keep them that way, is in [ARCHITECTURE.md](ARCHITECTURE.md).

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
cargo run -p nudo-cli -- ls   # run the working copy without installing it
```

CI (`.forgejo/workflows/ci.yml`) runs these checks on every pull request and on every push to `arch` (not on `main`, which only takes up-to-date pull requests that passed them), plus `cargo deny` once a week; run them before pushing to get the same result:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo llvm-cov --workspace --all-features --fail-under-lines 90   # the tests, with at least 90 % line coverage (see below)
cargo deny --locked check advisories licenses bans sources        # dependencies, against deny.toml
NUDO_TOKEN=ci docker compose --env-file deploy/vps/.env.example -f deploy/vps/compose.yaml config --quiet   # the VPS compose file
NUDO_TOKEN=ci docker compose --env-file .env.example -f compose.yaml config --quiet                         # the root compose file
```

The 90 % counts the inline `#[cfg(test)]` modules too (`cargo llvm-cov` only leaves out `tests/` directories and `*_tests.rs` files), and they are almost as many lines as the production code, so it is about 80 % of the production code.

`cargo llvm-cov` needs `cargo install cargo-llvm-cov` and `rustup component add llvm-tools-preview` once; `cargo test` runs the same tests without measuring coverage. `cargo deny` needs `cargo install --locked cargo-deny` once. The compose checks need Docker Compose v2 (no daemon is used). `cargo test` (and `cargo llvm-cov`) needs `rust-code-analysis-cli` on the `PATH`, which the cognitive complexity test runs: `cargo install rust-code-analysis-cli --locked` once. On macOS it only builds with `CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo install rust-code-analysis-cli --locked`.

The installed `nudo` in `~/.cargo/bin` is a fixed copy: it does not pick up changes in the repo until you run `cargo install --path crates/nudo-cli` again. A TUI that is already open keeps running the old code; quit and reopen it. Changes to `nudod` only take effect where the server runs: reinstall it for local mode, or redeploy it (e.g. rebuild the Docker image) when `nudo` talks to a remote server.

`nudo --version` and `nudod --version` print the workspace version, set in the root `Cargo.toml`, plus the commit they were built from, like `0.1.0+8eb107d`.

## Local mode (one machine, no server)

Install both binaries side by side and just use `nudo`. When the configured server is on this machine (the default, `http://127.0.0.1:7878`) and is not running, `nudo` starts `nudod` in the background and waits for it. The database lives in `~/.local/share/nudo/nudo.db` and the server log in `~/.local/state/nudo/nudod.log` (both follow `XDG_DATA_HOME` / `XDG_STATE_HOME`).

`nudo stop` stops it (it starts again with the next command). To turn auto-start off, set `NUDO_AUTOSTART=0` or `autostart = false` in the config file. Moving to a server later is a matter of copying `nudo.db` there and pointing `NUDO_SERVER` at it.

## Backups

`nudod` backs up the database by itself: a few minutes after the last change, and when it stops. Each backup is a standalone SQLite file, checked with `PRAGMA integrity_check` and FTS5's own check of the search index before it is kept. If only the search index is wrong, the backup rebuilds it from the tasks, in the backup and in the live database, and `nudo backup` says so. It keeps the 10 most recent backups plus one a day for 30 days.

Deleting a task hides it, and `nudod` removes it for good 90 days later (`--purge-after`). After that a deleted task can only come back from a backup.

By default backups go to `backups/` next to the database, so they are only on this disk. To keep them somewhere safer, point them at a folder that is already synced to the cloud (iCloud Drive, Dropbox, Google Drive, OneDrive, kDrive…):

```sh
nudo backup                                       # back up now, show where backups go
nudo config set backup.dir "~/Library/Mobile Documents/com~apple~CloudDocs/nudo"
```

`nudo backup` lists the cloud folders it finds on the machine when the backups are only on the local disk. Backups are written under a temporary name and renamed when complete, so sync clients never upload a half-written file. Never point a sync client at the live database itself.

To restore, stop the server, remove the database together with its WAL files, and copy a backup in its place:

```sh
nudo stop
cd ~/.local/share/nudo
rm -f nudo.db nudo.db-wal nudo.db-shm     # stale WAL files would corrupt the restored copy
cp backups/nudo-<timestamp>.db nudo.db
```

## Run the server

```sh
nudod                                             # local only, default database
nudod --listen tailscale:7878 --token <secret>    # reachable over Tailscale
```

| Option | Env var | Default | Meaning |
|---|---|---|---|
| `--db` | `NUDO_DB` | `$XDG_DATA_HOME/nudo/nudo.db` (usually `~/.local/share/nudo/nudo.db`) | SQLite file; created and migrated on start. The full path is logged at startup |
| `--listen` | `NUDO_LISTEN` | `127.0.0.1:7878` | Address to bind. `tailscale:<port>` binds only to this machine's Tailscale IP |
| `--token` | `NUDO_TOKEN` | none | If set (at least 32 characters, e.g. `openssl rand -hex 24`), every existing route except `/health` requires `Authorization: Bearer <token>`. Unknown paths and wrong methods answer 404/405 without it. Without a token, requests a web page could make are refused (see below) |
| `--backup-enabled` | `NUDO_BACKUP_ENABLED` | `true` | Take automatic backups |
| `--backup-dir` | `NUDO_BACKUP_DIR` | `backups/` next to the database | Folder for backups |
| `--backup-keep` | `NUDO_BACKUP_KEEP` | `10` | Most recent backups to keep |
| `--backup-days` | `NUDO_BACKUP_DAYS` | `30` | Also keep one backup a day for this many days |
| `--backup-delay` | `NUDO_BACKUP_DELAY` | `300` | Seconds without changes before a backup, and at most 6 times that after the first change |
| `--purge-after` | `NUDO_PURGE_AFTER` | `90` | Days a deleted task is kept before it is removed for good, checked at startup and every 24 hours; `0` keeps them forever |
| `--trusted-proxies` | `NUDO_TRUSTED_PROXIES` | loopback | Comma-separated IP addresses or networks (`10.0.0.0/8`) of the proxies whose `X-Forwarded-For` is believed, to tell clients apart for the failed-attempt limit and `/shutdown`. A list replaces the default |
| `--delay` | `NUDO_DELAY` | none | Seconds added to every request except `/health`, to try clients on a slow connection. Accepts fractions, such as `0.3` |
| `--health-check` | | | Check that a server answers on the `--listen` address and exit with 0 (healthy) or 1 |

The backup options override `[backup]` in the config file.

Check it is up:

```sh
curl http://127.0.0.1:7878/health
```

Without a token, a web page open in your browser could reach the server too, since the browser runs on the same machine. So nudod refuses what a page could send, with 403 `cross_site`:

- a `Host` other than `localhost` or a loopback IP (any port), when it listens on loopback. This stops DNS rebinding. Listening elsewhere (`tailscale:<port>`, `0.0.0.0` in Docker), any name is accepted;
- an `Origin` other than `http://` or `https://` plus `localhost` or a loopback IP (any port);
- any method but `GET` and `HEAD` without a `Nudo-Client` header, with any value. `nudo` sends it on every request; a page cannot without a CORS preflight, which nudod never answers.

`/health` is exempt, and with a token none of this applies. Writing from a script takes the header:

```sh
curl -X POST -H 'Nudo-Client: curl' http://127.0.0.1:7878/backup
```

An older `nudo` gets 403 `cross_site` on writes to a newer `nudod` without a token: install both from the same version. Reaching a local server without a token by another name (an `/etc/hosts` alias, `mymac.local`) gets 403 too: use `localhost` or `127.0.0.1`, or set a token.

## Run with Docker

The image holds a single static `nudod` (about 12 MB, nothing else inside). With Docker Compose:

```sh
cp .env.example .env      # set NUDO_TOKEN (openssl rand -hex 24) and the rest
docker compose up -d
```

Released images are published on `ghcr.io/<owner>/nudod` (`:X.Y.Z` and `:latest`, amd64 only); see [docs/release.md](docs/release.md).

The image has no `.git`, so the server's version has no commit unless the build gets it: `NUDO_COMMIT=$(git rev-parse --short HEAD) docker compose up -d --build`.

- **Health**: the image has a `HEALTHCHECK` (`nudod --health-check`), so `docker ps` and monitoring tools show it as healthy or unhealthy.
- **Data** lives in the `nudo-data` volume (`/data/nudo.db` inside the container).
- **Backups** go to `NUDO_BACKUP_PATH` on the host (`./backups` by default), so your own backup or sync tool can pick them up. `docker compose stop` takes a final backup of unsaved changes. `NUDO_BACKUP_KEEP`, `NUDO_BACKUP_DAYS`, `NUDO_BACKUP_DELAY` and `NUDO_PURGE_AFTER` in `.env` are optional; unset, nudod's defaults apply.
- **Network**: `NUDO_BIND` picks the host address to publish on: `127.0.0.1` for this machine only, or the host's Tailscale IP (`tailscale ip -4`) to reach it from your other devices.
- **Permissions**: the server runs as `NUDO_USER` (`10001:10001` by default), which must be able to write the backup folder. With rootful Docker use your own user (`id -u`:`id -g`); with rootless Docker or Podman use `0:0`, which maps to your user on the host. A new data volume, or a new named volume mounted at `/backups` with plain `docker run`, accepts any user, but changing `NUDO_USER` later means handing the existing files to the new user, e.g. `docker run --rm -v <project>_nudo-data:/data alpine chown -R <uid>:<gid> /data` (the same for a `/backups` volume).

To publish it on the internet, with Tailscale Serve, Caddy or nginx in front and a session for each device, see [docs/deploy.md](docs/deploy.md); `deploy/vps/` has the compose files for a VPS.

`scripts/docker-smoke.sh` builds the image and checks these permissions against a real Docker daemon (default user, `1000:1000`, `0:0`, an existing volume before and after the `chown`, and a named `/backups` volume). It removes everything it creates.

Then point clients at it, for example in `~/.config/nudo/config.toml`:

```toml
server = "http://my-server.tailnet.ts.net:7878"
token = "<the NUDO_TOKEN from .env>"
```

`nudo stop` cannot stop a server in a container; use `docker compose stop`.

## Use the CLI

Point `nudo` at your server, either with environment variables or in `~/.config/nudo/config.toml` (or `$XDG_CONFIG_HOME/nudo/config.toml`, or the file in `$NUDO_CONFIG`):

```toml
server = "http://my-server.tailnet.ts.net:7878"   # env: NUDO_SERVER (default http://127.0.0.1:7878)
token = "<at least 32 characters>"                  # env: NUDO_TOKEN (the default token: used by a server with none of its own)
autostart = true                                  # env: NUDO_AUTOSTART (local servers only)
lang = "es"                                       # env: NUDO_LANG (default: from the locale)
author = "Diego"                                  # env: NUDO_AUTHOR (name of your comments; default: the system user's full name)

[[remote]]                                        # the remote servers kept, each with its own token; `server` picks the active one
url = "http://my-server.tailnet.ts.net:7878"
token = "<at least 32 characters>"                # the token for this server; without it, `token` above is used

[tui]
icons = true                                      # env: NUDO_TUI_ICONS (false if the icons show as boxes)
theme = "default"                                 # env: NUDO_TUI_THEME (an embedded theme or a file in the themes folder, see below)
density = "compact"                               # env: NUDO_TUI_DENSITY (compact, or comfortable for more room in the list)

[backup]                                          # read by nudod
enabled = true                                    # env: NUDO_BACKUP_ENABLED
dir = "~/Dropbox/nudo"                            # env: NUDO_BACKUP_DIR (default: backups/ next to the database)
keep = 10                                         # env: NUDO_BACKUP_KEEP
days = 30                                         # env: NUDO_BACKUP_DAYS
delay = 300                                       # env: NUDO_BACKUP_DELAY (seconds after the last change)
```

You can edit the file by hand or with `nudo config` (`nudo config set <key> <value>`, `get`, `unset`; plain `nudo config` shows the file). For `server`, `token`, `autostart`, `lang`, `author`, `tui.icons`, `tui.key_hints`, `tui.theme`, `tui.background` and `tui.density`, `get` prints the value in use and says when it comes from the environment or a default: `nudo config get server` tells you which server you are talking to. For `backup.*` keys it prints the file value or nudod's default, which nudod's own flags or environment may still override. Comments in the file are kept. Changing a `backup.*` key restarts a running local server so it takes effect.

`tui.icons` is on by default (but see Terminal.app below): the TUI shows [Nerd Font](https://www.nerdfonts.com) icons for git projects (instead of `[git]`), the fixed views, the server's location and state, tasks with notes, comments or remotes, the Overdue, Today and Upcoming sections, and round caps on the label pills. A task's due date shows as text with no box, after an alarm clock (⏰, or `◷` with icons off): red when overdue, yellow for today, and a soft grey otherwise. Ghostty, WezTerm and kitty include those symbols whatever font you use, but the ones Ghostty includes take one cell and look small: for full-size icons there, set a Nerd Font that is not a Mono variant (such as Hack Nerd Font) as the terminal font; other terminals (Terminal.app, iTerm2, Alacritty, VS Code…) need a Nerd Font set as the terminal font. A terminal app cannot ask whether the font has a glyph, so if you see empty boxes or question marks instead of icons, turn them off. The one exception is Terminal.app: when nothing sets `tui.icons`, nudo reads the font of its default and startup profiles from its preferences and leaves the icons off if either is not a Nerd Font (by its PostScript name, such as `HackNFM-Regular`); a patched font with an odd name is fixed with `nudo config set tui.icons true`. Inside tmux or over ssh this is not detected. The Settings tab's Icons row goes through Automatic, on and off: Automatic deletes `tui.icons` and shows what was detected, like `Automatic (off)`.

```sh
nudo config set tui.icons false   # or NUDO_TUI_ICONS=false
```

The symbol of a task in a stage that its project marks as blinking (`nudo stage edit <id> --blink`; `planning`, `in-progress` and `on-review` do after `nudo stage init`) alternates `○` and `●` in the stage colour, every half second and all in sync. The name of a stage comes from its project (`nudo stage`). Its colour is the theme's when the stage has a tone (the stages of the template, `nudo stage add --tone <tone>` and the stages the migration gave one): the theme's `[tones]` entry, where the roles `accent`, `success`, `warning` and `danger` follow the theme's palette. A stage that has only a hex colour keeps it in every theme. A theme's `[stages]` table is accepted and ignored, and the `mono` theme keeps the stage colours.

A task in a stage shows its name (the project's, if it gave one) after a bolt (with `tui.icons`) or `ϟ`, as text in the stage colour with no box, first among its pills (before the date, `waiting` and the labels), in the list and under the subtasks of the detail. It never blinks, and a completed task has none.

`tui.key_hints` is on by default: the footer shows the keys that do something now, with `? help` always last. Set `tui.key_hints` to false (or `NUDO_TUI_KEY_HINTS=false`) to hide the key bar of the main view (list, detail and sidebar) and give its row to the list; `?` still opens the help. The dashboard's keys, the search help, the popups' keys, and messages, errors, inputs and confirmations still show.

In Today, Upcoming and All, a top-level task's project goes before its title, as `project ›` in the dim colour; a name wider than half the row is cut.

`tui.density` sets how much room the TUI's list leaves between rows: `compact` (the default) puts them one under the other, and `comfortable` leaves a blank line between rows, which carries a faint dashed rule between two tasks at the same level (not under a parent nor under its last subtask), whose colour is the theme's `surfaces.separator`. In `comfortable`, a task's pills (stage, date and labels) also go after the marks of the last line of its title, when they all fit there; otherwise they stay below it, under the short id (or under the title, with the ids hidden), as in `compact`. The task detail is spaced the same way: its title takes its labels after it (all of them or none), and its subtasks put their labels on their line in the same way.

The TUI's colours come from a theme. Each colour may differ for a dark and a light terminal: the TUI asks the terminal which one it is at start, again when it gets the focus back and every two seconds without input, so a switch between light and dark shows within moments. `tui.theme` (or `NUDO_TUI_THEME`) names it; `default`, `mono` (no colour but grays) and twenty from well-known families (`dracula`, `catppuccin-mocha`, `nord`, `gruvbox-dark`, `tokyonight-night`, `solarized-light`, `rose-pine`, `kanagawa-wave`, `onedark` and their other variants; their licences are in [`THEMES-LICENSES.md`](THEMES-LICENSES.md)) are the embedded ones, and `nudo theme list` shows them with the ones in your themes folder. To make your own, create `<name>.toml` in the `themes` folder next to the config file (`~/.config/nudo/themes/`, or `themes/` beside the file in `$NUDO_CONFIG`) and set `tui.theme = "<name>"`. A theme names the keys it changes and takes the rest from the theme in its `extends`, which may itself extend another:

```toml
# ~/.config/nudo/themes/mine.toml
extends = "default"

[palette]
accent = "#ff8800"                          # a name, a 0-255 index, "#rrggbb" or "reset"
dim = { dark = "darkgray", light = 244 }    # a value may differ with the terminal's background

[markdown]
heading = { fg = "accent", bold = true }    # a style: fg, bg, bold, italic, underlined

[syntax]                                    # the tokens of a fenced code block that names its language
keyword = { fg = "blue", bold = true }

[tones]                                     # the colours of the stages with a tone: red ... bright_cyan and the mixed orange, lime, teal, azure, violet and pink (which a theme that leaves them out gets by mixing the normal tones next to them), or a role
blue = { dark = "#5fafff", light = "#005fd7" }
danger = "danger"                           # a role names the palette colour it follows
```

`tui.background` (or `NUDO_TUI_BACKGROUND`) is `terminal` (the default) or `theme`. With `terminal` the TUI is drawn on the terminal's own background, which keeps its transparency, blur or image. With `theme` it is drawn on the `[background]` of the theme (`color`, and `text` for the text on it), in the light or dark styles that colour calls for, whatever the terminal's mode is; the catalog's themes have one, `default` and `mono` do not. It needs a terminal with 24-bit colour (`COLORTERM=truecolor`) and a theme with a `[background]`: without them the terminal's is used and the Settings row says why. A `[background]` is optional in your own themes too:

```toml
[background]
color = "#1e1e2e"
text = "#cdd6f4"
```

A theme named like an embedded one replaces it, and its `extends` of that same name points to the embedded one. Names are letters, digits, `-` and `_`. The keys are those of [`default.toml`](crates/nudo-cli/src/theme/default.toml), which says what each is for; a typo, a missing theme or a loop of `extends` stops the TUI with the file and the reason, and how to get past it (`nudo config unset tui.theme`). `nudo theme check <file>` loads a theme file the way the TUI does (`extends` parents are found in the themes folder) and says whether it is valid, with `--json` too, without starting the TUI. `nudo theme show [name]` tells a theme's background (the one in use if no name is given), for programs that want to match it, with `--json` too. In the dashboard's Settings tab, `enter` on the Theme row opens a list you can filter by typing (`◐` marks a dark theme and `◑` a light one) that shows each theme as you move through it; `enter` saves the one selected and `esc` goes back to the one in use. Changes to `tui.theme`, `tui.density` and the files in the themes folder apply to the open TUI within a second; if the new one is invalid, the previous one stays and the footer says why. The other keys apply on restart. Colours given as `"#rrggbb"` become the nearest of the 256 colours on a terminal without 24-bit colour.

The language of `nudo`'s text is the first of these that is set: `NUDO_LANG`, `lang` in the config file, `LC_ALL`, `LC_MESSAGES`, `LANG`, then English. Locale values are normalized (`es_ES.UTF-8` is `es`, `pt_BR` is `pt-BR`, `zh_CN` is `zh-Hans`, `ja_JP.UTF-8` is `ja`), and `C` or `POSIX` mean English. A language `nudo` has no translation for falls back to English, as does any message missing from a language. `--json` output and `--help` are always in English.

Supported languages:

| Language | Code | Inbox shown as |
| --- | --- | --- |
| English (the fallback) | `en` | Inbox |
| Spanish | `es` | Bandeja de entrada |
| Simplified Chinese | `zh-Hans` | 收件箱 |
| Brazilian Portuguese | `pt-BR` | Caixa de entrada |
| German | `de` | Eingang |
| French | `fr` | Boîte de réception |
| Russian | `ru` | Входящие |
| Japanese | `ja` | 受信箱 |

The Chinese, Portuguese, German, French, Russian and Japanese translations are machine translations that no native speaker has reviewed yet. Corrections are welcome: the text of each language is in `crates/nudo-cli/i18n/<code>/nudo.ftl`, so open an issue or a pull request. The inbox's stored name stays `Inbox` in every language, and `nudo` accepts either name.

Then, from anywhere inside a repo:

```sh
nudo add "Write the Dockerfile" --due tomorrow   # today, friday, +3d, 2026-10-20, mañana, viernes… (also fr, de, pt, ru, zh, ja); add a time: "tomorrow 10:00", "2026-10-20 18:30", "9:15" (today)
nudo add "Pin the base image" --parent ca7389    # subtask (IDs are the last 6 characters shown)
nudo ls                                          # open tasks of this project
nudo ls --all --today                            # every project; also --overdue, --upcoming, --no-date, --done
nudo standup                                     # done yesterday (Monday: Friday, then the weekend); done, overdue and due today; due tomorrow
nudo standup --date 2026-11-16                   # as of another day (also relative: -3, yesterday)
nudo standup api web                             # only those projects (names or ids)
nudo done ca7389                                 # also: undo, rm, show
nudo done ca7389 --at yesterday                  # done at a past time
nudo edit ca7389 --due friday --notes "…"        # --title, --due, --no-due, --notes
nudo edit ca7389 --parent 4f2e1b                 # make it a subtask; --no-parent moves it back to the top level
nudo edit ca7389 --project api                   # move it, with its subtasks, to another project (name or id)
nudo edit ca7389 -l "type/bug" --unlabel ui      # labels of this project, created on first use; also add -l
nudo labels                                      # this project's labels with their open tasks
nudo stage ls                                    # this project's stages with their colours; `init` adds planning, ready, in-progress and on-review, `add`, `edit`, `rm --to` and `mv` change the list (`-p` for another project)
nudo comment add ca7389 "Wait for the release?"  # signed as --author, NUDO_AUTHOR, `author` in the config or your system name; also: comment ls ca7389, comment edit <comment> -- <text>, comment rm <comment>… (deleted for good)
nudo remote add ca7389 https://github.com/acme/app/pull/7  # link a task to an issue, PR or web page; --service for an unknown host
nudo remote ls ca7389                            # also: remote rm ca7389 <link>…, remote find <url> (the tasks linked to it)
nudo device add phone                            # a single-use code, as text and as a QR, to pair a new device; the server must require a token
nudo login https://nudo.example/nudo ABCD-EFGH    # on the new device: pair it with the server (asks for the code if it is missing); saves `server` and the token in that URL's `[[remote]]` entry
nudo device ls                                   # the devices with access to the server; also: device revoke <name or id> (cuts it off at once)
nudo search docker                               # every project, open and completed
nudo search docker --here --open                 # this project's open tasks; also --done
nudo search ca73                                 # a task id or short-id prefix finds that task first
nudo projects                                    # --paths: also their paths on this machine
nudo export > backup.json
nudo backup                                      # back up the database now
```

- In a plain directory, run `nudo init` once first. It also works inside another directory project, though not inside a git repo: the nearest one wins from then on, but there is no hierarchy. Tasks stay in the project they were added to, and `nudo ls` shows only the current project, not the ones around or inside it. Paths are per machine, so where the inner project hasn't been initialized, its directories still belong to the outer one. If a directory that holds a project later becomes a git repo, the repo takes over its subdirectories, and the inner project's tasks are only reachable from the global views; `nudo init` in the repo lists those projects.
- If a plain directory or a repo without a remote moves, run `nudo link <project>` from its new location. nudo suggests it when a project with the same directory name has a path that no longer exists, and `nudo projects` marks those projects. A missing path is only a hint (it may be an unmounted disk), so nothing changes on its own. `nudo init --new` creates a new project instead. Paths are per machine, and a repo with a remote needs none of this, unless its remote changed (the repo was renamed on the forge, or moved to another forge): in the same checkout, change the remote and run any `nudo` command, and the project takes the new key; in a clone in another directory, run `nudo link <project>`, which does the same and moves the path. The old remote stays as an alias, so clones that still have it keep finding the project. nudo suggests `link` when a known checkout has the new remote now.
- To use a plain directory project on another machine, `cd` to the directory there and run `nudo link <project>`: when the project has no path on that machine, `link` adds this one instead of moving anything. `nudo init` there fails with `project_exists` (the key is taken) and points to that command.
- `nudo rename <name>` renames the current project, or another one with `--project <name or id>`. Only the name changes: the project is still found by its key and paths, and a later `resolve` or `link` keeps the new name. Names need not be unique, so two directories called the same can be told apart this way; the inbox can't be renamed. `nudo projects rm <project>` deletes a project, by name or id, with all its tasks and labels, on every machine. In a terminal it asks first (unless the project is empty); without one, or with `--json`, it needs `--yes` and fails with the code `confirm_required` otherwise. The inbox can't be deleted, and a git repo gets a new, empty project the next time you run `nudo` in it.
- `--inbox` adds a task to the inbox from anywhere.
- `-C <dir>` runs as if started in another directory.
- `--json` prints JSON (errors go to stderr as JSON too), for scripts and agents.

## Terminal UI

Run `nudo` with no arguments in a terminal (or `nudo tui`). It opens on the project of the current directory, or on Today outside any project (`nudo --all` opens on every project), and updates live when tasks change elsewhere, for example when an agent adds one. Rows of tasks changed elsewhere stand out for 5 seconds; changes the list does not show are summed up in the footer by project (`+2 tasks in other-project`). What you change in the TUI itself is not highlighted. When the server's semver differs from the client's, the header says so in yellow, on its right: the server then needs updating, or the client does. In a narrow window that warning goes first.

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

The sidebar lists the views, then the inbox on its own, then the projects. Long panels show a scrollbar on their right edge, only when something does not fit: thick on the panel the keys act on, thin on the others. The header shows the view and, for a project with a path on this machine, that path in parentheses: two projects with the same name can be told apart there. The sidebar shows the server under the version, its mark and name green while connected, yellow while connecting and red while offline (with icons, a cloud for a remote server, crossed out while offline, and a laptop for one on this machine). The header's right side stays empty while all is well: it shows the spinner while something is on its way, the state while the connection is not up (such as `server unreachable`), and the API warning. When the whole path does not fit beside them, they go to a line of their own above, and the path is cut as needed; with nothing on the right, the path is cut on the one line. The client's version goes below the sidebar's logo, and nowhere else; the logo, the version and the server stay on top of the sidebar however short it is, which then scrolls, bringing the current view into sight when it changes. Panels share the width only when each gets its least: the sidebar's column is 32 wide and the list needs 50 beside it, so below 82 columns the sidebar's column hides, and the open task needs 45 beside the list, so it goes beside it from 95 columns besides the sidebar; otherwise the panel with the keys takes the whole width. Narrower than 32 columns, a panel is drawn 32 wide and cut at the right edge. So it fits a side panel in tmux or herdr next to your agent: there `←` or `b` show the sidebar over the whole width instead of the list, and `→`, `esc` or `b` go back to the list, as does a click on a view. While the sidebar is hidden, a « button on the list's top edge shows it, like `b`; a task open over the whole width has a « button there instead, back to the list. A « button on the sidebar's top edge hides it, like `b`. `z` puts the panel with the keys, the list beside an open task or the open task, over the whole screen, hiding the sidebar and the other panel, and `z` again puts it back; the ⤢ button on the top edge of each of the two does the same, and ⤡ brings it back (`→`, `enter` or a double click on a task of the list over the whole screen open the task over the whole screen, and `←` or the « button on a task over the whole screen go back, to its parent or to the list, over the whole screen too; `esc` leaves it; `b` or the « button opens the sidebar as a drawer beside the panel, with the other panel still hidden and the keys in the sidebar, and `b`, `→`, `esc` or the sidebar's « button put the panel back over the whole screen; changing the view ends it; it is not remembered between runs). The footer's key hints, on a band of their own, take a second line when they don't fit on one. While a popup is open (the help or a picker), the screen behind it darkens, a click outside it closes it like `esc`, and the wheel moves through it like `↑`/`↓`. The screen above the footer darkens too while a y/n question or an input is open there (not the search); a click on the input's text puts the cursor there, and the wheel moves it like `↑`/`↓`. A panel beside another has a frame, in color on the one the keys act on and faint on the others: `←`/`→` move between the sidebar, the list and the open task, and `←` shows the sidebar if `b` hid it. The mouse works too: a click on a view switches to it, a click on a task selects and opens it (without room for the task beside the list, a click only selects it and a double click opens it), a click on the `⏶`/`⏷` at the right end of a task with subtasks folds or unfolds them, a click on a section's header folds or unfolds the section, a click on a subtask of the open task highlights it and a double click opens it, a click on one of its comments highlights it, and a click anywhere else but a scrollbar takes the highlight off, a click on the short id of another task in its notes or comments (underlined when it names a loaded task, such as `Depends on 44862a`), or on the id of its parent in the `parent` field, opens that task, switching to its project's view, showing the completed tasks it is among, or clearing the search or the label filter that hides it, as needed (a subtask opens in its parent, highlighted), and `-` goes back to where you followed the link from, up to 50 times (from the keyboard, `]` and `[` choose the next or previous link in the open task, to a task or a web, mail or file link, shown reversed and scrolled into sight, and `enter` follows or opens it; `esc` or `↑`/`↓` let go of it). A local path written in the notes or a comment (`/abs/file`, `~/file`, `./file`, `src/file.rs`, with an optional `:12` or `:12:3`) is a link too, underlined, when it exists on this machine: relative to the directory of the task's project here, in text and in inline code, never in code blocks, and not over SSH, where the files are on the server; it opens with the system's opener, and a click on a panel moves the keys there; the wheel scrolls the sidebar, and elsewhere moves like `↑`/`↓` in the panel under the pointer. Dragging over the open task selects its text and copies it to the clipboard when you let go, as shown: a line that only wraps on screen comes out whole, and dragging past the top or the bottom scrolls the task. Dragging over the id or the title of a task in the list selects it the same way (with the ids hidden, only the title; the selection stays inside that task and the list does not scroll). A double click on a word of the open task selects that word and copies it the same way; ids, dates, paths, URLs and emails count as one word. It goes through the terminal (OSC 52), which Ghostty and kitty allow, iTerm2 once you let it reach the clipboard, and tmux with `set-clipboard on`. Elsewhere, while nothing is open over the panels or an input is open in the footer, selecting text takes the terminal's bypass modifier (`shift` in most terminals, `option` in iTerm2). A project's open count is preceded by a red count of its overdue tasks, when it has any, as in `1/11`; if the sidebar is too narrow for both, only the red one shows. In the sidebar, `↑`/`↓` change the view; `s` or `/` there open a search at the top of the sidebar: typing narrows the inbox and the projects by name (word by word, ignoring case and accents), `↑`/`↓` choose, `enter` opens the project and goes to its tasks, `esc` closes it; a click on a project opens it, a click elsewhere closes the search, and the wheel scrolls; elsewhere, or with the sidebar hidden, `s`/`/` search tasks; `e` renames the selected project, and `Delete`/`Supr` or `Backspace` delete it and all its tasks for good, asking first if it has any (the inbox can't be deleted, and a git repo gets a new, empty project the next time you run `nudo` in it). Keys: `↑`/`↓` move, `Home`/`End` top and bottom, `x` done or not done, `o` hand the task over to agents or take it back (it sets the `open` stage on a task with no stage and clears it from an `open` one; in any other stage, `needs-input` included, or on a completed task it warns in the footer and writes nothing; it acts on the highlighted subtask too; `u` does not undo it, `o` does), `space` fold or unfold a section (a view with a single section shows its tasks with no header over them) or the subtasks of a task (at the right end of its first line, `⏶` while they show and `⏷` while they are folded, brighter on the selected task; it does nothing on a task with no subtasks, a subtask included), `p` open the dashboard over the whole screen, as does the gear before the name of the view in the header: a project's view opens its project's dashboard (tabs Settings, Stats, Labels, Factory and About), and Today, Upcoming and All open every project's, titled All, with only the tabs that are not of one project (Settings, Stats and About; the stats there count every project: what was completed, the open tasks and the overdue ones of all of them, which needs API level 17 and says to update nudod below it); it opens on Settings the first time in a session, and its tabs are switched with `tab`/`⇧tab`, the number keys or a click on one, the current one in a box; when they do not fit across, those that do show around the current one, with `‹` and `›`, which a click follows, on the sides that have more, and its place, as `2/5`; the Settings tab's Server row shows Local for a nudod on this machine, or the remote server's address, and `←`/`→`/`space` go through Local and each remote server kept in `[[remote]]` (with more than one, its place shows, as `2/3`) and save at once; a remote is checked first, with its own token, and one that fails stays under the cursor, dimmed and marked `not in use` (or `not paired` when it has no token), so that the next arrow skips it or `d` removes it; `enter` types another remote address, which is kept too (one that asks for pairing is kept without a token and not used; the footer says to run `nudo login`), and `d`, `Delete` or `Backspace` on a remote ask first and remove it and its token from this device only, without asking the server, making the server Local if it was the one in use (Local cannot be removed); the change takes effect the next time nudo starts; with a remote server the tab hides the rows of a local nudod (the backups and starting it), which that server's own config decides; the Factory tab edits the project's stages, which a server below API level 12 cannot: without a factory it explains what it is and shows the template, which `i` applies, with the mandatory `open` and `needs-input` already editable; with one it lists a row per stage (mark, name, the id dimmed when it has a name, whether it blinks and its open tasks) and `↑`/`↓` choose, `b` toggles blink, `enter` renames (empty goes back to the id), `c` opens a popup to choose its colour (eighteen swatches of the palette in three rows: the six normal tones, six mixed between them and the six bright ones, which `←→↑↓`/`hjkl` or a click choose, and `enter` saves with both its colours, the dark one and the one for a light background; `tab` goes to a `#` field for any other hex colour, which `enter` saves as the colour of the current background only (the dark one on a dark terminal, the light one on a light terminal) and keeps the other, an invalid one keeping the popup open with the error; `esc` or a click outside cancels), `a` adds a stage after the selected one by its id with the next colours of the palette, `j`/`k` move it down or up, `i` replaces the stages with the template after asking y/n (the tasks of the stages that go are left with no stage), and `Delete`/`Supr` or `Backspace` delete it: it asks first, or where its open tasks go (another stage or none) when it has any, and the mandatory ones are not deleted; each change is sent whole and a refusal of the server shows in the footer; `esc`, `p`, `q` or the « before its title close it, and `ctrl+c` still quits), `i` show or hide the short id of every task in the list, and of the subtasks of the open task (remembered between runs, like the sidebar and the folds; a title that wraps continues under the id), `a` add a task, or a subtask from the open task; end the title with `@date` (`@fri`, `@mañana`, `@+3d`, `@2026-12-01`, any date `--due` accepts; it takes no time, set that with `d` afterwards) to set its due date, and an unrecognized date keeps the input open with an error (`enter` adds the task and closes the input; `esc`, or `enter` on an empty input, closes it), `e` title, `d` due date (with an optional time, like `friday 9:15`; the field shows and writes the whole value, so a date alone removes the time), `t` due today, `+` postpone one day (from the later of the due date and today, so an overdue task goes to tomorrow; both keep the time; both act on the highlighted subtask too, and if the task leaves the view the selection moves to the next one), `n` quick notes typed in place (`enter` saves, `shift+enter`, `alt+enter` or `ctrl+j` add a line; notes that already span several lines open in `$EDITOR` instead), `N` notes in `$EDITOR`, `e` on a highlighted comment of the open task edits it (in `$EDITOR` if it spans several lines), `r` replies to it, as does the reply button at the right end of its byline, after the edit and delete ones (a reply shows right under the comment it answers), `C` comment on the task, or on the highlighted subtask (the same input as `n`'s; the `+ comment` button at the right end of the open task's Comments header opens it too, and once the comment is saved it is highlighted at the top of the comments, which the open task shows newest first, scrolling to it; with the header's button out of sight, another `+ comment` button closes the comments; `u` does not take a comment back), `j`/`k` move the task down or up within its section (or a highlighted subtask under its parent), only in a project view and not in Overdue or Upcoming, which are sorted by due date, or on search results, `m` move (a popup with, in this order, «No parent task» for a subtask, the open top-level tasks of the same project to put it under, and the other projects for a top-level task, which takes its subtasks along; a task with subtasks is only offered projects, and a subtask is never offered a project; it acts on the highlighted subtask of the open task too; type to filter, `↑`/`↓` choose, `enter` moves, `esc` cancels; `j` and `k` are text there), `D` make the task depend on another (the same popup, over the open tasks loaded but the task itself and what it depends on already; type part of the title or of the short id; the server refuses a cycle, and the error shows in the footer; it acts on the highlighted subtask too; `u` does not take it back), `L` labels, as is `l` with the keys on the open task (a popup with the labels of the task's project, those it has checked: type to filter, word by word (`type ui` finds `type/ui`); no label is chosen until an arrow, a page key or `Home`/`End` chooses one (the first arrow chooses the first row), and only then do `space` and `tab` check or uncheck it, while before that `space` types a space and `tab` does nothing (typing or deleting forgets the choice); a click on a label checks or unchecks it; `enter` saves, and with a name typed first checks the first label that matches (unless `space` or `tab` checked one since you last typed), or creates it when its project has none of that name; `esc` or a click outside the popup cancels; it acts on the highlighted subtask too, and a click on a label's pill in the open task takes that label off), `l` filter the list by labels, in every view (the same popup, with the labels of the tasks the view can show: check one or more and `enter`; a task must have all of them, matched by name ignoring case, and a subtask shows under a parent that has them. The header shows them as pills, each a button that takes it off the filter, the last followed by a `✕` that clears the filter, as do `esc` in the list once no task is open and no search is on, and unchecking every label; the button on the list's top edge opens the same popup; the sidebar counts stay unfiltered), `→` or `enter` details (there, the `depends` and `blocks` fields list the tasks the open one waits for and the tasks that wait for it, each as `[short id] title`, the id a link when the task is loaded and plain text with its project when it is not; a task with an open dependency shows `⏸ waiting` in the list, as yellow text with no box; `↑`/`↓` go through those dependencies, which `Delete`/`Supr` or `Backspace` remove after asking, then through the subtasks, which the same keys then act on, then through the comments at the bottom, each once it is on screen, so long notes scroll by first; `Delete`/`Supr` or `Backspace` on a highlighted comment deletes it for good after asking, and the other keys act on the open task; `→` opens the highlighted one (one the list does not show, such as an old completed subtask, opens in the detail alone, with the list left as it is) and `←` goes back to its parent if you opened it from there and the view shows the parent, or else to the list; back in the list, the open task follows the selection), `esc` closes the task, `Delete`/`Supr` or `Backspace` delete the task, always asking first and naming it and how many of its subtasks, open and completed, go with it (`y` deletes, `n` or `esc` keep it), and `u` undoes the last changes made in this session (done or not done, delete, move, parent, due date, labels; press it again to go further back, up to 50; it does not undo changes made elsewhere, or after quitting), `c` cycle completed tasks (today's by default → today's and yesterday's → all → none → today's; the header shows which, as `done: today`, a button that does the same, with a `✕` that hides them, and the button on the list's top edge does the same as `c`), `s` or `/` search (from the sidebar, projects; typed in the header, where it stays as `/text` with a `✕` that clears it and a click on it types in it again; the button on the list's top edge opens it too; while it is typed, a click closes the input, keeping the search, and acts, and the wheel scrolls; on the server, in titles and notes, like `nudo search`: every word must match the start of a word, and a task id or short-id prefix finds that task. It looks through the view's open tasks, then the completed tasks of its project, or of any project in Today, Upcoming and All, the most recent first, those `c` shows), `tab` or `1`–`4` switch views, `?` or `h` help, as does `ctrl+p` (the keys in groups, each description with its keys at the right, `|` between keys that do the same and `/` between those of opposite actions; `↑`/`↓` scroll it when it does not fit), `q` quit. Titles render inline Markdown (`**bold**`, `*italic*`, `` `code` ``, `~~strikethrough~~`) in the TUI only; `nudo ls` and `--json` print the stored text. In the notes and comments of the open task, a link to a web page, an email or a file (`http`, `https`, `mailto`, `file`) shows its text only. A plain click on it, or `enter` once `]`/`[` chose it, opens it with the system's opener (`open` on macOS, `xdg-open` on Linux); over SSH, where that would open it on the server, its address is copied to the clipboard instead. The terminal's link click (cmd+click in iTerm2, Ghostty and WezTerm, ctrl+shift+click in kitty) opens it too, where the terminal supports OSC 8 hyperlinks. Other links show their address beside their text, and copying a selection copies a link's text, not its address. Control characters that older text may still hold never reach the terminal: the CLI prints them as `\u{1b}` and the TUI leaves them out (project names show as `\u{1b}` in both); `--json` keeps them, escaped as JSON. Piped or with `--json`, plain `nudo` lists tasks instead.

As a side panel, the TUI can follow the place you are working in: with `nudo --follow FILE`, whenever the directory written in `FILE` (its first line) changes, it opens that directory's project, if there is one. A directory that is no project leaves the view alone, a change waits while you type, and moving to another view afterwards is kept until the directory changes again. Nothing is created and the server is not asked: the directory is matched against the projects already loaded, by its remote or its path. The project followed also becomes the home project, in place of the one of the directory nudo started in: it gets the `▸` in the sidebar, `0` goes to it, and `a` in Today, Upcoming and All adds there. A terminal multiplexer writes the file, e.g. on every focus change, the working directory of the focused terminal.

The TUI never waits for the server: it opens at once and says so while loading, and if that fails it shows why, with `r` to retry and `q` to quit. Keys typed while the first data loads are kept and run once it arrives, or dropped if the load fails; `q`, `ctrl+c` and, once the load failed, `r` work at once. A spinner in the header tells that something is on its way, past a short wait. Moving around and typing respond at once, unless they come after a key that is waiting its turn. Keys that change something run one after another, each seeing what the one before it left, and the footer says so when a save takes long; if a save or the reload after it fails, the keys queued behind it are dropped. `q` and `ctrl+c` wait for the save on its way; if that save fails, quitting says why and names what was queued behind it and never sent, such as the text of a second add. If the server does not answer, a save can hold them for up to 10 s, and a second `ctrl+c` leaves at once and says that it is unknown whether the save reached the server, along with anything queued that was not sent.

## AI agents

[`skills/nudo/SKILL.md`](skills/nudo/SKILL.md) teaches an agent to manage your tasks through the CLI ("add a task: …", "what's pending here?"). For Claude Code, link it into your skills:

```sh
ln -s "$PWD/skills/nudo" ~/.claude/skills/nudo
```

Any agent can follow the same rules: use `nudo … --json` from the project directory and never touch the database directly.

## HTTP API

Request, response and event types live in `nudo_core::{api,model,backup,project}`.

| Route | Purpose |
|---|---|
| `GET /health` | Liveness and version (no token or `Nudo-Client` header needed; `Host` and `Origin` are not checked) |
| `POST /projects/resolve` | Project for an identity resolved by a client (git repos are created on demand, unless `create` is `false`; creating one answers 400 `control_character` if its name has control characters; a name over 180 characters is cut to 180) |
| `POST /projects/init` | Turn a plain directory into a project (400 `control_character` if the directory's name has control characters; a name over 180 characters is cut to 180) |
| `GET /projects?today=`, `GET /projects/inbox` | Projects with their open task count, and with `today` (`YYYY-MM-DD`, the client's) `overdue_tasks`, the open ones due before it (0 without it); the inbox |
| `GET /projects/paths?machine=` | Paths of every project on a machine |
| `POST /projects/{id}/paths` | Add a path to a project, keeping the others (409 `path_taken` if another project has it) |
| `POST /projects/{id}/move` | Replace a path of a project (`{machine, from, to}`) |
| `POST /projects/{id}/rekey` | Give a git project the keys of the clone that sends them (an identity plus `machine` and an optional `from`, a path of the project that stops being one): the old key stays as an alias (409 `project_exists` if a key already belongs to a project, `path_taken` if the path does, 404 `not_found` if `from` is not a path of the project, 400 `invalid` for the inbox and directory projects; API level 4) |
| `PATCH /projects/{id}` | Rename a project (`{name}`; 400 `invalid` for the inbox, or for a name that is empty or over 180 characters, and 400 `control_character` for one with control characters; emits `project_updated`) |
| `DELETE /projects/{id}` | Delete a project, its paths and all its tasks for good (400 `invalid` for the inbox) |
| `GET /tasks?project_id=…&parent_id=…&status=open\|completed\|all&due=today\|overdue\|upcoming\|no_date&today=YYYY-MM-DD&completed_since=RFC3339&completed_before=RFC3339&limit=N` | List tasks; `parent_id` keeps only that task's subtasks, `completed_since` and `completed_before` bound completion times, and with `status=completed` the most recent come first, so `limit` pages back in time |
| `GET /tasks/count?…` (same filters) | How many tasks match, in total and per project |
| `POST /tasks`, `GET`/`PATCH`/`DELETE /tasks/{id}` | Create, read, edit, delete; a `project_id` in the `PATCH` moves the task, with its subtasks, to the end of that project; a `parent_id` moves it to the end of that task's subtasks, and `null` to the end of the top level (the id and creation date stay); 400 `invalid` if the parent is the task itself, in another project or a subtask, if the task has subtasks of its own, or if one `PATCH` changes both `project_id` and `parent_id`, and 404 `not_found` for a deleted or unknown parent; 400 `invalid` for a title that is empty or over 230 characters, or for notes over 100,000 characters; 400 `control_character` for a title with control characters (line breaks and tabs included) or bidi overrides and isolates, or for notes with control characters other than line breaks and tabs. Notes store `\r\n` and a lone `\r` as `\n`. A `PATCH` checks only the text it changes. Labels: `labels` (names) on `POST`, `add_labels` and `remove_labels` on `PATCH`, in the task's project (its new one when the `PATCH` moves it); a name with no label there creates one, with a color from the palette, and removing one is 404 `not_found`; 400 `control_character` for a name with control characters, `invalid` for one that is empty or over 255 characters. A moved task keeps its labels by name. Every task has `labels`, each `{id, project_id, name, color: "rrggbb", description}` |
| `GET /labels?project=` | The labels of a project, by name, each with `open_tasks` (404 `not_found` for an unknown project) |
| `PATCH /labels/{id}`, `DELETE /labels/{id}` | Rename and recolour a label (`{name?, color?}`, the color six hex digits; API level 19), or delete it, which takes it off every task, trashed ones too (204). 404 `not_found` for an unknown label, 400 `invalid`/`control_character` for a bad name, 409 `label_exists` if another label of the project has the name, ignoring ASCII case (nothing is merged; changing only the case is fine). A patch that changes nothing is 200 and silent; otherwise each live task that has the label is announced as `task_updated`, then `labels_changed` (`{project_id}`) |
| `POST /tasks/{id}/complete`, `POST /tasks/{id}/uncomplete` | Toggle done |
| `POST /tasks/{id}/reorder` | Place a task right next to a sibling (same project and parent): body `{"after": id}` or `{"before": id}`, exactly one; 400 `invalid` otherwise or for a non-sibling, 404 for an unknown task or neighbour; emits `task_updated` for the moved task (siblings may be renumbered without an event) |
| `POST /tasks/{id}/restore` | Undo a delete: brings back the task and the subtasks deleted with it (full ID only; 400 `invalid` if it is not deleted, or its parent is deleted or has become a subtask; emits `task_created`) |
| `POST /tasks/{id}/comments` | Comment on a task: body `{"body_md": "…", "author": "…"}` (`author` is optional, at most 100 characters, one line), answers 201 with the comment (400 `invalid` for an empty body or one over 50,000 characters or an author over 100, `control_character` for control characters in the author, or in the body other than line breaks and tabs; emits `task_updated`). Every task has `comments`, oldest first, each `{id, short_id, task_id, body_md, author, created_at}` |
| `GET`/`PATCH`/`DELETE /comments/{comment}` | Read a comment, replace its body (`{"body_md"}`; 200 with the comment; emits `task_updated`), or delete it for good (204; emits `task_updated`), by its full ID or a fragment of it (404 `not_found`, 409 `ambiguous`, 400 `invalid` for a blank or too long body, `control_character`) |
| `POST /tasks/{id}/links` | Link a task to an issue, a pull request or any web page: body `{"url": "…", "service": "forgejo", "new_remote": false}` (`service` only for a self-hosted forge whose path says nothing about it, or `web` for a page on a forge's host; a host of GitHub, GitLab, Gitea, Forgejo, Bitbucket, Azure DevOps, Gitee, SourceHut, Gerrit, Launchpad or Pagure, or a URL with a path only one of them has, needs none); answers 201 with the new link, or 200 with the link the task already had for that item (another task can link the same item: each task has its own link); 400 `invalid` for a URL of a known forge that names no item; emits `task_updated`. Every task has `links`, each `{id, short_id, source, kind, remote_id, url, title, state}` |
| `DELETE /tasks/{id}/links/{link}` | Unlink, by the full ID of the link or a fragment of it among that task's links (204; 404 `not_found`, 409 `ambiguous`; emits `task_updated`) |
| `GET /links?url=…&service=…` | The task of the oldest live link to the item at that URL, deleted or not, in whatever form of the URL; 404 `not_found` if no task has it. Kept for clients that predate `/links/tasks` |
| `GET /links/tasks?url=…&service=…` | Every task with a live link to the item at that URL, deleted or not, the oldest link first, as a list: `[]` when there is none, never 404 (API level 7, [0094](docs/adr/0094-remote-links-known-forges-any-url-shared-by-tasks.md)) |
| `GET /search?q=…&…` (same filters as `/tasks`) | Full-text search over titles and notes, best matches first (title matches before notes matches); a query that is a task id or a prefix of a short id also returns that task, ahead of the rest; like `/tasks`, only open tasks unless `status` says otherwise. Each result is a task plus `snippet`: an excerpt of the notes with the matches in `**bold**` (the only `**` in it), or `null` if the notes don't match |
| `GET /events` | Server-sent events for live updates: each `data` is an `EventEnvelope`, the event plus `session_id` when the write that caused it sent `Nudo-Session-Id` |
| `POST /shutdown` | Stop the server (only from its own machine) |
| `GET /backup`, `POST /backup` | Backup status; back up now |

`{id}` accepts a full task UUID or a short fragment of it (its last characters).
Notes and comments stored before their length limits existed are kept as they are; only a write of that text is checked.
`nudo` sends a `Nudo-Session-Id` header with a UUID, one per process, on every request; nudod echoes it as `session_id` in the events of that request's writes, so that a client can tell its own changes from the others'. It is optional and not a credential, and a value that is not a UUID is ignored.
Errors are JSON: `{"error": "...", "code": "not_found" | "no_project" | ...}`.
Malformed requests (a bad path, query or body) answer 400 with code `invalid`.
An unknown path answers 404 with code `not_found`; a known path with the wrong method answers 405 with code `method_not_allowed`.
Without a token, a request a web page could have made answers 403 with code `cross_site` (see [Run the server](#run-the-server)); with one, a missing or wrong token answers 401 with code `unauthorized`.

Successful responses follow one rule, which new routes keep:

- `201 Created`: a `POST` that always creates a new resource and returns it (`POST /tasks`).
- `200 OK`: any other success with a body, including action or idempotent `POST`s such as `/projects/resolve`, `/projects/init` (running it again creates nothing), `/tasks/{id}/complete`, `/tasks/{id}/restore` and `POST /backup`.
- `204 No Content`: a write with nothing to return (`POST /projects/{id}/paths`, `DELETE /projects/{id}`, `DELETE /tasks/{id}`).
- `202 Accepted`: accepted, but it finishes after the response (`POST /shutdown`).
