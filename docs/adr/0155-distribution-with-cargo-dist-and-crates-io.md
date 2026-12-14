# 0155. nudo is distributed with cargo-dist on GitHub Releases and as crates on crates.io

- Status: Accepted (not implemented); amends [0154](0154-nudos-licence.md) §1 and §7 and [0152](0152-ci-and-the-image-are-built-on-github-actions.md) §1; §1 amended by [0158](0158-a-homebrew-tap.md)
- Date: 2026-12-14

## Context

Until now nudo is only distributed as the ghcr.io image (0152). `v0.1.0` is tagged with `publish = false` and has no GitHub Release. The CLI and the daemon are meant to be installed on a user's machine, without Docker. 0009 says `nudo` and `nudod` ship together, and `nudo` looks for `nudod` next to itself or on the `PATH`.

Two things block publishing. `Cargo.toml` has `publish = false`, and `nudo-core` and `nudod` are referenced only by `path`, which crates.io rejects. And 0154 §7 relies on `publish = false`: `[licenses.private] ignore = true` in `deny.toml` skips the workspace crates, so AGPL is not in `allow`. Once the crates are publishable, `cargo deny` checks them against `allow` and fails.

## Decision

1. **Two channels.** Binaries built by cargo-dist and attached to a GitHub Release on every `v*` tag, with a shell installer; and the crates on crates.io: `nudo-core`, `nudod` and the CLI, published as `nudo` (`cargo install nudo`). The `crates/nudo-cli` directory keeps its name. The crates stay compatible with `cargo binstall`, which reads the Release assets.
2. **Targets.** macOS arm64 and x86_64, Linux gnu x86_64 and arm64. Each is built on a native runner (macOS arm64 and x86_64, `ubuntu-24.04`, `ubuntu-24.04-arm`), with no cross-compilation, because `rusqlite` (`bundled`) and rustls with aws-lc-rs (via `ureq`, in the CLI) compile C. A release archive holds `nudo` and `nudod`.
3. **Publishable crates.** `publish = false` goes. Internal dependencies carry `version` besides `path`, pinned to an exact version (`=X.Y.Z`): `nudo-core` has no stable API, and `version = "0.1.0"` would let `nudod` 0.1.1 accept any `nudo-core` 0.1.x. The release PR bumps the version and the pins together.
4. **`cargo deny`.** `[licenses.private]` goes. The three crates are checked like any other, with `[[licenses.exceptions]]` granting `AGPL-3.0-or-later` to `nudo-core`, `nudod` and `nudo` only. `allow` stays permissive-only for third-party crates, so any other AGPL dependency is still caught. This replaces 0154 §7 and the `publish = false` part of 0154 §1.
5. **Versions.** `v0.1.0` stays as it is: the ghcr.io image only, no Release after the fact. The first version on crates.io and GitHub Releases is the next one cut, and the release PR of `docs/release.md` decides its number.
6. **First publication.** Crates are published in dependency order, `nudo-core`, `nudod`, `nudo` (`cargo publish --workspace` resolves it). The first time is done by the maintainer by hand, locally, with their account, from the merged release commit and before the tag is pushed: the release PR is merged, the maintainer runs `cargo publish --workspace --locked`, configures trusted publishing for the three crates, and then pushes the tag. From then on CI publishes with trusted publishing, with no stored token.
7. **Permissions.** An exception to 0152 §1: dist's generated `release.yml` has `contents: write`, which it needs to create the Release. Actions in it stay pinned by commit SHA, through dist's `[dist.github-action-commits]` table (dist 0.29 or later); `pull_request_target` stays forbidden. The other workflows keep `contents: read` by default.
8. **Coexistence.** `publish.yml` (the image) and dist's `release.yml` both trigger on `v*`, are independent, and neither fails the other. Only `release.yml` creates the Release.
9. **Version in a crates.io build.** `crates/nudo-core/build.rs` reads `git rev-parse`; a build from the crates.io source has no git, so its version has no `+sha`. Accepted.

## Consequences

- A user installs with the shell installer, `cargo binstall nudo` or `cargo install nudo`, without Docker.
- A release has two moving parts on one tag, the image and the Release, and the crates; the first one needs a manual step in the right order.
- A crates.io version cannot be replaced, only yanked: a bad publish costs a version number.
- `cargo deny` no longer skips the workspace: a new licence in a workspace dependency shows up there.
- The release workflow can write to the repository's contents, so its pinned actions are the surface to watch.
- Not built yet. `Cargo.toml` still has `publish = false` and path-only internal dependencies, `deny.toml` still has `[licenses.private]`, and there is no dist configuration or `release.yml`. What remains: the crate metadata, pins and `cargo deny` exceptions, the dist setup and its workflow, and the first release sequence.
- A Homebrew tap is ADR 0158; musl builds are for later. Windows is ADR 0156. The mobile app is outside this record.

## Alternatives considered

- **Keep the crates private.** Rejected: `cargo install nudo` is the most direct channel for the people who will use a terminal task list.
- **A `nudo-cli` package name.** Rejected: the user types `nudo`, and the package name is what `cargo install` takes.
- **Cross-compile Linux arm64 with `cross`.** Rejected: native ARM runners exist and the C dependencies make cross builds fragile.
- **A token in a secret for crates.io.** Rejected after the first publication: trusted publishing needs none.
