# A list is a project without paths

- Status: Accepted; amends [0011](0011-directory-projects-need-nudo-init.md), [0068](0068-client-chosen-task-id.md) and [sharing a project invites the user](2026-12-25-sharing-a-project-invites-the-user.md)
- Date: 2026-12-26

## Context

A list that belongs to no directory, such as the shopping one, has to be creatable from a client that has no directory at all, like the app. Until now a project came from a git repo or from `nudo init` in a directory, apart from the inbox.

A `dir` project without paths is already a state the server can be in: a member who inherits a project without keys gets it under `project:<id>` ([sharing](2026-12-25-sharing-a-project-invites-the-user.md), point 5). Everything that works on a project through its id works on it, and older clients know the kind.

## Decision

1. **A list is a `dir` project without paths**, whose key is `project:<id>`. There is no new kind and no migration.
2. **`POST /projects`** takes `{id, name}`, both required, and creates one owned by the user. The client chooses the id, a UUIDv7, and the answers follow [0068](0068-client-chosen-task-id.md):
   - a new id: 201 and one `project_updated`;
   - an id of a project the user reaches: 200 with the project as it is, without validating the name and without an event;
   - an id of a project the user does not reach, or that a deleted project had: 404, the same answer for both, so that it says nothing of the project;
   - a new id that is not v7: 400 `invalid` with reason `invalid_id`.
3. **The name is refused, not cut**, when it is too long, as when renaming. Names can be repeated, as in any project.
4. **A project id is never used again**, unlike a purged task's in [0068](0068-client-chosen-task-id.md). The server takes it for granted: an open stream keeps the projects its user reaches and the ones they don't by id, what is queued for it is checked when it is sent, and a version of notes stays with the project it was written in. A project that came back, maybe for another user, would be given what was of the old one. The server knows a used id from what it keeps of a deleted project, its rows in the event log and the versions of notes with its `project_id`, which needs no migration.
5. **An open stream forgets a project after its `project_deleted`**, so that it does not depend on how long the log is kept. A stream that is not read has not got that far and can hold events for longer than the log: when a live event is of a project that was not in its set and the store says the user reaches it, the event has to be still in the log, or the stream reloads. While it is there, the id cannot have been given to another project.
6. **An invitation does not show the `project:` keys.** They lead no repo anywhere, so there is nothing to agree to; accepting with no keys makes the user a member.

The API level is 27.

## Consequences

- A project can be born without `nudo init` and without a path. `nudo link` can give a directory to a list in a repo without a remote: it is neither blocked nor announced.
- An older client sees a list as any other `dir` project.
- Repeating the creation of a list that has been deleted since ends in an error; a client that means to create it again picks a new id.
- The server does not keep deleted ids for good: once the log is pruned, an id with no versions of notes is as unknown as a new one. By then a stream that was read has forgotten it, one that was not reloads instead of delivering what it held (point 5), a cursor from before has to reload, and nothing else kept refers to it. A project of a removed user, deleted by the purge without an event, was only reached by that user; another stream can at most have noted that its user does not reach it, which hides events and shows none.
- The CLI and the TUI do not create lists, and the app does not do it yet.

## Alternatives considered

- **A `list` kind**: the `projects` table would have to be rebuilt, since its kinds are a constraint, and doing it as before would now delete the members of every project through the cascade. Older clients would not know the kind.
- **An id chosen by the server**: repeating a request whose answer was lost would create a second list.
- **Unique names**: no other project has them, and the ids tell two of them apart.
