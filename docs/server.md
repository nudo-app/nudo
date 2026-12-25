# Running the server

## Quick start: Docker and Tailscale

A server lets several machines, and the agents on them, share the same tasks. `nudod` runs in Docker on a machine that stays on, and every other machine pairs with it.

**1. Start it.** Follow [Run with Docker](#run-with-docker) and, in `.env`, set `NUDO_TOKEN` to the output of `openssl rand -hex 24`, and `NUDO_BIND` to the server's Tailscale IP (`tailscale ip -4`) so your other machines reach it. Then check it answers:

```sh
docker compose up -d
curl http://<tailscale-ip>:7878/health     # {"status":"ok",...}
```

Without Tailscale, keep `NUDO_BIND=127.0.0.1` and put HTTPS in front, with Caddy or nginx: [docs/deploy.md](deploy.md). Never publish the plain HTTP port on a public address.

**2. Bring your local tasks**, if you used nudo locally: follow [Move from local mode](#move-from-local-mode). Do it before pairing, because it replaces the server's database.

**3. Pair each machine.** The server gives the code for the first one:

```sh
docker compose exec nudod /nudod device add laptop --url http://<tailscale-ip>:7878
```

On that machine, with `nudo` [installed](install.md), run the line it prints. The code works once, for 10 minutes:

```sh
nudo login http://<tailscale-ip>:7878 ABCD-EFGH
nudo ls --all
```

From then on, any paired machine adds the next one with `nudo device add <name>`, and the admin token never leaves the server. [docs/deploy.md](deploy.md#pairing-devices) covers revoking devices and recovery.

## Local mode (one machine, no server)

Install both binaries side by side and just use `nudo`. When the configured server is on this machine (the default, `http://127.0.0.1:7878`) and is not running, `nudo` starts `nudod` in the background and waits for it. The database lives in `~/.local/share/nudo/nudo.db` and the server log in `~/.local/state/nudo/nudod.log` (both follow `XDG_DATA_HOME` / `XDG_STATE_HOME`; on Windows they are in `%LOCALAPPDATA%\nudo`, see [configuration](configuration.md)).

`nudo stop` stops it (it starts again with the next command). To turn auto-start off, set `NUDO_AUTOSTART=0` or `autostart = false` in the config file. To move to a server later, see [Move from local mode](#move-from-local-mode).

## Run the server

```sh
nudod                                             # local only, default database
nudod --listen tailscale:7878 --token <secret>    # reachable over Tailscale
```

| Option | Env var | Default | Meaning |
|---|---|---|---|
| `--db` | `NUDO_DB` | `$XDG_DATA_HOME/nudo/nudo.db` (usually `~/.local/share/nudo/nudo.db`; on Windows `%LOCALAPPDATA%\nudo\nudo.db`) | SQLite file; created and migrated on start. The full path is logged at startup |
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
mkdir nudo-server && cd nudo-server
curl -fsSLO https://raw.githubusercontent.com/nudo-app/nudo/main/compose.yaml
curl -fsSLO https://raw.githubusercontent.com/nudo-app/nudo/main/.env.example
cp .env.example .env      # set NUDO_TOKEN (openssl rand -hex 24) and the rest
docker compose up -d
```

It runs the published image, `ghcr.io/nudo-app/nudod` (`:X.Y.Z` and `:latest`, amd64 and arm64; see [docs/release.md](release.md)). Pin `NUDO_TAG` in `.env` to a version; `latest` follows each release. You do not have to upgrade with every release: each one's notes say whether the server needs it, and the TUI shows "server outdated" when the server is behind your `nudo`. To upgrade, set `NUDO_TAG` to the new version and run `docker compose pull && docker compose up -d` (with `latest`, run it as it is).

**Build it yourself.** From a checkout: `NUDO_COMMIT=$(git rev-parse --short HEAD) docker compose -f compose.yaml -f compose.build.yaml up -d --build`. The image has no `.git`, so without `NUDO_COMMIT` the server's version has no commit.

- **Health**: the image has a `HEALTHCHECK` (`nudod --health-check`), so `docker ps` and monitoring tools show it as healthy or unhealthy.
- **Data** lives in the `nudo-data` volume (`/data/nudo.db` inside the container).
- **Backups** go to `NUDO_BACKUP_PATH` on the host (`./backups` by default), so your own backup or sync tool can pick them up. Only the user nudod runs as can read them, so set `NUDO_USER` to the user of that tool (see `.env.example`), and hand it the backups that are already there: `chown -R <uid>:<gid> <folder>`. `docker compose stop` takes a final backup of unsaved changes. `NUDO_BACKUP_KEEP`, `NUDO_BACKUP_DAYS`, `NUDO_BACKUP_DELAY` and `NUDO_PURGE_AFTER` in `.env` are optional; unset, nudod's defaults apply.
- **Network**: `NUDO_BIND` picks the host address to publish on: `127.0.0.1` for this machine only, or the host's Tailscale IP (`tailscale ip -4`) to reach it from your other devices.
- **Permissions**: the server runs as `NUDO_USER` (`10001:10001` by default), which must be able to write the backup folder. With rootful Docker use your own user (`id -u`:`id -g`); with rootless Docker or Podman use `0:0`, which maps to your user on the host. A new data volume, or a new named volume mounted at `/backups` with plain `docker run`, accepts any user, but changing `NUDO_USER` later means handing the existing files to the new user, e.g. `docker run --rm -v <project>_nudo-data:/data alpine chown -R <uid>:<gid> /data` (the same for a `/backups` volume).

To publish it on the internet, with Tailscale Serve, Caddy or nginx in front and a session for each device, see [docs/deploy.md](deploy.md); `deploy/vps/` has the compose files for a VPS.

`scripts/docker-smoke.sh` builds the image and checks these permissions against a real Docker daemon (default user, `1000:1000`, `0:0`, an existing volume before and after the `chown`, and a named `/backups` volume). It removes everything it creates.

Then pair each device, as in [docs/deploy.md](deploy.md#pairing-devices): the server prints a single-use code and the admin token never leaves it.

```sh
docker compose exec nudod /nudod device add laptop --url http://my-server.tailnet.ts.net:7878
nudo login http://my-server.tailnet.ts.net:7878 ABCD-EFGH     # on the new machine
```

Alternatively, for a script or a single machine, point the client at it with the admin token in `~/.config/nudo/config.toml`:

```toml
server = "http://my-server.tailnet.ts.net:7878"
token = "<the NUDO_TOKEN from .env>"
```

### Move from local mode

Do this before pairing any device: it replaces the server's database, and sessions and pairing codes live in it. Install `nudo` and the server from the same version.

```sh
# On the machine you used locally:
nudo backup                     # prints "Saved <path>"; make no changes after this
nudo stop
scp <path> <server>:<folder>/backups/local.db   # or cp, on the same machine

# On the server, in the folder with `compose.yaml`:
docker compose stop nudod
docker run --rm --volumes-from "$(docker compose ps -aq nudod)" alpine sh -c \
  'rm -f /data/nudo.db /data/nudo.db-wal /data/nudo.db-shm \
   && cp /backups/local.db /data/nudo.db && chown 10001:10001 /data/nudo.db \
   && rm /backups/local.db'
docker compose start nudod
```

- `nudo backup` makes a self-contained, verified copy; copying the live `nudo.db` would miss what is still in its `-wal` file. `docker compose cp` does not work here: it creates files as root, and the image has no shell to `chown` them.
- `chown` takes the `NUDO_USER` from `.env` (`10001:10001` is the default). `./backups` is `NUDO_BACKUP_PATH`; if you changed it, put the copy in that folder.
- The local database stays in `~/.local/share/nudo/`, and `nudo` stops starting a local server once `nudo login` points at another one.
- On the same machine, run `nudo stop` first: the local server and Docker both default to `127.0.0.1:7878`.

`nudo stop` cannot stop a server in a container; use `docker compose stop`.
