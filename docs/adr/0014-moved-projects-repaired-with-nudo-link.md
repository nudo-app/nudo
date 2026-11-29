# 0014. Moved projects are repaired with nudo link

- Status: Accepted, amended by [0071](0071-a-project-follows-a-repo-whose-remote-changes.md)
- Date: 2026-10-31

## Context

A directory or a repo without a remote is identified only by its path ([0010](0010-project-identity-from-repo-root-and-remote.md)), so moving it disconnects it.

## Decision

**Moved projects** are repaired by hand with `nudo link <project>`, which replaces the old path. The client detects dead paths, because the server cannot see the disk, and suggests `link` if the directory name matches, before `nudo init` or a repo without a remote creates a duplicate. A dead path is only a hint (it may be an unmounted disk): nothing changes on its own.

## Consequences

Not recorded at the time.

## Alternatives considered

Discarded:

- a `.nudo` marker file (it litters every project and copying the folder would duplicate the identity);
- inodes (they do not survive syncing between machines);
- watching the file system (it does not see what moved while nudo was stopped).
