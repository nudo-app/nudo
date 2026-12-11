# 0115. An edit of the notes can require that they did not change

- Status: Accepted
- Date: 2026-12-11

## Context

`nudo edit --notes` replaces the notes. A client that reads them, changes them and writes them back overwrites whatever someone else wrote in between (another agent, the user in the TUI). Adding text has its own flags that need no read (`--append-notes`, `--prepend-notes`), but a rewrite needs the read, so it needs a way to notice that the notes moved.

## Decision

1. **A hash of the notes.** `nudo_core::model::notes_hash(&str)` is the 64-bit FNV-1a of the UTF-8 bytes in 16 lowercase hex digits. It is not a defence against anyone: it only tells that the notes are not the ones read. It is stable and has no dependency, so every client (CLI, TUI, Dart) can compute it. A task serializes it as `notes_hash` next to `notes_md`, like `short_id` and `blocked`; deserializing ignores it.
2. **A precondition.** `TaskPatch.if_notes_hash` (`#[serde(default)]`): `update_task` compares it to the hash of the stored notes right after reading the task, before anything else, so a patch that would change nothing is refused too. A mismatch is `Error::NotesChanged { task }`, code `notes_changed`, `409`, and nothing is written. Only the notes are compared, not `updated_at`: a stage, label or project change in between (agents do that all the time) is not a conflict, and comments do not touch `updated_at` anyway.
3. **API level 14** (`API_VERSION_NOTES_PRECONDITION`). `Client::edit_task` requires it when the patch carries the field: an old server would ignore it and overwrite the notes without checking.
4. **CLI.** `nudo edit --notes … --if-unchanged <NOTES_HASH>` (`requires = "notes"`). A conflict exits with 1 and tells to read `notes_md` and `notes_hash` again with `nudo show <id> --json`. The nudo skill says to rewrite notes this way.

## Consequences

- The check and the write are in the same call under the store's write lock, so there is no gap between them.
- The TUI and the notes history build on this; the Flutter app does not use it yet.
- A client that sends the hash of a different normalization of the notes (for example with `\r\n`) gets a conflict: the hash is of the stored text.

## Alternatives considered

- **`updated_at` as the version.** Discarded: any field changes it, so a stage change by an agent would cause false conflicts.
- **SHA-256.** Discarded: `sha2` only comes with the `store` feature, and the hash is not a security boundary.
