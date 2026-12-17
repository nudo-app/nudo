# ADRs below the bar are pruned

- Status: Accepted
- Date: 2026-12-17

## Context

[The decision of 2026-12-16](2026-12-16-adrs-are-named-by-date-and-written-only-for-lasting-decisions.md) raised the bar for new ADRs but kept all of 0001–0177, "even the cosmetic ones", because renaming or consolidating them would break hundreds of links (its last alternative). The old records stay in the way: many hold a UI tweak, a text, a colour or a minor behaviour, and more than 900 references to them across the code, ARCHITECTURE.md and the other ADRs have to be read or maintained.

Since then the repository checks that no tracked file cites an ADR that does not exist, and that the links into `docs/adr` resolve (`scripts/adr-check.sh`), so removing records no longer leaves silent dangling references.

## Decision

- **Eighty numbered ADRs are removed** because they do not meet the bar of the 2026-12-16 record: none changes the architecture, a data format or a schema, the API or the protocol, distribution or the licence, and none holds a discarded alternative someone could propose again, other than a UI one. The reasons of a UI tweak live in the commit and the pull request that made it. A discarded UI alternative alone is not enough to keep a record. The removed ones are 0036, 0037, 0042, 0043, 0044, 0046, 0047, 0052, 0055, 0058, 0060, 0061, 0065, 0070, 0073, 0074, 0075, 0076, 0077, 0078, 0079, 0080, 0083, 0084, 0085, 0086, 0089, 0090, 0091, 0093, 0096, 0097, 0098, 0102, 0105, 0106, 0107, 0108, 0109, 0110, 0111, 0113, 0118, 0119, 0120, 0121, 0122, 0125, 0127, 0128, 0129, 0130, 0131, 0133, 0134, 0135, 0138, 0139, 0140, 0142, 0143, 0145, 0147, 0148, 0149, 0150, 0151, 0157, 0159, 0163, 0164, 0165, 0168, 0169, 0171, 0172, 0173, 0174, 0175 and 0176.
- **The other 97 numbered records stay**, and so do the date-named ones. Five of them are kept at the edge of the bar by decision: 0024, 0045, 0056, 0092 and 0166.
- **They can be recovered.** `main` was at `723caad10ff3c40654f71e348fb3a847ef0eb7cb` before the pruning, so any removed record is read with `git show 723caad10ff3c40654f71e348fb3a847ef0eb7cb:docs/adr/<file name>`.
- **Exception to immutability.** A record that stays may have its `Status` line and its links edited for this change: a mention of a removed record is dropped from `Status`, and a link to one in the body becomes plain text, "NNNN (pruned)". Nothing else in a kept record changes. A reference that is not a link is left as it was.
- **Citations outside the records are removed.** Code comments, documentation, configuration and ARCHITECTURE.md no longer cite the removed records; the explanation they carried stays where it was and only the "see ADR" is dropped.
- **It amends the 2026-12-16 record at two places and answers a third.** Its "0001–0177 keep their names" point and its consequence that "the existing cosmetic ADRs stay as they are" no longer hold for the removed ones, and the last alternative it set aside (consolidating 0001–0177) is done here by removal, which the link check makes safe. The README lines that said the records are not consolidated or archived are rewritten.

## Consequences

- There are fewer records to read, and the numbered ones that remain are the decisions that satisfy the bar.
- A link to a removed record from outside the repository (a pull request, an issue, a note) will return 404. That risk was accepted.
- The skills outside this repository cite only 0112 and 0136, which stay.
- The index in [README.md](README.md) loses the rows of the removed records and stays frozen otherwise.
- A branch opened before this change that adds a citation of a removed record fails `scripts/adr-check.sh` until the citation is dropped.

## Alternatives considered

- **Keeping all of them.** It leaves the reading cost and the references to records that carry no lasting decision, which the 2026-12-16 record had already judged to be the problem.
- **Moving them to an archive folder.** It keeps the links valid but keeps the cost too, and git already holds the history.
- **Merging them into larger records.** It rewrites decisions made at a given date and amounts to inventing a history; removal with a recoverable commit is simpler and more honest.
