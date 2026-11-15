# 0040. A comment carries the name of whoever writes it

- Status: Accepted; amends [0030](0030-task-comments.md)
- Date: 2026-11-15

## Context

Comments ([0030](0030-task-comments.md)) have no author: point 7 left it for the multi-user migration of [0012](0012-multi-user-within-an-instance.md). Meanwhile a person who writes a comment by hand in the TUI should show up as themselves, and an agent that posts one should say who it is, for example its model and its role in the task. Multi-user is not planned yet, but when it comes a comment will need an account as well as a name. Issue #555, nudo task 8ce13a, groomed by a council of agents on 2026-11-15.

## Decision

1. **A comment has an `author`: free text, as shown.** `Comment.author` is a string, `""` when there is none, with `#[serde(default)]`: a comment from an older server reads with an empty author, and so do the comments written before this record. `AddComment` takes `author` the same way.
2. **The store trims it and validates it** with the rule of a line (no control characters, `control_character` with the field `TextField::Author`) and with `MAX_AUTHOR_CHARS` (100), `invalid` above it. Empty is allowed. The role of an agent goes inside the text (`DeepSeek 4.1 Flash · reviewer`); there is no field for it.
3. **The author is resolved on the client and never on the server**, as project identity is ([0010](0010-project-identity-from-repo-root-and-remote.md)): the server stores what it receives. In `nudo-cli/src/author.rs`, the first that is not blank of:
   1. `--author <TEXT>` on `nudo comment add`;
   2. `NUDO_AUTHOR`;
   3. the `author` key of the config file (`nudo config set author Diego`), a client key like `lang`;
   4. the system user's full name: the part before the first comma of the GECOS field that `getpwuid` gives (through the `nix` crate, with no `unsafe` and no process spawned), unless it is empty or equal to the login name, so that `xleon` is never the author. Outside Unix there is none;
   5. empty.
4. **The TUI uses the same resolver** once, when it starts, and sends the result with each comment it adds.
5. **Display.** `nudo comment ls` and `nudo show` print `<id>  <author> · <date>`, and the TUI `<author> · <date>`, cut with an ellipsis if it does not fit; a comment with no author shows the date alone.
6. **Migration `V6__comment_author.sql`:** `ALTER TABLE comments ADD COLUMN author TEXT NOT NULL DEFAULT ''`.
7. **Multi-user will add `created_by` next to `author`**, not instead of it: `author` is what is shown and `created_by` is the account. So `author` is not an identity and nothing may trust it.

## Consequences

- Every comment on the wire and in `--json` has an `author`; older clients ignore it.
- An agent that sets neither `--author` nor `NUDO_AUTHOR` signs as the user of the machine it runs on, which is right for a person and a guess for an agent: the skill tells agents to name themselves.
- `nix` becomes a direct dependency of `nudo-cli` on Unix only (already in `Cargo.lock`).
- Editing the author of a comment, filtering by author, users, sessions and permissions are out of scope.

## Alternatives considered

- **Resolving the author on the server** from the connection or the token. There are no users yet, and the server does not see the client's machine ([0010](0010-project-identity-from-repo-root-and-remote.md)).
- **Reading `$USER` or `git config user.name`.** The login name is not what a person signs with, and spawning `git` for a name is slow and fails outside a repo; the GECOS field is what the system keeps for it.
- **A separate field for an agent's role.** More wire and more UI for what a line of text already says.
