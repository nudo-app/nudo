# Deploying nudod on the internet

`nudod` speaks plain HTTP and never terminates TLS ([ADR 0049](adr/0049-nudod-speaks-plain-http-behind-a-proxy.md)): the HTTPS comes from Tailscale Serve or from a reverse proxy (Caddy, nginx) in front of it. What the proxy has to do for `nudod` to work behind it is the same in every path, so read "What every proxy must do" whatever you pick.

A deployment that exposes plain HTTP on a public interface sends tokens in the clear. Never publish `nudod`'s own port on a public interface; on loopback, for a proxy on the same host, it is fine.

Pick one:

| Path | Who reaches it | Certificate |
| --- | --- | --- |
| [Tailscale Serve](#tailscale-serve) | your tailnet | Tailscale |
| [Caddy on a VPS](#caddy-on-a-vps-with-docker-compose) | anyone with a paired device | Caddy, by itself |
| [nginx](#nginx) | anyone with a paired device | yours (certbot, ...) |

## What every proxy must do

1. **Send `X-Forwarded-For`.** Without it `nudod` sees every client as the proxy. Caddy, nginx (with the line below) and Tailscale Serve send it.
2. **Be listed in `NUDO_TRUSTED_PROXIES`** (`--trusted-proxies`), or `nudod` ignores that header. The default is loopback only, which is right for a proxy on the same machine and no container, and wrong in every Docker setup (see the next point). The value is a comma-separated list of addresses or networks (`172.30.77.0/24,10.0.0.5`); a list replaces the default, so keep `127.0.0.1` in it if a loopback proxy is also in front.
3. **Inside Docker, trust the whole Docker network.** `nudod` sees the address the connection comes from. In a container that is the bridge's gateway, or the proxy container's address, never loopback and never the client. With the default trust the header is ignored, and then:
   - every client shares one failed-attempt bucket, so one attacker guessing codes on `/pair` can keep it blocked for everyone (ADR 0050);
   - the warning "request came from a trusted proxy without X-Forwarded-For" never fires, because the proxy is not trusted, so a proxy that does not send the header goes unnoticed.

   So give the network a fixed subnet and put that **entire subnet** in `NUDO_TRUSTED_PROXIES`: a proxy container's address depends on the start order, and a proxy on the host reaches a published port from the gateway's address, which is in the subnet too. `deploy/vps/compose.yaml` does this. It applies to the three paths when `nudod` runs in Docker.
4. **Not buffer `/events`.** The event stream carries a keep-alive every 15 s, and the client drops a connection that is silent for 40 s, so a proxy that buffers or times out sooner makes the TUI reconnect over and over.
5. **Let long requests through.** `POST /backup` can take minutes (the client waits up to 600 s). Set the read timeout of the proxy above that for the whole server. `nudod` limits only how long a request may take to arrive: 30 s for the headers, after which it closes the connection without a response (idle connections too), and 30 s for the body, after which it answers 408 `request_timeout`. Every other timeout is the proxy's.
6. **Pass bodies up to 1 MiB.** `nudod` limits them and answers 413 `payload_too_large` itself.

Check it works: `nudod` logs `trusting X-Forwarded-For from [...]` at startup, and after a wrong token its log names your own address, not the proxy's (checklist item 4). `scripts/public-smoke.sh` cannot check this: with a wrong trust everything falls into the proxy's bucket and its 429 checks still pass.

Where `NUDO_TRUSTED_PROXIES` goes: in the `.env` next to the compose file (`deploy/vps/compose.yaml` takes it from `NUDO_SUBNET`), or in the unit when `nudod` runs under systemd (`Environment=NUDO_TRUSTED_PROXIES=...`).

## Pairing devices

Every device has its own session ([ADR 0048](adr/0048-devices-pair-with-a-single-use-code.md)). `NUDO_TOKEN` is the admin's first one, and it is how the first device pairs. From a machine that already has a session, `nudo device add <name>` shows a single-use code valid for 10 minutes, and on the new device:

```sh
nudo login https://nudo.example.com ABCD-EFGH
```

`nudo device add <name>` also draws a QR code with the `nudo://pair` link when the server is not loopback, for a client to scan; `--json` gives `code`, `expires_at` and `link`. `nudo login` stores the server and the token in the config file and prints neither the code nor the token.

**Recovery.** With no device left, or a lost token, create a code from the server's shell. It needs no session: whoever can open the database is the root of trust.

```sh
docker compose exec nudod /nudod device add my-laptop --url https://nudo.example.com
```

Without Docker, `nudod device add my-laptop --db /path/to/nudo.db`. It prints the `nudo login` line to run on the new device.

## Tailscale Serve

Tailscale Serve is the proxy on the tailnet host, in front of `nudod` on the same machine.

```sh
tailscale serve --bg --https=443 http://127.0.0.1:7878
```

Run `nudod` under systemd, listening on loopback (the default), and the default trust is right. In Docker, publish the port on loopback only and trust the network (see "Published port" below). Clients use `https://<host>.<tailnet>.ts.net`.

Check that Serve sends `X-Forwarded-For`: trigger a wrong token (`curl -H 'Authorization: Bearer x' https://<host>.<tailnet>.ts.net/projects`) and look at the `nudod` log, which names the address of the failure. If it names the proxy's address (`127.0.0.1` or the Docker gateway) the header is not being believed: re-read points 1 to 3.

## Caddy on a VPS, with Docker Compose

`deploy/vps/` has complete files to copy to the VPS without the repo: `compose.yaml`, `Caddyfile` and `.env.example`.

1. Point the DNS of a domain at the VPS and open ports 80 and 443 (and 443/udp for HTTP/3).
2. Copy the folder, then `cp .env.example .env` and set `NUDO_DOMAIN`, `NUDO_TOKEN` (at least 32 characters; `openssl rand -hex 24` gives 48) and `NUDO_IMAGE` (`ghcr.io/nudo-app/nudod`; a fork uses its own `ghcr.io/<owner>/nudod`, owner in lowercase and the package public, see [docs/release.md](release.md)). To run code that is not in a release yet, build the image instead: see the comment in `compose.yaml`.
3. `docker compose up -d`. Caddy gets the certificate by itself.
4. Pair the first device (see "Pairing devices").

What the files do:

- `nudod` has no published port: only Caddy, on the same network, reaches it.
- The network has a fixed subnet (`NUDO_SUBNET`, `172.30.77.0/24` by default) and `NUDO_TRUSTED_PROXIES` is that subnet.
- Logs rotate (`max-size: 10m`, `max-file: 5`), or the VPS's disk fills up.
- Caddy needs nothing for the timeouts: `reverse_proxy` has none and `flush_interval -1` sends `/events` as it arrives.
- To serve it under a path (`https://example.com/nudo`), use the `handle_path` block in the Caddyfile; clients take the URL with the path as the server.

**IPv6 clients.** The compose network is IPv4-only, so Docker forwards an IPv6 connection to the published 443 through docker-proxy, and Caddy sees the bridge gateway (`172.30.77.1`) as the client and writes it in `X-Forwarded-For`. `nudod` trusts that address, so every IPv6 client shares one failure bucket. This affects the compose path. If your VPS has IPv6 clients, enable IPv6 on the network (`enable_ipv6: true` and a second `ipam` subnet, such as `fd00:77::/64`) and add that subnet to `NUDO_TRUSTED_PROXIES`, so IPv6 connections arrive with their own address.

**Published port.** To put a proxy on the host (Tailscale Serve, host nginx) in front of the compose file instead of Caddy, delete the `caddy` service, add `ports: ["127.0.0.1:7878:7878"]` to `nudod` and keep the subnet in `NUDO_TRUSTED_PROXIES`: the host reaches the container from the gateway, which the subnet holds. Never publish it on `0.0.0.0` with plain HTTP.

## nginx

A server block, with a certificate you manage:

```nginx
server {
    listen 443 ssl;
    http2 on;   # nginx 1.25.1 or later; before, write `listen 443 ssl http2;`
    server_name nudo.example.com;
    # ssl_certificate and ssl_certificate_key here

    # Matches nudod's own limit: more than this is 413 from nginx, not nudod.
    client_max_body_size 1m;

    location / {
        proxy_pass http://127.0.0.1:7878;
        proxy_http_version 1.1;
        proxy_set_header Connection "";
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;

        # /events is a stream.
        proxy_buffering off;
        proxy_cache off;
        # Above the 600 s of POST /backup, and well above the 40 s of silence the
        # client tolerates on /events.
        proxy_read_timeout 3600s;
        proxy_send_timeout 60s;
    }
}
```

`$proxy_add_x_forwarded_for` appends the address nginx saw to what the client sent, which is what `nudod` reads from the right. For a path (`https://example.com/nudo`), use `location /nudo/ { proxy_pass http://127.0.0.1:7878/; ... }`: the trailing slash strips the prefix.

If `nudod` runs in Docker, publish its port on loopback (`127.0.0.1:7878:7878`) and trust the compose network, as in "Published port". If it runs under systemd, nginx on the same machine needs nothing in `NUDO_TRUSTED_PROXIES`; for nginx on another machine, list its address.

## Backups

The `nudo-backups` volume of `deploy/vps/compose.yaml` holds the backups. Copy them off the VPS, because a VPS disk is not a backup, for example with `docker run --rm -v <project>_nudo-backups:/backups -v "$PWD":/out alpine sh -c "cp -r /backups /out && chown -R $(id -u):$(id -g) /out/backups"`, and keep them with your own tool. The restore recipe in [backups.md](backups.md) is for a database file; with the compose volumes, restore between `docker compose stop nudod` and `docker compose start nudod`, with a throwaway container, so the file belongs to the user nudod runs as:

```sh
docker run --rm -v <project>_nudo-data:/data -v <project>_nudo-backups:/backups alpine sh -c \
  'rm -f /data/nudo.db /data/nudo.db-wal /data/nudo.db-shm \
   && cp /backups/<backup file> /data/nudo.db && chown 10001:10001 /data/nudo.db'
```

## Testing a deployment

`scripts/public-smoke.sh <url> [token]` checks a running server from outside, with `NUDO_TOKEN` as the token:

| Check | Needs |
| --- | --- |
| `/health` over HTTPS with `api_version >= 1` | |
| 401 without a token | |
| a write through the proxy | |
| an SSE event in under 5 s (the proxy does not buffer) | |
| a 2 MiB body is 413 | |
| 429 after 10 wrong pairing codes, and a forged `X-Forwarded-For` does not escape it | |
| `nudo login` with the URL, and `nudo ls --all` with the stored config | `nudo` on the PATH |

Run it against the proxy's public URL, never directly against `nudod`: a forged `X-Forwarded-For` from a trusted peer legitimately names another client. The 429 check blocks `/pair` for the machine running it for 10 minutes (`SMOKE_SKIP_LIMIT=1` leaves it out). It runs that check last, so a repeated run FAILs until the 10-minute window ends. The script does not verify the trust: only the log line does (checklist item 4); with a wrong trust one attacker blocks pairing for everyone, see point 3.

### Checklist against a real VPS

Do it once after the first deployment and after changing the proxy, and post the result as a comment on the deployment task.

1. The certificate is valid (`curl -sSI https://<domain>/health`) and HTTP redirects to HTTPS.
2. `scripts/public-smoke.sh https://<domain>` passes, with no check skipped (the `nudo login` one needs `nudo` on the PATH).
3. `nudod` is not reachable except through the proxy: `curl http://<vps ip>:7878/health` from outside fails.
4. In the `nudod` log, a wrong token (`curl -H 'Authorization: Bearer x' https://<domain>/projects`) names your own address, not the proxy's or the Docker gateway's.
5. Pair another machine with a code from `nudo device add` (QR) or from `docker compose exec nudod /nudod device add <name> --url https://<domain>`; the code works once, and a second use is `invalid_code`.
6. Open the TUI (`nudo`) on a paired device and leave it for 10 minutes: the live stream stays connected, with no reconnect messages in the `nudod` log.
7. Revoke a device (`nudo device ls`, `nudo device revoke`) and check that its next request is 401 `session_revoked`.
8. `docker compose restart nudod` and the paired devices still work; the data is still there.
9. Recovery: `docker compose exec nudod /nudod device add recovery` prints a code and it pairs.
