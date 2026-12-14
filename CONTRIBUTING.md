# Contributing to nudo

Thanks for helping. For anything that is not a small fix, open an issue first so we can agree on the approach before you write code.

## Where things are written down

- Environment, build and the checks to run: [docs/development.md](docs/development.md).
- Conventions: [AGENTS.md](AGENTS.md). Architecture, code map and budgets: [ARCHITECTURE.md](ARCHITECTURE.md).
- Decisions: [docs/adr/README.md](docs/adr/README.md). Changing an architecture decision starts with a new ADR.

## Pull requests

- One pull request per change.
- The title is in English and imperative, and says only what the change does. It becomes the squash commit, "Title (#N)".
- The body has three sections: `## Summary`, `## Decisions` and `## Testing` (the [pull request template](.github/pull_request_template.md) has them).
- The title and body carry no agent attribution (session links, AI co-author trailers): they land in the history on `main`, and the `pr-text` job rejects them. Editing the pull request is enough for it to run again.
- The CI jobs `check` and `deny` must be green, with line coverage of at least 90 %.

## Licence and CLA

nudo's Rust code is under the AGPL-3.0-or-later and `app/` under the MPL-2.0 (see the README). Before your first pull request is merged you sign the [CLA](CLA.md), once, with the bot that comments on that pull request, or ahead of time at [cla-assistant.io/nudo-app/nudo](https://cla-assistant.io/nudo-app/nudo). It lets the Maintainer distribute your contribution under the project's licence or any other, including a commercial one.

## Texts the user sees

Every new CLI or TUI message goes in all the catalogs of [crates/nudo-cli/i18n/](crates/nudo-cli/i18n/), following [its glossary](crates/nudo-cli/i18n/GLOSSARY.md). Two tests check it: `every_language_matches_the_english_ids_and_variables` and `every_language_fits_the_cells_its_english_comment_gives`.
