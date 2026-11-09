# 0004. Linux and Docker for the reference server

- Status: Accepted
- Date: 2026-10-19

## Context

The first plan asked: "What OS does the server have? (For the systemd or Docker service of `nudod` + Litestream.)" (recovered from commit `894be5a`, translated from Spanish).

## Decision

**Server: Linux + Docker.** The project will be published on GitHub, so the reference install is a Docker image with `docker-compose.yml`, plus the standalone binary for those who do not use Docker. The server is still called `nudod`.

## Consequences

Not recorded at the time.

Note (2026-11-09, moved from PLAN.md): the repo ships the image as `Dockerfile` and the compose file as `compose.yaml`.

## Alternatives considered

Not recorded at the time.
