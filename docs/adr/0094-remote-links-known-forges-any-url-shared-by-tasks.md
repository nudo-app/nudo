# 0094. Remote links: every known forge, any web URL, and several tasks per item

- Status: Accepted, amended by [0104](0104-a-link-can-have-a-name-shown-instead-of-its-reference.md); amends [0038](0038-remote-links-named-by-the-forge.md), [0039](0039-remote-links-registration-idempotence-and-wrapping.md) and [0046](0046-the-detail-shows-remote-links-as-short-references.md)
- Date: 2026-12-08

## Context

[0038](0038-remote-links-named-by-the-forge.md) made a remote link the identity of an issue or pull request of a forge, derived from its URL, and gave it rules that in use get in the way:

- **Few forges, and only their bare item URLs.** `parse_item_url` knows four hosts (`github.com`, `gitlab.com`, `bitbucket.org`, `codeberg.org`) and the paths `<owner>/<repo>/{issues,pull,pulls,pull-requests}/<n>` and GitLab's `/-/` forms. It fails on:
  - a view of an item: `/pull/12/files`, `/-/merge_requests/3/diffs`, `/pull-requests/4/overview`, and every Bitbucket Cloud issue, whose URL has a slug after the number (`/issues/7/the-title`);
  - forges it does not know: Azure DevOps (`dev.azure.com/<org>/<project>/_git/<repo>/pullrequest/<n>`), Bitbucket Data Center (`/projects/<KEY>/repos/<repo>/pull-requests/<n>`, which has four repo segments where only GitLab may have more than two), Gerrit, Gitee, SourceHut, Launchpad, Pagure, and `gitea.com`, which has Codeberg's paths;
  - trackers that are not forges: a Jira ticket (`https://acme.atlassian.net/browse/CB-6015`) fails without `--service`, because the host is unknown, and with `--service jira`, because the path names no forge item. The same for Linear, YouTrack, Asana, Shortcut, Trello or a self-hosted Bugzilla, each with its own form of URL. A parser per tracker does not scale.

  Until then those links go in the notes, as text each agent writes its own way, where nothing finds them by URL and the detail does not list them.
- **One remote item, one task.** The unique index `task_links_by_remote (source, kind, remote_id)` (`V5__remote_links.sql`) makes a second task that links the same item fail with `409 link_taken`. A ticket split into several nudo tasks (one per pull request, as grooming does) is the normal case, and the factory skill works around the error by putting the URL in a comment.

Both rules exist for a sync: the parsed identity tells a sync what an item is and whether it is open, and the uniqueness tells it which task an event belongs to. No sync exists yet. Parsing is worth it for every forge, since a forge is what a sync can read, and it costs one path shape per forge, which is a short, stable list. It is not worth it for each tracker. And uniqueness is not needed by a sync: an event can be applied to every task that links its item, since the completion rule ([0038](0038-remote-links-named-by-the-forge.md) point 6) is already evaluated task by task over that task's own links, and `completed_task_at` is already kept per link.

What has to stay is the identity: the same item linked twice to one task is one link ([0039](0039-remote-links-registration-idempotence-and-wrapping.md) point 2), and "which tasks link this URL?" has to find them whatever form of the URL it is given, as far as the URL allows.

## Decision

