# 0065. `nudo comment rm` checks every reference before deleting any

- Status: Accepted
- Date: 2026-11-27

## Context

[0031](0031-look-up-one-comment.md) made `nudo comment rm` look up each reference and keep each comment once, but it still deleted the comments named before one that could not be looked up, and then failed. `nudo remote rm` already resolves every reference first (#784, without an ADR), so a typo changes nothing.

## Decision

`nudo comment rm` looks up every reference before it deletes anything. A reference that is not found or is ambiguous stops the command with nothing deleted. Only a server failure while deleting leaves some comments deleted: the error then carries `deleted`, and a person sees those comments listed, as before.

It amends the last consequence of 0031.

## Consequences

- A typo among the references deletes nothing, as in `done`, `undo`, `rm` and `remote rm`.
- Exit code 3 (partial failure) of `comment rm` only follows a server failure midway.
- The server still deletes one comment per request; deleting several in one transaction is out of scope.

## Alternatives considered

- **Keep the half-done deletion.** A retry after fixing the typo has to work out which comments are already gone.
