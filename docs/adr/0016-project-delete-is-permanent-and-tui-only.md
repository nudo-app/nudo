# 0016. Deleting a project is permanent and only in the TUI

- Status: Accepted; amended by [2026-12-26-the-app-renames-and-deletes-projects](2026-12-26-the-app-renames-and-deletes-projects.md)
- Date: 2026-11-01

## Context

Tasks are soft-deleted ([0001](0001-central-server-with-offline-outbox.md)). A project has a unique `key`, and an agent should not be able to delete an entire project.

## Decision

**Deleting a project**: only from the TUI sidebar, with no CLI command, so that an agent cannot delete an entire project. It is a **permanent** delete, the exception to soft delete: it removes the rows from `tasks` (including those already deleted), `project_paths` and `projects`, and after that it can only be recovered from a backup. The TUI asks first if there are tasks, using the server's count because it only has some of the completed ones loaded; with no tasks it deletes directly. The Inbox cannot be deleted.

## Consequences

A git repo becomes a project again, empty, the next time it is resolved, and a directory needs another `nudo init`: this is expected and not prevented.

## Alternatives considered

- A soft delete: the project would keep its unique `key`, so a repo opened again would resolve to the hidden project and its old tasks.
