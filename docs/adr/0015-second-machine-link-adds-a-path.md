# 0015. On another machine, nudo link adds a path

- Status: Accepted
- Date: 2026-11-01

## Context

Paths are per machine (`project_paths`, [0010](0010-project-identity-from-repo-root-and-remote.md)), so a project keyed by its path may have no path on the machine where it is used next. `nudo link` replaced the old path ([0014](0014-moved-projects-repaired-with-nudo-link.md)).

## Decision

**Another machine**: if the project has no path on this machine, `nudo link <project>` adds the current directory instead of moving; `nudo init` with a key that already exists fails with `project_exists` (409) and points to `link`, without attaching on its own. `POST /projects/{id}/paths` rejects a path belonging to another project with `path_taken`.

## Consequences

Not recorded at the time.

## Alternatives considered

- `nudo init` attaching to the existing project on its own: not done; it fails and points to `link`.
