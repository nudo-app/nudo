# 0034. Remote links: a task can be linked to items of several remotes

- Status: Superseded by [0038](0038-remote-links-named-by-the-forge.md)
- Date: 2026-11-14

## Context

A task often *is* an issue of a forge: a bug in Forgejo, a pull request in GitHub, a ticket in Bitbucket. The labels decision ([0029](0029-per-project-labels-with-rgb-colors.md)) already planned the base for it: labels are per project, with an RGB color and free-form names, precisely so that a remote label can map to a nudo label. What is missing is the mapping itself.

Three things force the shape of the answer:

- **Several integrations at once.** A task can be an issue in Forgejo and a pull request in GitHub at the same time. The link is therefore a list, not a field, and it has to name the remote it comes from.
- **The mapping comes before the transport.** The syncs (webhooks of Forgejo and GitHub, or polling) need somewhere to write the mapping. That place has to exist, and to be stable, before any of them does.
- **A project is not a repo.** A nudo project is a directory with a key; a remote repo is one of its remotes. A project may have several remotes, in different services, and the mapping has to say which one an item belongs to.

What a sync copies into the task (title, body, labels), how it is triggered and how it authenticates are not decided here: those are the transport decisions, one ADR per service.

## Decision

1. **Links are rows.** A new migration `V5__remote_links.sql` adds:

   ```sql
   CREATE TABLE task_links (
       id          TEXT PRIMARY KEY,
       task_id     TEXT REFERENCES tasks (id) ON DELETE CASCADE,
       source      TEXT NOT NULL,
       kind        TEXT NOT NULL,
       remote_id   TEXT NOT NULL,
       url         TEXT NOT NULL,
       title       TEXT NOT NULL DEFAULT '',
       created_at  TEXT NOT NULL,
       updated_at  TEXT NOT NULL,
       detached_at TEXT
   );
   CREATE UNIQUE INDEX task_links_by_remote ON task_links (source, kind, remote_id);
   CREATE INDEX task_links_by_task ON task_links (task_id);
   ```

   A task has many links. The rows go with their task (`ON DELETE CASCADE`), like its comments ([0030](0030-task-comments.md)).

2. **`source` names the service and the repo: `<service>:<project key>`.** The service is a lowercase word (`forgejo`, `github`, `gitlab`, `bitbucket`) that may grow without a migration. The repo part is a **project key** ([0010](0010-project-identity-from-repo-root-and-remote.md), [0023](0023-identify-a-repo-by-all-its-remotes.md)): `<host>/<owner>/<repo>`, lowercased, exactly as the client resolved it. So a link's source reads `forgejo:forgejo.example.com/xleon/nudo` or `github:github.com/owner/repo`.

   The repo part is never taken from an event: it is the key of the project the remote belongs to, so the same issue keeps one source however it is reached. The link to the project is the one `project_keys` already holds, and the server looks the key up there. No new table for "repo → project".

   This is the one place where the server resolves a project by itself, and it does not contradict [0010](0010-project-identity-from-repo-root-and-remote.md): there the client resolves a *directory* into a key, here the remote names itself in a key the client already stored.

3. **A remote item is named by its kind.** `kind` is what the remote calls the item (`issue`, `pull_request`), because GitHub numbers issues and pull requests apart: `42` can be both. `remote_id` is the remote's own id, as text, since it is not a number everywhere.

4. **One remote item, one nudo task.** The unique index on `(source, kind, remote_id)` says that an issue belongs to a single task, so a sync that sees it again knows which task it is. A second task cannot claim it: the link is the claim. A task that needs to point at the same issue points at the task that holds the link.

5. **A link can be detached, and the row stays.** `task_id` may be `NULL`, and a detached row keeps `detached_at`. Detaching is what the user asks for when the link was wrong: the item stops being mirrored, and the sync does not import it again the next time it hears of it. Linking an item that has a detached row attaches that row again, instead of failing against the unique index. A detached row is a tombstone; it is never sent to any client.

6. **The wire carries the links of each task.** `Task.links: Vec<TaskLink>`, with `#[serde(default)]`, always sent and `[]` when there is none. `TaskLink` is `{id, source, kind, remote_id, url, title}`. The id is a `LinkId`, a UUIDv7 of its own, as the ids of tasks, labels and comments are. A client that looks up a link takes the full id or a fragment of it ([0031](0031-look-up-one-comment.md)).

