# 0170. The English release notes are copied to CHANGELOG.md for the GitHub Release

- Status: Accepted; amends 0162. Amended by [2026-12-25-each-release-says-whether-the-server-needs-updating](2026-12-25-each-release-says-whether-the-server-needs-updating.md)
- Date: 2026-12-15

## Context

ADR 0162 keeps the release notes in the catalogs and rejects a CHANGELOG file. The GitHub Release of v0.3.0 then had no notes: only the install instructions and the downloads table. cargo-dist 0.34 puts the matching section of a root `CHANGELOG.md` under "Release Notes" at the top of the Release body, and uses the section heading as the release title.

## Decision

1. **The catalogs stay the source.** `RELEASES` and the `news-` messages are unchanged and still drive the TUI.
2. **`CHANGELOG.md` is an English copy.** One `## vX.Y.Z` section per row of `RELEASES`, newest first, each note as `**title**`, a blank line and the body. The heading keeps the `v` because dist uses it as the title of the Release.
3. **A test keeps it identical.** `the_changelog_has_the_english_notes_of_every_release` requires exactly the versions of `RELEASES` and, in each section, the English notes; on failure it prints the section to paste. dist does not fail when a section is missing, so the test is the only guard.
4. **A version without notes has no section.** It gets the usual Release body.
5. **`release.yml` and `dist-workspace.toml` are untouched.**

## Consequences

- The release PR also writes the section (`docs/release.md`).
- The published v0.3.0 had its notes added by hand; later versions get them from the section.
- `CHANGELOG.md` is also added to the download archives.

## Alternatives considered

- **A `gh release edit` job after the Release.** Another job and token to maintain, and the body is only right after a second step.
- **Generating `CHANGELOG.md` from the catalogs.** More machinery for three notes a version; the test already prints the text.
