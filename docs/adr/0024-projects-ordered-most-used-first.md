# 0024. Projects ordered most used first

- Status: Accepted
- Date: 2026-11-03

## Context

The sidebar and `nudo projects` list the projects.

## Decision

Project order, the server's, shared by the sidebar and `nudo projects`: most used first. Inbox first; then projects with open tasks by last activity (the newest `updated_at` among their non-deleted tasks: created, edited, completed, moved…); then projects without open tasks by their newest completion, empty ones last; ties by name.

## Consequences

Not recorded at the time.

## Alternatives considered

Not recorded at the time.