1. **Every known forge is parsed** (amends 0038 points 2 and 3). `source` is `<service>:<host>/<repo path>`, lowercase, where the repo path is what the forge uses to name a repo (two segments on most forges, more on some); `kind` is `issue` or `pull_request`; `remote_id` is the item's id, as text, without leading zeros when it is a number.

   | Service | Known hosts | Pull request (`pull_request`) | Issue (`issue`) | Repo path in `source` |
   |---|---|---|---|---|
   | `github` | `github.com` | `/<o>/<r>/pull/<n>` | `/<o>/<r>/issues/<n>` | `<o>/<r>` |
   | `gitlab` | `gitlab.com` | `/<group…>/<r>/-/merge_requests/<n>` | `/<group…>/<r>/-/issues/<n>`, `/-/work_items/<n>` | `<group…>/<r>` |
   | `forgejo` | `codeberg.org` | `/<o>/<r>/pulls/<n>` | `/<o>/<r>/issues/<n>` | `<o>/<r>` |
   | `gitea` | `gitea.com` | `/<o>/<r>/pulls/<n>` | `/<o>/<r>/issues/<n>` | `<o>/<r>` |
   | `bitbucket` | `bitbucket.org` | `/<w>/<r>/pull-requests/<n>` | `/<w>/<r>/issues/<n>` | `<w>/<r>` |
   | `bitbucketserver` | (self-hosted) | `/projects/<P>/repos/<r>/pull-requests/<n>`, `/users/<u>/repos/<r>/pull-requests/<n>` | (none: it uses Jira) | `<P>/<r>`, `~<u>/<r>` |
   | `azure` | `dev.azure.com`, `<org>.visualstudio.com` | `/<org>/<project>/_git/<r>/pullrequest/<n>`, the short `/<org>/_git/<r>/pullrequest/<n>` | `/<org>/<project>/_workitems/edit/<n>` | `<org>/<project>/<r>` (the short form: `<org>/<r>/<r>`); a work item: `<org>` |
   | `gitee` | `gitee.com` | `/<o>/<r>/pulls/<n>` | `/<o>/<r>/issues/<id>` (letters and digits, `I8ABCD`) | `<o>/<r>` |
   | `sourcehut` | `todo.sr.ht`, `lists.sr.ht` | `lists.sr.ht/~<o>/<list>/patches/<n>` | `todo.sr.ht/~<o>/<tracker>/<n>` | `~<o>/<list>`, `~<o>/<tracker>` |
   | `gerrit` | `*-review.googlesource.com`, `review.opendev.org` | `/c/<project…>/+/<n>` (a change) | (none) | `<project…>` |
   | `launchpad` | `bugs.launchpad.net`, `launchpad.net`, `code.launchpad.net` | `/~<u>/<project>/+git/<r>/+merge/<n>` | `/<project>/+bug/<n>`, `/bugs/<n>` | `~<u>/<project>/<r>`; a bug: none |
   | `pagure` | `pagure.io`, `src.fedoraproject.org` | `/[<namespace>/]<r>/pull-request/<n>` | `/[<namespace>/]<r>/issue/<n>` | `[<namespace>/]<r>` |

   - **Links stored under 0038 keep their identity.** The 0038 rule applies on `github.com`, `gitlab.com`, `bitbucket.org`, `codeberg.org`, and on any host not in the table when `--service <word>` is given (any lowercase word except `web`). There it is tried first, unchanged, and wins when it matches: a path ending in `<marker>/<number>`, the marker one of `issues`, `pull`, `pulls`, `merge_requests`, `pull-requests`; the segments before it are the repo, without a final `-`; the repo is exactly two segments, or more when the service is `gitlab`.
   - **When it does not match**, on those four hosts the host's row of the table is tried (views, Bitbucket's issue slug, `work_items`); on an unknown host, the row of the given service, if the service is in the table. A word that is not in the table (`jira`) gets only the 0038 rule.
   - **A given `--service` always decides the service.** Recognising a self-hosted forge by its path applies only on an unknown host with no `--service`.
   - **Hosts new to the table** (`gitea.com`, `gitee.com`, `dev.azure.com`, `*.visualstudio.com`, SourceHut, Gerrit, Launchpad and Pagure hosts) apply only their row: a `--service` other than their own or `web` fails with "`<host>` is a `<service>` host, not `<word>`". A link stored earlier on one of them with another service still reads back as it is; linking that URL again with the same arguments fails (Consequences).
   - **Views of an item are the item.** Segments after the id (`/files`, `/commits`, `/checks`, `/diffs`, `/overview`, Bitbucket's issue slug), the query (Azure's `?_a=files`) and the fragment are ignored, as the user, the port and a trailing `/` already are.
   - **One canonical host per forge**, as 0038 point 2 asked: `<org>.visualstudio.com/[DefaultCollection/]<project>/…` is `dev.azure.com/<org>/<project>/…`, and an Azure DevOps Server's collection prefix (`/tfs/<collection>`) is kept as part of the org. `launchpad.net` is the canonical host of merge proposals as well as bugs, and `<name>-review.googlesource.com` is `<name>.googlesource.com`, the clone host. Ids that are unique beyond a repo name the narrower source they are unique in: an Azure work item's source is its org, and a Launchpad bug's is the bare host (`launchpad:launchpad.net`), since its number is global and the same bug is reached through any of its projects.
   - **A self-hosted forge is recognised by a path only it has**, with no `--service`: `/projects/<P>/repos/<r>/pull-requests/<n>` is `bitbucketserver`, `/_git/<r>/pullrequest/<n>` and `/_workitems/edit/<n>` are `azure`, `/-/merge_requests/<n>` and `/-/issues/<n>` are `gitlab`, `/c/<project…>/+/<n>` is `gerrit`. The paths that several forges share (`/issues/<n>`, `/pull/<n>`, `/pulls/<n>`) still need `--service` on an unknown host (GitHub Enterprise, a self-hosted Forgejo, Gitea or GitLab without the `/-/`), and fail as today, saying to pass `--service <forge>` or `--service web`.
   - A known forge's URL that names no item (`https://github.com/acme/app/releases`) still fails, unless given `--service web`.
   - The list grows with a row in the table of `nudo-core/src/remote/forges.rs`, with tests, and no migration. A forge's sync, when one is written, has its own ADR as before.
