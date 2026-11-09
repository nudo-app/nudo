# 0021. Languages: Fluent in the terminal, slang in Flutter, none in nudod

- Status: Accepted
- Date: 2026-11-02

## Context

The CLI and the TUI show text to people, and the Flutter apps will too ([0020](0020-flutter-for-desktop-and-mobile.md)).

## Decision

The CLI and the TUI translate with `i18n-embed` (Fluent) and a catalog embedded in `nudo` (`crates/nudo-cli/i18n/<lang>/nudo.ftl`), with English as the fallback. The Flutter apps will use slang with their own catalog. `nudod` and the database know nothing about languages, like they know nothing about "today": the only thing shared with the clients is the stable `code` of `ErrorBody`. `--json` is never translated.

## Consequences

Not recorded at the time.

## Alternatives considered

Not recorded at the time.
