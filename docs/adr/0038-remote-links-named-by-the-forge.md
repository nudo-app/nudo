# 0038. Remote links: the forge names the repo, and a link keeps the remote's state

- Status: Accepted, amended by [0039](0039-remote-links-registration-idempotence-and-wrapping.md), [0046](0046-the-detail-shows-remote-links-as-short-references.md), [0072](0072-a-task-has-a-stage.md) and [0094](0094-remote-links-known-forges-any-url-shared-by-tasks.md)
- Date: 2026-11-14

## Context

[0034](0034-remote-links-to-items-of-several-remotes.md) set out to link a task to the items of several remotes (an issue in Forgejo, a pull request in GitHub) before any sync exists, so that the syncs have a stable place to write the mapping. The reasons it gives for links as rows, a list per task and one task per remote item still hold.

The record was merged with the draft that a council of agents started from on 2026-11-14 (MiniMax, GLM, DeepSeek and Fable, with Claude moderating; nudo task 44862a), not with the text the council agreed on unanimously. Checked against the code, the draft does not hold on four points:

- **The repo cannot come from the project keys.** `project_keys` holds only aliases (`store/resolve.rs` inserts every key but the main one), a project's key may be a path (the `nudo` project's own key is `~/Projects/nudo`, and none of its remotes is called `origin`), and the client applies the aliases of `ssh -G`, which the server cannot repeat. A Forgejo event could not find the project it belongs to.
- **A detached row with `task_id NULL` outlives everything.** The cascade does not reach it, so the consequence "it stays until the task is deleted" was impossible, and `delete_project` would leave it behind.
- **"The remote is the authority" breaks the normal case.** nudo does not close the issue, so the next sync would reopen a task the user had just completed, and a webhook delivered again after an outage would undo completions. The rule needs the remote's state per link and a way to tell a completion the sync made from one the user made.
- **`nudo links add <TASK> <SOURCE> <KIND> <REMOTE_ID> <URL>`** asks for four things the URL already says, and `links` is one letter from `nudo link`, which links a project to a directory ([0014](0014-moved-projects-repaired-with-nudo-link.md)).

This record states the agreed design in full and replaces 0034. Nothing of 0034 was built.

## Decision

1. **Links are rows, and a link belongs to one task for good.** A new migration `V5__remote_links.sql` adds:

   ```sql
   CREATE TABLE task_links (
       id                TEXT PRIMARY KEY,
       task_id           TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
       source            TEXT NOT NULL,
       kind              TEXT NOT NULL,
       remote_id         TEXT NOT NULL,
       url               TEXT NOT NULL,
       title             TEXT NOT NULL DEFAULT '',
       state             TEXT NOT NULL DEFAULT '',
       state_at          TEXT,
       completed_task_at TEXT,
       created_at        TEXT NOT NULL,
       updated_at        TEXT NOT NULL,
       detached_at       TEXT
   );
   CREATE UNIQUE INDEX task_links_by_remote ON task_links (source, kind, remote_id);
   CREATE INDEX task_links_by_task ON task_links (task_id);

   CREATE TABLE project_remotes (
       source     TEXT PRIMARY KEY,
       project_id TEXT NOT NULL REFERENCES projects (id) ON DELETE CASCADE
   );
   ```

   A task has many links, and they go with it, as its comments do ([0030](0030-task-comments.md)). The unique index covers every row, detached or not: a remote item belongs to a single task, so a sync that hears of it again knows which task it is.

2. **`source` is the identity the forge gives itself: `<service>:<host>/<owner>/<repo>`**, lowercased and taken from the item's URL, never from the project keys. The service is a lowercase word (`forgejo`, `github`, `gitlab`, `bitbucket`) that may grow without a migration. `source`, `kind` and `remote_id` are derived from the URL in `nudo-core`, so the store, the CLI and a future sync derive them the same way. A forge reachable under two hosts has one canonical host, which the ADR of its service fixes.

3. **`kind` names the item** (`issue`, `pull_request`). GitHub and Forgejo number issues and pull requests in one sequence, but Bitbucket does not, so `42` can be two items there. `remote_id` is the remote's own id, as text.

4. **`project_remotes` says where a sync imports, not what may be linked.** A task of project B may link an issue of a repo that belongs to A: that is the normal case of a bug in a dependency, and linking never fails because the source belongs to another project. Adding a link:
   - accepts any source already in `project_remotes`;
   - registers a new source for the task's project only if its `<host>/<owner>/<repo>` is a key of that project (`project_by_any_key`), or if the user asks for it explicitly (`--new-remote`), so that a typo does not create a source that never syncs.

   A sync never creates rows in `project_remotes`, and never creates a project.

5. **A link is detached, not deleted.** Detaching sets `detached_at`: the item stops being mirrored, the row stays as a tombstone, and a sync that hears of the item again does not import it. Linking an item that has a detached row is an `UPDATE` of that same row, even for another task. Linking an item that a live task already holds fails with the task that holds it. Deleting a task does not detach its links, so `restore_task` brings it back with them; the purge and `delete_project` remove the rows by the cascade.

