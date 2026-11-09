# 0017. Directory projects can be nested

- Status: Accepted; supersedes the nesting rule of [0011](0011-directory-projects-need-nudo-init.md)
- Date: 2026-11-01

## Context

Before this decision, `nudo init` failed if a parent directory was already a project ([0011](0011-directory-projects-need-nudo-init.md)). Forbidding it protected nothing: a git repo inside a directory project was already its own project, and running `init` in the parent after the child was already allowed.

## Decision

**Directories can be nested in one another**, but a git repo does not allow directory projects inside it, because a repo's project is the whole repo: the nearest project wins and `nudo init` warns if there are projects above or below, but there is no hierarchy and each one keeps its tasks.

## Consequences

- Since paths are per machine, on a machine without the child's `init` its directories still fall into the parent.
- If a directory with a project inside becomes a repo, the repo takes over its subdirectories and the child's tasks only show in the global views: nudo does not prevent `git init`, and this already happened before this change.

## Alternatives considered

- Keeping the ban on nesting from [0011](0011-directory-projects-need-nudo-init.md) (see Context).