2. **Any other web URL is a web link** (amends 0038 points 2 and 3). An `http` or `https` URL that passes [0032](0032-tui-links-as-osc-8-hyperlinks.md)'s rule and is not a forge item by point 1 is linked with `kind` `link` (a new `LinkKind::Link`). Its identity is built from the URL after `validate_url`: dropped are the scheme, the user, the fragment, ports 80 and 443, a bare `?` and every trailing `/` of the path; the host is lowercased; the path's case and the query are kept as they come (trackers like Bugzilla name the item in the query); any other port is kept, written `:<port>` (two ports on one host are two services). `source` is `web:<host>[:<port>]`; `remote_id` is `<host>[:<port>]<path>[?<query>]`, or just `<host>[:<port>]` when the path is empty. `--service web` asks for a web link on any host, including a known forge's (a wiki page or a release, which names no item).

   | URL | source | remote_id | reference |
   |---|---|---|---|
   | `https://acme.atlassian.net/browse/CB-6015` | `web:acme.atlassian.net` | `acme.atlassian.net/browse/CB-6015` | `CB-6015` |
   | `https://Bugzilla.Example.org/show_bug.cgi?id=123#c4` | `web:bugzilla.example.org` | `bugzilla.example.org/show_bug.cgi?id=123` | `show_bug.cgi?id=123` |
   | `http://bot@CI.example.com:8080/job/Build/42/` | `web:ci.example.com:8080` | `ci.example.com:8080/job/Build/42` | `42` |
   | `https://docs.example.com:443/?` | `web:docs.example.com` | `docs.example.com` | `docs.example.com` |