7. **The link keeps the remote's title; the task keeps its own.** `title` is the remote's title at the last sync, and it may be empty. The task's title is never overwritten by a remote: it is the user's. The url is the remote's address, validated as the targets of [0032](0032-tui-links-as-osc-8-hyperlinks.md): `http` or `https`, printable ASCII.

8. **Two routes, and no route that creates a task from a link.** `POST /tasks/{task}/links` and `DELETE /tasks/{task}/links/{link}`. `DELETE` detaches the link; the row stays as a tombstone (point 5). The write goes through the store like any other and announces the task, with its links, as `task_updated`, as a label change does ([0029](0029-per-project-labels-with-rgb-colors.md)).

9. **The CLI reads and writes them by `nudo links`.** `nudo links add <TASK> <SOURCE> <KIND> <REMOTE_ID> <URL>`, `nudo links rm <TASK> <LINK>` and `nudo links ls <TASK>`. `nudo link` keeps its meaning of linking a *project* to this directory ([0014](0014-moved-projects-repaired-with-nudo-link.md), [0015](0015-second-machine-link-adds-a-path.md)); the plural is for the links of a task.

10. **The TUI shows them in the detail, as hyperlinks.** A link's url is an OSC 8 hyperlink ([0032](0032-tui-links-as-osc-8-hyperlinks.md)) with the remote's title as its text, so a click opens the browser ([0033](0033-tui-opens-web-links-on-a-plain-click.md)). The links come after the comments, in the same scrolling text.

11. **nudo never writes to a remote.** There is no route, no token and no client for writing to a forge: the links are read from the remotes, never sent to them. A task completed in nudo leaves its issue open in the forge.

12. **The remote is the authority on the item's state.** A linked issue that is closed completes the task; one that is reopened uncompletes it, whichever way the task was completed before. A remote item that is deleted completes the task and keeps the link: the link is the record of what the task was. The user's own completion of a task is never pushed anywhere.

13. **The links of labels are not decided here.** The table `label_links(label_id, source, remote_id)` comes with the ADR of each service, which decides what a remote label maps to (its name, its color) and when. It will have the same shape as this one: one row per remote label, detached the same way.

## Consequences

- Not built yet: there is no migration, route, CLI command or TUI view for links as of 2026-11-15.
- The migration is `V5__remote_links.sql`, and its hash goes in `MIGRATIONS` (`nudo-cli/tests/architecture/migrations.rs`).
- Reading tasks costs one more query per listing, never one per task: the links of all listed tasks come in one statement over `json_each`, as the labels and the comments do ([0029](0029-per-project-labels-with-rgb-colors.md), [0030](0030-task-comments.md)). A store test counts the statements.
- Listing payloads grow with the tasks that have links. If that ever matters, the listings can send a count instead and `GET /tasks/{task}` the links.
- A tombstone is a row that only the sync reads, and it is never shown. Its `task_id` is `NULL`, so deleting the task it belonged to does not remove it: it stays as long as the remote item can be heard of again.
- A project whose repo is not known to `project_keys` cannot have links. The sync ignores its events until the project is known: nothing is created, and no project is created from an event.
- The events of a remote reach `nudod` through its own route, with its own authentication, and are not a write of a client: the TUI's reload notices them like any other change ([0026](0026-full-reloads-with-sse-notices.md)).
- Deciding which events do what, and how a remote is authenticated, is left to the ADR of each service (Forgejo, GitHub).

## Alternatives considered

- **Fixed fields on the task, one per service** (`forgejo_issue`, `github_pr`). A task could have one of each, but every new service needs a migration, and the task's wire grows with every service.
- **A single table for tasks and labels.** The two have different owners and different rules; two tables keep the foreign keys honest.
- **A row per service with the ids in a JSON column.** One row, but no uniqueness per remote item and no index; the sync would have to read and compare JSON.
- **No tombstone: a detached link is deleted.** The sync would import the same issue again the next time it heard of it, as a new task, and the user would have to detach it again. The tombstone is the cost of a wrong link.
- **Two nudo tasks for one remote issue.** The sync could not tell which one an event belongs to, and the issue's state would have to be reconciled between them.
- **The remote overwrites the task's title and notes.** The nudo task would be a mirror of the issue and the user's own wording would be lost on the next sync.
- **nudo closes the issue when the task is completed.** It would need a token with write scope on the forge, a route to push to, and a rule for the conflicts it creates with people who work in the forge directly.
- **The link's repo taken from the event.** The same issue would then have two sources, and therefore two links and two tasks, as soon as the forge was reachable under a second host.
