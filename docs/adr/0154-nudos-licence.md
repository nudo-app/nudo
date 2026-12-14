# 0154. nudo's licence: AGPL-3.0-or-later, MPL-2.0 for the app, a CLA and a trademark policy

- Status: Accepted, amended by [0155](0155-distribution-with-cargo-dist-and-crates-io.md) (§1 `publish = false` and §7)
- Date: 2026-12-13

## Context

nudo is about to be published. If a paid hosted service ever exists (the TUI and the CLI are not monetized; the mobile app and a hosted service maybe), the licence decides whether someone else can run a hosted service with this code without publishing their changes. Changing it later is hard. The licence has to be open source (OSI-approved), so ELv2, FSL and BSL are ruled out.

## Decision

1. **Rust code: AGPL-3.0-or-later** (`nudod`, `nudo-cli`, `nudo-core`), in `LICENSE`, downloaded verbatim from gnu.org. The AGPL's network clause makes a third-party hosted service publish its changes. `Cargo.toml` sets `license = "AGPL-3.0-or-later"` and `publish = false`, and the Docker image carries the `org.opencontainers.image.licenses` label and `/LICENSE`.
2. **`app/` and `app/packages/nudo_api`: MPL-2.0**, in `app/LICENSE`. It has file-level copyleft and no clash with the app stores or ML Kit.
3. **A CLA** for contributions, adapted from the Apache ICLA V2.2 (`CLA.md`): the Maintainer, Diego Ponce de León, may distribute contributions under any licence, so commercial licences can be sold or the licence changed later. It is signed through cla-assistant.io, not a GitHub Action, because that needs `pull_request_target`, forbidden by ADR 0152. The gist and the bot are set up at the cutover to GitHub.
4. **A trademark policy** (`TRADEMARKS.md`): the name and logo "nudo" may not be used for a hosted service or a fork; using the software is free under its licence.
5. **No per-file licence headers.** The licence is per directory.
6. **`LICENSE-APACHE-2.0` stays**: it is the licence of the tokyonight theme (`THEMES-LICENSES.md`), not nudo's.
7. **`cargo deny`**: the workspace crates are private (`publish = false`), so `[licenses.private] ignore = true` skips them. AGPL is not added to `allow`, which stays permissive-only for third-party crates.

## Consequences

- A dependency under a licence incompatible with the AGPL is still caught by the `allow` list.
- Contributors sign the CLA once before their first pull request is merged.
- Whoever modifies nudo and offers it as a service has to offer the source (AGPL section 13); nudo itself adds nothing for that.
