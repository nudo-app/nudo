# 0053. The nudod image is published to ghcr.io on a version tag, built with kaniko

- Status: Accepted, amended by [0152](0152-ci-and-the-image-are-built-on-github-actions.md)
- Date: 2026-11-17

## Context

An end user's VPS has to pull the `nudod` image. The Forgejo registry is on the tailnet and a VPS cannot reach it. The instance runner runs one job at a time, and its jobs get no Docker daemon: its `config.yml` has `docker_host: "-"`, and the dind it uses is rootless, so it has too few uids for rootless BuildKit.

## Decision

1. **Registry.** ghcr.io, as `ghcr.io/<owner>/nudod`, with a classic token with `write:packages` as the secret `GHCR_TOKEN`, and the owner in the variable `GHCR_OWNER`.
2. **Trigger.** Only `v*` tags, in `.forgejo/workflows/publish.yml`. There is no `:edge` on `main`, so the single runner is not held by every merge. A manual `workflow_dispatch` dispatched on a branch runs the same build with `--no-push` (on a tag ref it pushes).
3. **Tags.** `X.Y.Z`, `sha-<7 chars>` and `latest`; `latest` only if the version has no `-`.
4. **Version.** The job fails unless the tag is `v` plus `[workspace.package] version` of `Cargo.toml` (`scripts/release-tags.sh`, tested in CI). A release is a PR that bumps the version, then the tag.
5. **Build.** kaniko in the job container, from the maintained fork `ghcr.io/osscontainertools/kaniko`, pinned by version and digest. It builds the unchanged `Dockerfile` with `NUDO_COMMIT`, for `linux/amd64`, reading the source through its git context.
6. **Architecture.** amd64 only; arm64 is added if a real deployment needs it.

## Consequences

- The `Dockerfile` does not change.
- The first push needs the one-time setup in [docs/release.md](../release.md), and the package must be made public by hand.
- A build holds the runner for several minutes, on tags only (`timeout-minutes: 60`).
- kaniko is a community fork: bumping it is a deliberate change.
- Images are not signed and there are no `dist` binaries.

## Alternatives considered

- **The Forgejo registry.** Rejected: not reachable from a user's VPS.
- **`docker build` or buildx in the job.** Not possible: no daemon in the jobs.
- **Rootless BuildKit.** Rejected: the rootless dind does not have the uids for a nested user namespace.
- **The archived upstream kaniko.** Rejected: it fails on `RUN --mount=type=cache`, which the `Dockerfile` uses.
- **`:edge` from `main`.** Rejected: it would hold the single runner on every merge.
