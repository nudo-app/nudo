# 0144. Labels are renamed, recoloured and deleted by id

- Status: Accepted; amends [0029](0029-per-project-labels-with-rgb-colors.md) §6
- Date: 2026-12-12

## Context

[0029](0029-per-project-labels-with-rgb-colors.md) left renaming, recolouring and deleting labels for later: a label is created by the first task that names it, and only `GET /labels` reads them. The Labels tab of Settings needs to edit them from the TUI and the app, and agents from the CLI, so the server needs the routes first.

## Decision

1. **Two routes by id.** `PATCH /labels/{id}` takes `UpdateLabel { name: Option<String>, color: Option<Rgb> }` (both `#[serde(default)]`; what is left out stays) and returns the `Label`. `DELETE /labels/{id}` answers 204. An unknown id is 404 `not_found`.
2. **The name is checked like any other** (0029 §3): trimmed, not empty, at most 255 characters, no control characters; otherwise 400 `invalid` or `control_character`.
3. **A name another label of the project has is 409 `label_exists`** (`Error::LabelExists { name }`, like `ProjectExists`), ignoring ASCII case, and nothing is merged: the user renames or deletes one of the two. Changing only the case of the label's own name is allowed. The same name in another project is a different label and no clash.
4. **The colour is a fixed hex.** Whatever the picker offers (a palette of the app, or a tone of a theme), the client sends the `Rgb` it resolved and the server stores that: a label never follows the theme (0029 §4).
5. **A patch that changes nothing is 200 and writes and announces nothing.** Otherwise it updates the label's `updated_at`, not its tasks'.
6. **Deleting removes the label from every task** through `ON DELETE CASCADE` on `task_labels`, trashed tasks included, so there are no orphan rows. No migration. It cannot be undone.
7. **Events.** After a change, one `task_updated` for each live task that has the label (completed ones included, trashed ones not), already with its new labels, then a new event `labels_changed { project_id }`, all under the store lock with the session of the request. A label no task has comes only as `labels_changed`. The TUI and the app reload on an event they do not know to be about a task, so they need no change; an older client reads `labels_changed` as "something changed" (0100 §5).
8. **API level 19** (`API_VERSION_LABEL_EDIT`). `Client::update_label` and `delete_label` need it. The Dart types gain `UpdateLabel` and the `labels_changed` event.

## Consequences

- A label with no tasks can now be removed, which frees its colour in `pick_color`.
- A big label costs one `task_updated` per task; the channel holds 256 events, and a subscriber that falls behind gets `resync`.
- Labels are not synced with Forgejo yet, so a rename has no remote counterpart.

## Alternatives considered

- **Merging on a name clash.** Handy for typos, but it silently changes what other tasks are filed under and cannot be undone; the user decided on a refusal.
- **A palette index or a theme tone as the colour.** The label would change with the theme and a synced label's colour is arbitrary (0029 Alternatives).
- **Addressing by name** (`/labels/{name}?project=`). Names change and contain `/` and `::`; the id is stable.
- **Announcing only `labels_changed`.** Clients would have to reload every task to learn the new name or colour.
