# 0104. A link can have a name that the detail shows instead of its short reference

- Status: Accepted; amends [0046](0046-the-detail-shows-remote-links-as-short-references.md) and [0094](0094-remote-links-known-forges-any-url-shared-by-tasks.md)
- Date: 2026-12-09

## Context

[0046](0046-the-detail-shows-remote-links-as-short-references.md) point 1 and [0094](0094-remote-links-known-forges-any-url-shared-by-tasks.md) point 9 make the detail show a short reference derived from the URL. For a web link whose URL names the item in the query (`https://tool.example.com/inbox?repo=app&detailId=8536647b-ad35-459b-8489-2793e0cd290e`) that reference is long and unreadable (`inbox?repo=app&detailId=8536647b-…`), and it cannot be fixed from the URL: the fragment is not part of a link's identity (0094 point 2), so adding `#8536647b` changes nothing.

## Decision

1. **A link may have a `name`**, a text the user gives it. When it is set, the TUI detail shows it instead of the short reference, still as an OSC 8 hyperlink to the URL, followed by the state as before. Without one, everything looks as before. `nudo show` and `nudo remote ls` print the name before the URL.
2. **It belongs to the task-link row** (`task_links.name`, migration V15, empty by default), so two tasks that link the same item (0094 point 4) can name it differently. It is a field of its own: `title` stays reserved for the remote title a sync brings ([0038](0038-remote-links-named-by-the-forge.md) point 8).
3. **A sync never touches it**, and neither does detaching: a relinked item gets the name given with the new link, or none.
4. **It is set by repeating `nudo remote add <task> <url> --name <text>`**, an upsert on the task's link for that item: `AddLink.name` is `None` to leave the name as it is and `Some("")` to remove it. There is no `remote edit` and no new route.
5. **It is trimmed, one line (no control characters) and at most 100 characters**; otherwise `invalid`.
6. **API level 10** (`API_VERSION_LINK_NAMES`): an older server would ignore the field without a word, so the CLI requires the level only when `--name` is passed.

## Consequences

- `TaskLink` gains `name` (`#[serde(default)]`) and `AddLink` gains `name`; the Dart types are regenerated. The app does not show links.
- Backups are SQLite copies, so they carry the column.

## Alternatives considered

- **Reusing `title`.** It would clash with the title a sync will bring.
- **Calling it `label`.** `--label` is already the task label.
- **A `nudo remote edit` command.** A second way to do what the upsert of `add` already does.