3. **A web link has no remote behind it.** Its `state` stays `''`, no sync reads it, and its source is never registered in `project_remotes`: `--new-remote` on it changes nothing (as on a source already registered, 0039 point 1). Recognising a tracker later (a Jira sync, say) is a service of its own with its own ADR, and the links already stored as web links are left as they are.
4. **Several tasks can link the same item; one task links it once** (replaces 0038 points 1, 4's last sentence and 5, and 0039 point 2). A new migration replaces the unique index:

   ```sql
   DROP INDEX task_links_by_remote;
   CREATE UNIQUE INDEX task_links_by_task_and_remote
       ON task_links (task_id, source, kind, remote_id);
   CREATE INDEX task_links_by_remote ON task_links (source, kind, remote_id);
   ```

   - Linking an item that the task already has gives back its link, unchanged (`200`), as 0039 said.
   - Linking an item that the task had and detached reuses that row, as 0038 point 5 said, but only for that same task: another task's tombstone is never taken over.
   - Linking an item that other tasks hold creates a new row (`201`). `link_taken` is no longer answered: `Error::LinkTaken` and its code go. A client that still knows the code changes nothing, since it never arrives.
5. **A tombstone is per task.** Detaching a link stops that task from following the item, and leaves the other tasks' links alone. A sync imports an item as a new task only if no row of any task names it, live or detached, so a detached link still keeps the item from being imported again.
6. **A sync applies an event to every live link of the item** (amends 0038 point 6). `Store::apply_remote_state` changes now, to update every live row of the item. Each row records the state and `state_at` of the event, and each task then follows the rule of point 6 on its own links: one task may complete while another, with an open pull request besides, does not. `completed_task_at` stays per row, so reopening one task never depends on another.
7. **Finding by URL answers every task** (amends 0038 point 10). A new route, `GET /links/tasks?url=…[&service=…]`, answers the tasks with a live link to the item, deleted or not, as a list: `[]` when there is none, never `404`. `GET /links` stays for clients that predate it, answering the task of the oldest live link, or `404`. `API_VERSION` goes up by one, and `nudo remote find` needs that level (refusing with `server_too_old`, [0051](0051-nudod-publishes-an-api-version.md)) and calls the new route.
8. **The CLI.** `nudo remote find <URL>` prints every task, one per line, and its `--json` is an array of tasks (it was one task, or a `not_found` error). `nudo remote add` prints, after a link it created, the other tasks that link the same item, as a note and not an error; it always asks for them with the route of point 7. Its `--json` is unchanged (the link). The help of the group becomes "links of a task to issues, pull requests and web pages", in the clap doc comments of the commands, and the error for an unknown host, which stays in `nudo-core` (nudod has no Fluent), lists the known forges.
9. **The detail's short reference** (amends 0046 point 1). `item_reference` takes the link (its source, kind and URL), since on an unknown host only the stored source tells a forge item from a web link. A forge item keeps `<marker>/<id>` with the marker as the forge writes it (`pull/12`, `pull-requests/4`, `pullrequest/33698`, `merge_requests/3`, `pull-request/5`), except where the forge's own marker would read badly: an Azure work item is `workitems/<n>`, a Gerrit change `c/<n>`, a Launchpad bug `+bug/<n>` and merge proposal `+merge/<n>`, a SourceHut ticket `todo/<n>` and patchset `patches/<n>`. A web link shows the last non-empty segment of its path, followed by the query if it has one: `CB-6015` for a Jira ticket, `show_bug.cgi?id=123` for Bugzilla; the host when the path is empty. It is still an OSC 8 hyperlink to the URL. A web link shows no state, and it stays out of the detail's warning that the links disagree with the task, whose rule needs every link's state known: a web link's is always unknown.

## Consequences

- An agent links whatever it has, a ticket or a pull request of any forge, with `nudo remote add <task> <url>`, no flag and no error to handle, and every task of a ticket can have it. Grooming and the factory record the ticket and the pull request as links instead of in the notes, and `nudo remote find <url>` lists the tasks that work on an item. For the person, the detail shows `CB-6015` and `pullrequest/33698` as links, and the notes are left for context.
- A forge item reached through any of its views (a pull request's files tab, a Bitbucket issue with its slug) is the same link.
- A web item under two different URLs is not recognised as one: a Jira ticket opened from a board (`…/boards/1?selectedIssue=CB-6015`) is not the same web link as `…/browse/CB-6015`. Nothing worse than today, when such links are only text in the notes. URLs that differ only in the fragment are one web link, which a hash-routed app would not want.
- Two tasks with the same item are no longer prevented, only reported by `nudo remote add`. A task created twice for one issue by mistake has to be noticed by that note or by `find`.
- A source is registered for a project when its repo is a key of the project (0039 point 1). Project keys do not yet normalize the remotes of every forge in this list: a repo cloned over SSH has the key `ssh.dev.azure.com/v3/acme/app/mobile`, so an Azure pull request's source (`dev.azure.com/acme/app/mobile`) does not match it and is only registered with `--new-remote`. Normalizing project keys changes the identity of existing projects ([0010](0010-project-identity-from-repo-root-and-remote.md), [0023](0023-identify-a-repo-by-all-its-remotes.md), [0071](0071-a-project-follows-a-repo-whose-remote-changes.md)) and has its own record.
- Reading tasks is unchanged: the links of all listed tasks still come in one query.
- Agent skills that handle `link_taken` drop it once the server has this record.
- A newly known host refuses a `--service` that contradicts it. A link stored earlier on such a host with another service reads back as it is, but linking its URL again with the same arguments fails.
- The migration is `V13__links_shared_by_tasks.sql`, and its hash goes in `MIGRATIONS` (`nudo-cli/tests/architecture/migrations.rs`). The Dart wire types are regenerated for `LinkKind::Link` ([0067](0067-the-dart-wire-types-are-generated-from-nudo-core.md)); an older client reads `link` as `unknown`.
- Links already stored keep their identity: every URL 0038 accepted parses to the same `source`, `kind` and `remote_id`, which a test checks.

## Alternatives considered

- **A parser per tracker (Jira, Linear, YouTrack…).** Each with its own form of URL, and no end to the list. Parsing pays for a service a sync can read, so a tracker's parser comes with its sync.
- **Web links for forges too, and parsing only when a sync arrives.** Fewer path shapes now, but the links stored before the sync would be web links, unknown to it, and an Azure pull request would read as `33698` with no kind. The list of forges is short and stable, and their identity is what a sync will need.
- **Configurable autolinks**, as GitHub's: a template like `CB-<num>` → `https://acme.atlassian.net/browse/CB-<num>` per project. Better references and `nudo remote add <task> CB-6015`, but every project has to configure them. It can come on top of web links later.
- **The whole URL as the identity, with no normalization.** `http` and `https`, a trailing slash or a fragment would make two links of one item.
- **Dropping the query from a web link's identity.** Would make every Bugzilla bug, and every tracker that names items in the query, one single link.
- **Keeping one task per item, with `--force` to share it.** Makes the normal case of a split ticket a special one, and agents would pass `--force` every time.
- **Item state in a table of its own** (`remote_items`, with links pointing at it). The right shape if items gain more fields than their state; for now an event updating every row of the item is one statement, and the rows stay as 0038 built them.
- **Changing `GET /links` to answer a list.** An older `nudo` against a newer server would fail to read it, with no level to tell it why.
