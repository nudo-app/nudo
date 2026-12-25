# A comment is edited only by its author

- Status: Accepted
- Date: 2026-12-25

## Context

[Users join an instance by invitation](2026-12-20-users-join-an-instance-by-invitation.md) let every editor write the comments of a project, those of others included. An edited comment keeps its author, so a member could put words in the mouth of another.

## Decision

1. **Only the user who wrote a comment edits it**, not even the owner of the project. Whoever may not gets 403 `forbidden`; whoever does not reach the project still gets 404.
2. **The author is the account (`created_by`), not the signature (`author`)**, which is free text. So everyone can edit what their agents wrote.
3. **The author and the owner of the project delete it.** The owner needs it to moderate, and a comment that is gone says nothing in anyone's name.
4. **The owner edits a comment with no account**, as nobody else could.
5. **Any member answers or withdraws a question**: neither changes what someone wrote.

## Consequences

- This narrows point 4 of that decision: an editor adds comments, and changes only their own.
- The comments of a removed user can be deleted, not edited.
