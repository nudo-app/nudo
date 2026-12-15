# 0169. The TUI shows the semver without the build

- Status: Accepted; amends 0163
- Date: 2026-12-15

## Context

The versions dialog showed `nudo v0.3.0` and `nudod v0.3.0+25f0eb46`. The `+commit` is added by `nudo-core`'s `build.rs` when it knows the commit (`NUDO_COMMIT` or `git rev-parse`), so it depends on how each binary was built, not on the binary: what is installed from crates.io (also with the dialog's update button) has no `.git` and comes out without it, while the self-hosted `nudod` is built with `NUDO_COMMIT` and comes out with it. Side by side they looked like builds of different kinds. ADR 0161 (point 5) and 0162 (point 3) already compare versions by their semver only.

## Decision

1. **The whole TUI shows `X.Y.Z[-pre]`.** The versions dialog, for `nudo` and `nudod`, and the sidebar under the logo. This amends point 3 of ADR 0163, which said the dialog shows the version `/health` reports as it is.
2. **The own version is `nudo_core::SEMVER`** (`CARGO_PKG_VERSION`; the workspace pins one version for the three crates). The server's version comes from `/health` as a string and goes through `latest_release::shown`, the helper `nudo upgrade` already used for the same purpose; it keeps a pre-release, and a string that is not a version is shown as it came.
3. **Comparisons are unchanged.** They already compare the raw strings with `latest_release::clean`; two builds with the same semver and another commit look the same and are not a mismatch.
4. **The commit stays where it helps to debug a deployment:** `nudo --version`, `nudod --version`, `/health` and the HTTP headers.

## Discarded

Showing the commit only in builds that do not match a `vX.Y.Z` tag. It is more exact, but it forces changes to `build.rs`, `publish.yml` and the server deployment.
