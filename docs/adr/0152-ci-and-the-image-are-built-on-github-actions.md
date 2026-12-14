# 0152. CI and the image are built on GitHub Actions, for amd64 and arm64, with signed provenance

- Status: Accepted, amended by [0155](0155-distribution-with-cargo-dist-and-crates-io.md) (§1 permissions) and [0156](0156-nudo-on-windows.md) (§1 a Windows job); amends [0053](0053-publish-the-image-to-ghcr-with-kaniko.md) §1, §5 and §6, in force from the move of the repository to GitHub
- Date: 2026-12-13

## Context

The repository is moving to GitHub before it goes public. Until then CI and the image build run on a single instance runner without a Docker daemon (`.forgejo/workflows/`, 0053). On GitHub the jobs run on hosted runners that have Docker, rustup and the `docker compose` plugin, and ARM runners exist, so the reasons for kaniko, a classic token and amd64 only no longer hold. 0053 also left the images unsigned.

## Decision

1. **CI.** `.github/workflows/ci.yml` has the same jobs as the Forgejo one (`changes`, `rust`, `flutter`, `bench`, `check`, `deny`) on `ubuntu-24.04`. It runs on `pull_request` (never `pull_request_target`), `merge_group`, pushes to `main` (so that the `Swatinem/rust-cache` caches are saved on `main` and shared with pull requests), weekly for `deny` and by hand. Every action is pinned by commit SHA, and the default permission is `contents: read`. The required checks are the job names, `check` and `deny`.
2. **Credentials.** The `publish` workflow logs in to ghcr.io with the job's `GITHUB_TOKEN` (`packages: write`). There is no `GHCR_TOKEN` and no `GHCR_OWNER`: the image owner is the repository owner, in lowercase.
3. **Build.** `docker/build-push-action` with buildx on the hosted runner replaces kaniko. The `Dockerfile` does not change.
4. **Architectures.** `linux/amd64` on `ubuntu-24.04` and `linux/arm64` on `ubuntu-24.04-arm`, each built natively. Each job builds and starts the image (`--version`) before any push, so a binary that does not start on one architecture stops both. On a tag each pushes its image by digest, with no tag, and a last job joins the digests into one index under the release tags.
5. **Signing.** The last job attests the index with `actions/attest-build-provenance` (signed SLSA provenance, stored in the registry and in GitHub). Anyone verifies it with `gh attestation verify`. The per-image BuildKit provenance is off, so the index has no extra `unknown/unknown` entries.
6. **Dependencies.** Dependabot updates `cargo`, `github-actions` and `pub` (the app and `nudo_api`), weekly, in one group per ecosystem. The `Dockerfile` has no ecosystem: its base image version is an `ARG`.

Points 2 to 4 of 0053 (trigger, tags, version) stay. The workflows in `.forgejo/` stay until the move and are deleted with it.

## Consequences

- Images are signed in the sense of provenance, not with a key: whoever pulls one can check which workflow and commit built it.
- The first tag must be checked once: the image is multi-arch and `gh attestation verify` passes. Not verified at the time of writing: that ARM runners and attestations are available for a public repository without a charge (on a private one they may not be).
- Cargo, Actions and pub updates arrive as weekly pull requests.
- The caches only fill from `main`, so the first run after a change of `Cargo.lock` is slow.
- The `ci` jobs of Forgejo and GitHub are two files to keep equal until the move.

## Alternatives considered

- **QEMU for arm64.** Rejected: the Rust build under emulation is many times slower than on a native runner.
- **Keyless cosign.** Rejected: the attestation gives the same proof of origin with one action and no extra tool for the user to learn, and `gh attestation verify` checks it.
- **Renovate.** Rejected: Dependabot is part of GitHub and covers the three ecosystems with no service to run.
