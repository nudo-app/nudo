# Each release says whether the server needs updating

- Status: Accepted; amends 0170
- Date: 2026-12-25

## Context

`nudo` and `nudod` are always released together with the same version, so people who self-host the server understand that they must update it on every release, even when nothing changed in it. The TUI only warns when the API level differs (ADR 0051), and the release notes said nothing about the server.

## Decision

1. **Every section of `CHANGELOG.md` ends with a line about the server**, compared with the previous release: no changes (no need to update it), update recommended (it changed at the same API level) or update needed (the API level went up).
2. **Every version has a row in `RELEASES`, and a section**, even with no notes. This replaces point 4 of 0170.
3. **The row's `server` field is required.** It does not compile without it, so whoever prepares the release has to choose (`docs/release.md`).
4. **The section is no longer only a copy of the notes** (point 2 of 0170): the server line comes from the row, is written in English and is not in the catalogs or the TUI.

## Consequences

- Who skips several releases reads the line of each of them.
- The tests require the line in every section and a row for the workspace version. Which of the three cases is right is for the author of the release to judge.
- Releases already published are not edited.

## Alternatives considered

- **Separate versions for `nudo` and `nudod`.** People would have to look up which ones work together, and releasing gets more complex.
- **Not publishing the image when the server did not change.** Whoever pins `NUDO_TAG` to that version would not find it.
- **A `SERVER_CHANGED_IN` constant, for `nudo upgrade` to say whether to update a remote server.** Its final message is printed by the old binary, which would only know about its own version; and the versions dialog already says that the two work together at the same API level.
- **A CI check.** It could not tell a change of `nudo-core` that only the CLI uses from one that reaches the server.
