# The saves of one notes edit leave one version

- Status: Accepted
- Date: 2026-12-25

## Context

Every change of a task's notes records the version it replaces, and 20 are kept per task ([0116](0116-notes-keep-their-previous-20-versions.md)). A client that saves the notes while they are typed saves one long edit many times, which would fill the history with its intermediate texts and push the older versions out.

## Decision

1. **The client says so.** `TaskPatch.continues_edit` (`#[serde(default)]`, left out when false) says that the save goes on with the edit that wrote the notes it replaces.
2. **The precondition is required.** `update_task` records no version if `continues_edit` is true and the patch carries `notes_md` and `if_notes_hash` ([0115](0115-an-edit-of-the-notes-can-require-that-they-did-not-change.md)): the hash proves that what is replaced is what the client read, not who wrote it; that the edit wrote it is the client's word. Without the hash the version is recorded, and with a stale one the patch is refused as before.
3. **The client sends it only after a save of the same edit changed the notes**, that is, one whose answered `notes_hash` differs from the `if_notes_hash` it sent. That save recorded the notes from before the edit; a save that changes nothing records none. After taking as base notes the edit did not write (e.g. after a `notes_changed` conflict), the client starts again without the field.
4. **API level 26** (`API_VERSION_CONTINUED_NOTES`). A server below it ignores the field and records a version on every save.

This amends 0116, whose other rules stand.

## Consequences

- An edit saved any number of times leaves one version: the notes from before it. Its intermediate texts cannot be recovered.
- The server trusts the client on where an edit starts and ends: a client that sends the field before its edit changed the notes, or over notes it did not write, loses them.
- A client that saves as the user types has to know whether the server is at level 26. No client sends the field yet.

## Alternatives considered

- **Grouping versions by time.** Discarded: it would lose versions written by the CLI and by agents, which can replace the notes several times in a short while.
