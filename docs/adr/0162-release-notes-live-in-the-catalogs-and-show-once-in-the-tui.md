# 0162. Release notes live in the catalogs and show once in the TUI

- Status: Accepted; amended by 0170
- Date: 2026-12-14

## Context

After an update nothing tells a user what changed. The git history and the PRs are written for developers; a user wants a few lines about what they will notice. nudo also has no CHANGELOG: the text a user reads is in the catalogs of `crates/nudo-cli/i18n/`.

## Decision

1. **The notes are catalog messages.** Each change is two messages in every catalog, `news-<x>-<y>-<z>-<n>-title` and `-body`, for version `x.y.z` and note `n`. A table in `tui/shared/news.rs` (`RELEASES`, newest first) names the keys with literal `fl!` calls, as `fl!` requires. A version with nothing a user notices has no row.
2. **They are mandatory in every language, and a test guards it.** The release PR writes them in all the catalogs. A test walks the table and fails when a key is missing from any catalog, and when a `news-` key of the catalogs is in no row.
3. **Only the semver counts.** `nudo_core::VERSION` carries `+commit`; the comparison, and what `last_news_seen` in `tui.json` stores, are `X.Y.Z`.
4. **When it opens.** At the start of the TUI, if `last_news_seen` is lower than the running version, the popup opens with the notes of every version in between that has some, newest first, each under its number. With `last_news_seen` empty (a first run) nothing opens and the version is stored. The version is stored when the popup is closed with `esc` or `enter`, not before: quitting with it open shows it again.
5. **Not for builds of unknown origin.** The popup does not open by itself when `install_channel::detect()` (ADR 0161) says `Unknown`, a development build or an archive downloaded by hand, and nothing is stored. `w` opens the latest notes whatever the channel, and remembers nothing.
6. **Never in the CLI, nor with `--json`.** The notes are a TUI popup.

## Consequences

- A release adds text in every language, written by whoever releases it (`docs/release.md`).
- The table is empty until the first release with notes, and the key `w` says so.
- Skipped versions are read in one scroll instead of one popup each.

## Alternatives considered

- **Generate the notes from git or from PRs.** They describe the code, not what a user notices, and have no translations.
- **A CHANGELOG file shown as it is.** Not translatable, and too long for a popup.
- **Notes in English only, translated later.** A missing translation would show English inside a Spanish popup; the test makes it a failure of the release PR instead.
