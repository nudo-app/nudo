# HTTP API

Request, response and event types live in `nudo_core::{api,model,backup,project}`.

| Route | Purpose |
|---|---|
| `GET /health` | Liveness and version (no token or `Nudo-Client` header needed; `Host` and `Origin` are not checked) |
| `POST /projects/resolve` | Project for an identity resolved by a client (git repos are created on demand, unless `create` is `false`; creating one answers 400 `control_character` if its name has control characters; a name over 180 characters is cut to 180) |
| `POST /projects/init` | Turn a plain directory into a project (400 `control_character` if the directory's name has control characters; a name over 180 characters is cut to 180) |
| `GET /projects?today=`, `GET /projects/inbox` | Projects with their open task count, and with `today` (`YYYY-MM-DD`, the client's) `overdue_tasks`, the open ones due before it (0 without it); the inbox |
| `GET /projects/paths?machine=` | Paths of every project on a machine |
| `POST /projects/{id}/paths` | Add a path to a project, keeping the others (409 `path_taken` if another project has it) |
| `POST /projects/{id}/move` | Replace a path of a project (`{machine, from, to}`) |
| `POST /projects/{id}/rekey` | Give a git project the keys of the clone that sends them (an identity plus `machine` and an optional `from`, a path of the project that stops being one): the old key stays as an alias (409 `project_exists` if a key already belongs to a project, `path_taken` if the path does, 404 `not_found` if `from` is not a path of the project, 400 `invalid` for the inbox and directory projects; API level 4) |
| `PATCH /projects/{id}` | Rename a project (`{name}`; 400 `invalid` for the inbox, or for a name that is empty or over 180 characters, and 400 `control_character` for one with control characters; emits `project_updated`) |
| `DELETE /projects/{id}` | Delete a project, its paths and all its tasks for good (400 `invalid` for the inbox) |
| `GET /tasks?project_id=…&parent_id=…&status=open\|completed\|all&due=today\|overdue\|upcoming\|no_date&today=YYYY-MM-DD&completed_since=RFC3339&completed_before=RFC3339&limit=N` | List tasks; `parent_id` keeps only that task's subtasks, `completed_since` and `completed_before` bound completion times, and with `status=completed` the most recent come first, so `limit` pages back in time |
| `GET /tasks/count?…` (same filters) | How many tasks match, in total and per project |
| `POST /tasks`, `GET`/`PATCH`/`DELETE /tasks/{id}` | Create, read, edit, delete; a `project_id` in the `PATCH` moves the task, with its subtasks, to the end of that project; a `parent_id` moves it to the end of that task's subtasks, and `null` to the end of the top level (the id and creation date stay); 400 `invalid` if the parent is the task itself, in another project or a subtask, if the task has subtasks of its own, or if one `PATCH` changes both `project_id` and `parent_id`, and 404 `not_found` for a deleted or unknown parent; 400 `invalid` for a title that is empty or over 230 characters, or for notes over 100,000 characters; 400 `control_character` for a title with control characters (line breaks and tabs included) or bidi overrides and isolates, or for notes with control characters other than line breaks and tabs. Notes store `\r\n` and a lone `\r` as `\n`. A `PATCH` checks only the text it changes. Labels: `labels` (names) on `POST`, `add_labels` and `remove_labels` on `PATCH`, in the task's project (its new one when the `PATCH` moves it); a name with no label there creates one, with a color from the palette, and removing one is 404 `not_found`; 400 `control_character` for a name with control characters, `invalid` for one that is empty or over 255 characters. A moved task keeps its labels by name. Every task has `labels`, each `{id, project_id, name, color: "rrggbb", description}` |
| `GET /labels?project=` | The labels of a project, by name, each with `open_tasks` (404 `not_found` for an unknown project) |
| `PATCH /labels/{id}`, `DELETE /labels/{id}` | Rename and recolour a label (`{name?, color?}`, the color six hex digits; API level 19), or delete it, which takes it off every task, trashed ones too (204). 404 `not_found` for an unknown label, 400 `invalid`/`control_character` for a bad name, 409 `label_exists` if another label of the project has the name, ignoring ASCII case (nothing is merged; changing only the case is fine). A patch that changes nothing is 200 and silent; otherwise each live task that has the label is announced as `task_updated`, then `labels_changed` (`{project_id}`) |
| `POST /tasks/{id}/complete`, `POST /tasks/{id}/uncomplete` | Toggle done |
| `POST /tasks/{id}/reorder` | Place a task right next to a sibling (same project and parent): body `{"after": id}` or `{"before": id}`, exactly one; 400 `invalid` otherwise or for a non-sibling, 404 for an unknown task or neighbour; emits `task_updated` for the moved task (siblings may be renumbered without an event) |
| `POST /tasks/{id}/restore` | Undo a delete: brings back the task and the subtasks deleted with it (full ID only; 400 `invalid` if it is not deleted, or its parent is deleted or has become a subtask; emits `task_created`) |
| `POST /tasks/{id}/comments` | Comment on a task: body `{"body_md": "…", "author": "…"}` (`author` is optional, at most 100 characters, one line), answers 201 with the comment (400 `invalid` for an empty body or one over 50,000 characters or an author over 100, `control_character` for control characters in the author, or in the body other than line breaks and tabs; emits `task_updated`). Every task has `comments`, oldest first, each `{id, short_id, task_id, body_md, author, created_at}` |
| `GET`/`PATCH`/`DELETE /comments/{comment}` | Read a comment, replace its body (`{"body_md"}`; 200 with the comment; emits `task_updated`), or delete it for good (204; emits `task_updated`), by its full ID or a fragment of it (404 `not_found`, 409 `ambiguous`, 400 `invalid` for a blank or too long body, `control_character`) |
| `POST /tasks/{id}/links` | Link a task to an issue, a pull request or any web page: body `{"url": "…", "service": "forgejo", "new_remote": false}` (`service` only for a self-hosted forge whose path says nothing about it, or `web` for a page on a forge's host; a host of GitHub, GitLab, Gitea, Forgejo, Bitbucket, Azure DevOps, Gitee, SourceHut, Gerrit, Launchpad or Pagure, or a URL with a path only one of them has, needs none); answers 201 with the new link, or 200 with the link the task already had for that item (another task can link the same item: each task has its own link); 400 `invalid` for a URL of a known forge that names no item; emits `task_updated`. Every task has `links`, each `{id, short_id, source, kind, remote_id, url, title, state}` |
| `DELETE /tasks/{id}/links/{link}` | Unlink, by the full ID of the link or a fragment of it among that task's links (204; 404 `not_found`, 409 `ambiguous`; emits `task_updated`) |
| `GET /links?url=…&service=…` | The task of the oldest live link to the item at that URL, deleted or not, in whatever form of the URL; 404 `not_found` if no task has it. Kept for clients that predate `/links/tasks` |
| `GET /links/tasks?url=…&service=…` | Every task with a live link to the item at that URL, deleted or not, the oldest link first, as a list: `[]` when there is none, never 404 (API level 7, [0094](adr/0094-remote-links-known-forges-any-url-shared-by-tasks.md)) |
| `GET /search?q=…&…` (same filters as `/tasks`) | Full-text search over titles and notes, best matches first (title matches before notes matches); a query that is a task id or a prefix of a short id also returns that task, ahead of the rest; like `/tasks`, only open tasks unless `status` says otherwise. Each result is a task plus `snippet`: an excerpt of the notes with the matches in `**bold**` (the only `**` in it), or `null` if the notes don't match |
| `GET /events` | Server-sent events for live updates: each `data` is an `EventEnvelope`, the event plus `session_id` when the write that caused it sent `Nudo-Session-Id` |
| `POST /shutdown` | Stop the server (only from its own machine) |
| `GET /backup`, `POST /backup` | Backup status; back up now |

`{id}` accepts a full task UUID or a short fragment of it (its last characters).
Notes and comments stored before their length limits existed are kept as they are; only a write of that text is checked.
`nudo` sends a `Nudo-Session-Id` header with a UUID, one per process, on every request; nudod echoes it as `session_id` in the events of that request's writes, so that a client can tell its own changes from the others'. It is optional and not a credential, and a value that is not a UUID is ignored.
Errors are JSON: `{"error": "...", "code": "not_found" | "no_project" | ...}`.
Malformed requests (a bad path, query or body) answer 400 with code `invalid`.
An unknown path answers 404 with code `not_found`; a known path with the wrong method answers 405 with code `method_not_allowed`.
Without a token, a request a web page could have made answers 403 with code `cross_site` (see [Run the server](server.md#run-the-server)); with one, a missing or wrong token answers 401 with code `unauthorized`.

Successful responses follow one rule, which new routes keep:

- `201 Created`: a `POST` that always creates a new resource and returns it (`POST /tasks`).
- `200 OK`: any other success with a body, including action or idempotent `POST`s such as `/projects/resolve`, `/projects/init` (running it again creates nothing), `/tasks/{id}/complete`, `/tasks/{id}/restore` and `POST /backup`.
- `204 No Content`: a write with nothing to return (`POST /projects/{id}/paths`, `DELETE /projects/{id}`, `DELETE /tasks/{id}`).
- `202 Accepted`: accepted, but it finishes after the response (`POST /shutdown`).
