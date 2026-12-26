# Sharing a project invites the user

- Status: Accepted; amended by [a list is a project without paths](2026-12-26-a-list-is-a-project-without-paths.md)
- Date: 2026-12-25

## Context

[Users join an instance by invitation](2026-12-20-users-join-an-instance-by-invitation.md) made sharing take effect at once: the owner added a user, who was a member from then on. But a project is more than something to read. Its key and its aliases decide where the tasks of a repo go, so a membership also changes what the user's own commands do. That is theirs to agree to, not the owner's to decide.

The same step refused a user who reached another project with the key (`key_taken`), which told the owner what that user works on.

## Decision

1. **Sharing creates an invitation.** `POST /projects/{id}/members` answers a member with `pending`. The user reaches nothing of the project, by any route or event, until they accept. `project_invitations` is a table of its own, so `accessible_sql` needs no exception: whoever is in `project_members` has access and nobody else.
2. **Only the invited user sees and answers it**: `GET /invitations`, `POST /invitations/{project}/accept` and `DELETE /invitations/{project}`. The owner takes one back by removing the member. The other members do not see who is invited.
3. **The answer to the owner does not depend on what the user has.** A key clash is `key_taken` for the invited user when they accept, and the invitation stays.
4. **A member agrees to keys, one by one.** The invitation shows every key of the project, aliases included, and accepting names the ones that were shown. `project_member_keys` keeps them, and only by those does a repo of that member lead to a project they do not own. A key that the owner adds later leads nowhere for the member until they use it from a path that is already linked to the project. A client that has only the current key of a project asks the server instead of matching it.
5. **A project that passes to a member keeps only the keys they agreed to**, when its owner is removed. With none left its key is `project:<id>`, and its paths lead to it.
6. **Whoever was a member stays one**, with the keys the project had when the server was upgraded.

The API level is 25.

## Consequences

- An older client can still share, and says "shared" when it has invited. An older client of the invited user cannot accept, so they need to upgrade.
- When the owner changes the key of a project, a member's linked clone follows, and learns the new key the next time it is resolved. A new clone on another machine needs that to have happened, or `nudo link`, which attaches a member's clone by its path. If neither did, the new clone gets a project of the member's own, and from then on that key is that project's.
- The TUI does not show invitations: they are in `nudo project invitations` and on the Home of the app.

## Alternatives considered

- **A `pending` column in `project_members`**: every query on members would have to remember to leave those rows out, and one that forgot would give access.
- **Asking again whenever the project gets a key**: more questions for something that the linked path already answers.
- **Matching members' repos only by linked paths, never by key**: a second clone or another machine would no longer find the shared project by itself, which is what the key is for.
