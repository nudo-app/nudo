# 0011. Directories without git become projects with nudo init

- Status: Accepted; the nesting rule is superseded by [0017](0017-nested-directory-projects.md); amended by [the TUI offers nudo init](2026-12-20-the-tui-offers-nudo-init-in-a-directory-without-a-project.md) and by [a list is a project without paths](2026-12-26-a-list-is-a-project-without-paths.md)
- Date: 2026-10-19

## Context

A git repo is a project by itself ([0010](0010-project-identity-from-repo-root-and-remote.md)). A plain directory has nothing that marks it as one.

## Decision

**Directories without git**: they only become a project after `nudo init`, so that projects are not created by accident. From a subdirectory it walks up to the nearest project, as git does with `.git`. Outside any project, `nudo add` fails and suggests `nudo init` or `--inbox`.

**They cannot be nested** (superseded by [0017](0017-nested-directory-projects.md) on 2026-11-01): `nudo init` fails if a parent directory is already a project. If there are projects *below*, it is allowed with a warning, and each one keeps its tasks. A git repo inside a directory project is still its own project.

Note (2026-11-09, moved from PLAN.md): the nesting paragraph is recovered from `docs/PLAN.md` before commit `6176429` and translated from Spanish.

## Consequences

Not recorded at the time.

## Alternatives considered

Not recorded at the time.