6. **A link keeps the remote's state, and only transitions count.** `state` is `''` (unknown, as for a link added by hand), `open`, `closed`, `merged` or `deleted`. `state_at` is the remote's time of the last change, and an event whose time is not after it is ignored, so an event delivered again changes nothing. For the task, a sync applies one rule:
   - **It completes the task** when, among its live links (`detached_at IS NULL`), none is `open` and at least one is `closed` or `merged`. A `deleted` or unknown link does not hold the completion back, and is not enough on its own to complete.
   - **It writes the completion with a statement of its own**, `SET completed_at = ? WHERE completed_at IS NULL`, at the remote's time of closing, with `created_at` as its floor. It does not use `complete_task_at`, which replaces an earlier completion. The link records in `completed_task_at` the exact value it wrote.
   - **It reopens the task** on a transition to `open` only if `tasks.completed_at` still holds that value. If the user has touched the completion since, the task is the user's, and the detail shows that the two disagree.
   - **An event on a task in the trash** updates the link and leaves the task alone.

7. **This record adds no writes to a remote.** `nudod` has nothing to write with: no route, no stored token, no client for a forge. A task completed in nudo leaves its issue open. Agents that write to a forge themselves (the `nudo-to-forgejo` skill) register the link through the CLI. A write from `nudod` would need its own ADR, with a credential store and an outbox.

8. **The wire carries the live links of each task.** `Task.links: Vec<TaskLink>`, with `#[serde(default)]`, always sent and `[]` when there are none, including in the hand-written `Serialize` of `Task`. `TaskLink` is `{id, source, kind, remote_id, url, title, state}`, so a client can show where nudo and the remote disagree. The id is a `LinkId`, a UUIDv7, looked up by its full value or a fragment ([0031](0031-look-up-one-comment.md)). Tombstones are never sent. `title` is the remote's title at the last sync and may be empty; the task's own title is never overwritten by a remote.

9. **The URL is validated in `nudo-core`**, with the rule of [0032](0032-tui-links-as-osc-8-hyperlinks.md) (`http` or `https`, printable ASCII), so the store refuses what the TUI could not open.

10. **Routes.** `POST /tasks/{task}/links` takes a URL, with an optional service and the `--new-remote` flag, and `DELETE /tasks/{task}/links/{link}` detaches. Both go through the store like any write and announce the task, with its links, as `task_updated`. "Which task has this URL?" has a route of its own, and it never answers with a tombstone: an item whose link was detached reads as free. No route creates a task from a link.

11. **The CLI is `nudo remote`.** `nudo remote add <TASK> <URL> [--new-remote] [--service <SERVICE>]`, `nudo remote rm <TASK> <LINK>` (by a fragment of the `LinkId`), `nudo remote ls <TASK>` and `nudo remote find <URL>`. The help of the group calls them "the links of a task to issues and pull requests". `--service` is for a host the URL parser does not know. `nudo show` prints a task's links.

12. **The TUI shows them among the fields of the detail**, one line per link with its state. Each is a real OSC 8 `Hyperlink` ([0032](0032-tui-links-as-osc-8-hyperlinks.md)) with the remote's title as its text, or the URL when the title is empty. The fields come before the notes, so these hyperlinks are numbered first, before those of the notes and the comments, and `f`/`F`, `enter` and the click reach them ([0033](0033-tui-opens-web-links-on-a-plain-click.md)).

13. **The links of labels are left to a single ADR on remote labels.** That record decides what a remote label maps to, whether a sync creates or recolors labels (amending [0029](0029-per-project-labels-with-rgb-colors.md) if it must), and what a label like `wip` means. The "in progress" state of a task (nudo task 832af0) comes before the first transport. Label events never touch `completed_at` or a link's `state`.

## Consequences

- Not built yet: there is no migration, route, CLI command or TUI view for links as of 2026-11-15. No transport exists either: until a service's ADR adds one, `state`, `state_at` and `completed_task_at` are only written by the tests of the rule in point 6.
- The migration is `V5__remote_links.sql`, and its hash goes in `MIGRATIONS` (`nudo-cli/tests/architecture/migrations.rs`).
- Reading tasks costs one more query per listing, never one per task: the live links of all listed tasks come in one statement over `json_each`, as the labels and the comments do. The store test that counts the statements goes from 3 to 4.
- After the 90-day purge, a link's row is gone with its task, and a new event about the item may import it again.
- The TUI's module for these links needs a name of its own: `view/detail_links.rs` is already the one for the links in the notes.
- Each service's ADR still decides which events do what, how they are authenticated and which host is canonical.

## Alternatives considered

- **`source` built from a project key** (0034, point 2). The server cannot resolve a key the way the client does, `project_keys` holds only aliases, and a project whose key is a path would have a path as its source.
- **Storing every remote's key and matching events against them.** Still depends on how each client resolved its `ssh -G` aliases, and still has no repo for a project whose key is a path.
- **`task_id` nullable, `ON DELETE SET NULL`.** Keeps a tombstone after its task is purged, but leaves orphan rows that nothing cleans up.
- **A `completed_by_link` flag on the task.** Every path that writes `completed_at` (`complete_task`, `complete_task_at`, `uncomplete_task`, `restore_task`) would have to clear it, and one that forgets reopens a task the user completed. The value kept in the link cannot go stale that way.
- **The remote's state as a level** (0034, point 12): closed completes and open reopens, whatever happened in between. Undoes the user's completions on every sync.
- **Completing when any link is closed.** A task with a closed issue and an open pull request is not done.
- **A deleted item completes the task.** A deletion says nothing about whether the work was done.
- **`nudo links`.** One letter from `nudo link`, which means something else.
- **Five arguments to `add`.** The URL already holds the service, the repo, the kind and the id.
