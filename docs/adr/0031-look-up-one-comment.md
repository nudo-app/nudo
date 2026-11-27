# 0031. One comment can be looked up by a fragment of its ID

- Status: Accepted, amended by [0065](0065-comment-rm-checks-every-reference-first.md)
- Date: 2026-11-13

## Context

[0030](0030-task-comments.md) gave comments two routes, `POST /tasks/{task}/comments` and `DELETE /comments/{comment}`, and no way to read a comment apart from its task. `nudo comment rm` takes several references and deletes each one in turn. Without a way to tell which comment a reference names, it could only drop duplicates by the text typed, so `nudo comment rm ab AB`, or a full ID followed by its short ID, deleted the comment and then failed with `not_found` on the second reference.

## Decision

`GET /comments/{comment}` answers `200` with the `Comment` that the full ID or fragment names, on a live task, with the same errors as the delete (`not_found`, `ambiguous`, `invalid`). It amends decision 2 of [0030](0030-task-comments.md): comments still have no route to list them.

`nudo comment rm` looks up every reference first, up to the first one that fails, keeps each comment once, and then deletes them by their full IDs.

## Consequences

- A comment named twice, in another case or once by each ID, is deleted once.
- `nudo comment rm` makes one more request per reference.
- A reference that can't be looked up stops the command. At first the comments named before it were deleted; [0065](0065-comment-rm-checks-every-reference-first.md) checks every reference before deleting any.

## Alternatives considered

- **`DELETE /comments/{comment}` answering with the deleted comment.** The client would learn the ID only after deleting, too late for a reference to the same comment that comes next: by then it is gone and answers `not_found`.
- **Comparing the references as text** (case, a short ID at the end of a full one). It cannot tell that a prefix and a suffix name the same comment.
