# 0010. Project identity from the repo root and its remote

- Status: Accepted, amended by [0023](0023-identify-a-repo-by-all-its-remotes.md) and [0095](0095-project-keys-use-the-forges-repo-path.md)
- Date: 2026-10-19

## Context

What a task is tied to. You want a task list tied to any directory or repo (to the repo root, never to a subdirectory).

## Decision

- Inside a repo: `git rev-parse --show-toplevel`. In a worktree, it resolves to the main repo with `--git-common-dir`.
- **Stable key**: the normalized URL of the `origin` remote (`git@forgejo:xleon/foo.git` → `forgejo/xleon/foo`). That way the same repo cloned to another path or machine is the same project. A repo without a remote or a plain directory uses the absolute path. ([0023](0023-identify-a-repo-by-all-its-remotes.md) changes which remotes count.)
- `project_paths` table with aliases: if you move the repo, the new path is associated with the existing project.
- **Inbox** tray for tasks without a project, for example those created from the phone.

## Consequences

Not recorded at the time. Later records build on this one: directories without git ([0011](0011-directory-projects-need-nudo-init.md)), moved projects ([0014](0014-moved-projects-repaired-with-nudo-link.md)), another machine ([0015](0015-second-machine-link-adds-a-path.md)) and remote names ([0023](0023-identify-a-repo-by-all-its-remotes.md)).

## Alternatives considered

Not recorded at the time.
