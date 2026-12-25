# 0116. Notes keep their previous 20 versions

- Status: Accepted; amended by [2026-12-25-the-saves-of-one-notes-edit-leave-one-version](2026-12-25-the-saves-of-one-notes-edit-leave-one-version.md)
- Date: 2026-12-11

## Context

Replacing a task's notes is final: an agent or the TUI that overwrites them by mistake leaves nothing to go back to. Adding text (ADR 0115 and `--append-notes`) and the precondition make the overwrite rarer, but not impossible.

## Decision

1. **A table.** Migration `V19__task_notes_history.sql`: `task_notes_versions(task_id, seq, notes_md, replaced_at, replaced_by)`, keyed by `(task_id, seq)`, outside the FTS, and deleted with its task (`ON DELETE CASCADE`, so the purge and the deletion of a project need no code).
2. **One place writes it.** `store/notes.rs::record_replaced_notes`, called by `update_task` in the transaction that writes new notes, so every change records its version: replacing, adding (`notes_append`, `notes_prepend`) and restoring, from any client. A patch that leaves the notes as they are records nothing, and empty notes are not stored. `seq` goes up from the highest the task had, so a pruned number is never reused and names its version for good.
3. **Retention.** The previous 20 versions per task (`NOTES_VERSIONS_KEPT`), with no age limit; the oldest are deleted when a new one is recorded.
4. **The author** is resolved in the client, like a comment's (ADR 0040): `TaskPatch.author` (`#[serde(default)]`), trimmed and validated like a comment's author (`clean_author`, shared). The CLI sends it only when the patch touches the notes (`--author`, `NUDO_AUTHOR`, the `author` config key, the system user's name). A server that does not know it ignores it.
5. **API level 15** (`API_VERSION_NOTES_HISTORY`): `GET /tasks/{task}/notes/history` returns `NotesVersion { seq, notes_md, replaced_at, replaced_by }`, newest first; `Client::notes_history` requires the level.
6. **CLI.** `nudo notes history <id> [<n>]` lists the versions or prints one (`v3` or `3`); `nudo notes restore <id> <n>` reads the task and the history and sends a patch with the version as `notes_md` and the hash of the notes it read as `if_notes_hash` (ADR 0115). The notes it replaces are recorded as a version, so a restore can be undone, and a change made in between is a `notes_changed` conflict, not an overwrite.
7. **Backups and export.** Backups copy every table, so they include the history. The export saves the current state through the API and does not.

## Consequences

- Up to 20 copies of the notes per task in the database; notes have a size limit, so it is bounded.
- The TUI can read the history and send its author later; nothing in it is needed now.
- A soft-deleted task keeps its history; a purged one loses it.
- The Flutter app and the history of titles and comments are out of scope.

## Alternatives considered

- **Restore on the server** (`POST /tasks/{task}/notes/restore`). Discarded: a restore through a patch with the precondition needs no new write path and shares the rules of every other change.
- **A limit by age.** Discarded: the number of versions already bounds the size, and a task untouched for months is where a mistake is found late.
