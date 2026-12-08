# 0023. Identify a repo by all its remotes

- Status: Accepted; amends [0010](0010-project-identity-from-repo-root-and-remote.md), amended by [0071](0071-a-project-follows-a-repo-whose-remote-changes.md) and [0095](0095-project-keys-use-the-forges-repo-path.md)
- Date: 2026-11-02

## Context

A repo's stable key was the normalized URL of the remote called `origin` ([0010](0010-project-identity-from-repo-root-and-remote.md)).

## Decision

**Remote names**: nobody has to rename a remote. A repo with an `origin` uses it alone; without one, every remote identifies it (`upstream` only if it is the only one, so a fork does not land in the original's project). The client sends them all and the server finds the project by any of them and remembers the rest in `project_keys`, so clones with different remote names share a project when they share a URL. A key that belongs to another project stays there: projects are never merged.

## Consequences

Not recorded at the time.

## Alternatives considered

- Discarded: the root commit, because forks and templates share it.
