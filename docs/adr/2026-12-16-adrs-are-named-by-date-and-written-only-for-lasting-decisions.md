# ADRs are named by date and written only for lasting decisions

- Status: Amended by [2026-12-17-adrs-below-the-bar-are-pruned](2026-12-17-adrs-below-the-bar-are-pruned.md)
- Date: 2026-12-16

## Context

There are 177 ADRs (about 88,500 words). Many record small UI decisions, such as a button colour. About 110 amend another one and form chains, so reading the current state of a topic means reading several documents.

Every ADR takes the next number and adds a row to the index in [README.md](README.md), and an amendment also edits the `Status` line of the amended record. Pull requests that merge in parallel (the issue factory, the GitHub merge queue) take the same number and clash on the file name and on the index. PR #119 had to be renumbered to 0177 for this reason.

The pressure to write ADRs comes from [AGENTS.md](../../AGENTS.md) ("a change to an architecture decision starts with a new ADR") and from the change-an-architecture-decision golden path (UC6) in [ARCHITECTURE.md](../../ARCHITECTURE.md#golden-paths).

## Decision

- **Higher bar.** An ADR is written only if the architecture (layers, processes, sync, who writes), a data format or a schema, the API or the protocol, distribution or the licence changes, or if there is a discarded alternative someone could propose again. UI tweaks, texts, colours and minor behaviours carry their rationale in the commit or the PR.
- **New ADRs are named by date**: `YYYY-MM-DD-kebab-title.md`, without a number, with the date of the decision. Two ADRs of the same day sort by their title. They are cited by file name without `.md`, as in "ADR 2026-12-16-adrs-are-named-by-date-and-written-only-for-lasting-decisions".
- **0001–0177 keep their names**, so no link to them breaks. They are not renamed, consolidated or archived, even the cosmetic ones.
- **The index in [README.md](README.md) is frozen** as the history of 0001–0177. What is current is the `Status` line of each file; new records are found with `ls docs/adr` (dates sort after numbers). A new record does not add a row to the index.
- **[ARCHITECTURE.md](../../ARCHITECTURE.md) holds the current state.** When an ADR amends or supersedes another, updating ARCHITECTURE.md is mandatory, so the current state is read there and not in a chain of records.

## Consequences

- Two pull requests no longer clash on a number or on an index row. Two that amend the same ADR still clash on its `Status` line, which is rare and solved by hand.
- Fewer, larger ADRs; their "Alternatives considered" section keeps stopping agents from proposing again what was already discarded.
- The existing cosmetic ADRs stay as they are; the rule applies from now on.
- An open pull request that already brings 0178 is renamed to the new format before it merges.
- A CI check of these rules is a separate change.

## Alternatives considered

- Numbering in the merge queue or after merging: CI cannot write to the queued branch nor to `main`, which is protected.
- A generated index: if versioned, it clashes all the same.
- The pull request number as the identifier: it overlaps 0001–0177 and the commit is written before the pull request exists.
- A slug without a date: loses the order.
- Renaming or consolidating 0001–0177: hundreds of links in ARCHITECTURE.md, in the records themselves and in the code would break.
