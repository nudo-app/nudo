# The app deletes projects too

- Status: Accepted; amends [0016](0016-project-delete-is-permanent-and-tui-only.md)
- Date: 2026-12-26

## Context

0016 allows deleting a project only from the TUI sidebar, so that an agent cannot delete an entire project. A person who works from the phone can manage projects there, and the app is driven by a person, not by an agent's command line.

## Decision

The app deletes a project too, from the menu of the project's page, offered to the owner and never for the inbox. It always asks first, also for a project without tasks, saying how many open and completed tasks go with it; if they cannot be counted, it does not delete.

There is still no CLI command that deletes a project.

## Consequences

The rest of 0016 stands: the delete is permanent and is recovered only from a backup. The app asks where the TUI deletes an empty project directly, because an extra tap on a phone is easy and there is no undo.

## Alternatives considered

- Keeping deletion in the TUI only: whoever uses the app would need a terminal to remove a project, and the reason of 0016 does not apply to the app.
