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
   - an id of a project the user does not reach: 404;
   - a new id that is not v7: 400 `invalid` with reason `invalid_id`;
   - the id of a deleted project: it is created again.
3. **The name is refused, not cut**, when it is too long, as when renaming. Names can be repeated, as in any project.
4. **An invitation does not show the `project:` keys.** They lead no repo anywhere, so there is nothing to agree to; accepting with no keys makes the user a member.

The API level is 27.

## Consequences

- A project can be born without `nudo init` and without a path. `nudo link` can give a directory to a list in a repo without a remote: it is neither blocked nor announced.
- An older client sees a list as any other `dir` project.
- The CLI and the TUI do not create lists, and the app does not do it yet.

## Alternatives considered

- **A `list` kind**: the `projects` table would have to be rebuilt, since its kinds are a constraint, and doing it as before would now delete the members of every project through the cascade. Older clients would not know the kind.
- **An id chosen by the server**: repeating a request whose answer was lost would create a second list.
- **Unique names**: no other project has them, and the ids tell two of them apart.
