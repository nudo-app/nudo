# 0026. Full reloads, with SSE events as notices

- Status: Accepted; amends [0022](0022-tui-worker-thread-without-optimistic-updates.md); amended by [0100](0100-adding-a-comment-announces-a-comment-added-event.md)
- Date: 2026-11-09

## Context

The TUI keeps its data in step with the server through a protocol that no document described. On `arch` at `5a31add` it works like this:

- **After every write** the TUI drops the `Task` or `Project` that nudod returns and reloads everything (`Load::run` in `tui/job.rs`). That means the inbox if it is missing, the projects with their counts, the open tasks and those completed since yesterday, the count of older completed tasks, a page of them while the Completed section shows, and this machine's paths.
- **Every SSE event** carries the whole `Task`, but `parse_event` (`tui/live.rs`) keeps only `{id, project_id, kind}` for the highlight. The event loop then reloads again, at most once every 300 ms (`RELOAD_DEBOUNCE` in `tui/mod.rs`). Project events and resyncs reload without saying what changed.
- **Bookkeeping in five places** keeps one write from causing two reloads, and highlights only other clients' changes:
  - `App` (`tui/app.rs`): `own_writes` and `confirmed_writes`, each kept for 5 s (`OWN_WRITE_FOR`); `pending_changes`; `apply_changes_before`.
  - `tui/worker.rs`: `ReloadInFlight { changes, outdated, skipped, .. }` and `Worker::reload_includes`. `reload_includes` decides whether the reload in flight already shows the write behind an event. It does so only for the first event of each task, and only if the write ended before the reload began.
  - `tui/job.rs`: `PendingWrite.written`, `Outcome.written` and `written_by`, which tell `finish` which task to note as written. Next to them are `PendingWrite`'s restore data and `AfterLoad`.
  - `InputQueue` (`tui/worker.rs`): it holds the keys that may write until the write before them and its reload have ended.
  - The event loop (`tui/mod.rs`): `dirty`, `last_reload`, and the resets of `last_reload` after commands, so that a notice does not reload right behind a write's own reload.
- `Worker` has 8 `bool`s and 5 `Option`s, and no type says which combinations are valid. Its tests, `tui/tests/worker.rs`, are the longest file in the repo at 2,038 lines.
- **The time windows are guesses.**
  - A change that another client makes to a task this TUI wrote less than 5 s before is not highlighted.
  - An own event that arrives after the reload behind its write has ended costs one more reload.
  - An own event that arrives more than 5 s after the write is highlighted as someone else's.

The audit of 2026-11-09 (commit `4485354`, finding P1.2) first proposed a normalized client cache: apply the `Task` in each response and event instead of reloading. The audit's next version, checked against the sources below, and an independent review rejected it, because updating sorted lists and counts by hand duplicates the backend's logic. The measurements also remove the reason for it: a full reload takes tens of milliseconds on the server, even with 5,000 tasks (see [Measurements](#measurements)).

## Decision

### 1. Keep the full reload

The TUI reloads everything after every write and after SSE notices. It never applies anything from a response or an event to its data. What the server computes stays on the server only: positions, the order of the projects ([0024](0024-projects-ordered-most-used-first.md)) and their open and overdue counts. The TUI only arranges what a reload brings into views and sections.

### 2. Every SSE event is a notice

- Any event marks the data stale. The reload waits for 300 ms with no new notice, a trailing debounce. It also comes at most 1 s after the first notice that no reload has handled yet, so an agent that writes without pause cannot keep the screen stale.
  - `RELOAD_DEBOUNCE = 300 ms` stays, and `RELOAD_CAP = 1 s` is new.
  - A burst of ten events gives one reload. Today's rule reloads at once, unless a reload began less than 300 ms before, and once more 300 ms later, so the same burst gives two.
- The event loop wakes up at the reload's deadline. It does not wait for the next key or poll.
- A task event still yields `{id, project_id, kind}`. It is used only to highlight the row and for the footer's "changed in …" counts.
- The day change and opening a followed project still reload at once.

### 3. Reload generations

- The worker keeps one counter. Sending a reload takes the next number. So does sending a write, because a write makes any reload in flight stale.
- A reload answer is applied only if two things hold: its number is still the latest, and its `Load` still matches what the app needs. The second is today's check for a change of view or page. Otherwise the answer is dropped and another reload is wanted.
- A change announced by another client is tagged with the number the next reload will take, which is the first reload sure to show it. A reload that lands applies the highlights tagged with its number or lower and keeps the rest.
- The counter is local to the TUI and never goes on the wire.
- It replaces `ReloadInFlight.outdated`, `ReloadInFlight.changes`, `ReloadInFlight.skipped`, `Worker::reload_includes` and `App::apply_changes_before`.

### 4. Own writes are recognised by a session id

- Each `nudo` process picks a random UUID when it starts. This is the *session*: one TUI run, or one CLI command. It is unrelated to the per-device login sessions of [0012](0012-multi-user-within-an-instance.md).
- `client.rs` sends it on every request in a `Nudo-Session-Id` header. It is added in `Client::prepare`, the one place that already adds `Authorization`. The name has no `X-` prefix ([RFC 6648](https://www.rfc-editor.org/rfc/rfc6648)).
- nudod echoes it as an optional top-level `session_id` in the `data` of the events that the request caused:

  ```text
  event: task_updated
  data: {"type":"task_updated","task":{…},"session_id":"019a…"}
  ```

- In `nudo_core::api` it is an `Option<Uuid>` with `#[serde(default)]`, left out of the JSON when absent.
  - It is absent when the request sent no header, or one that is not a UUID. A malformed header is ignored, never rejected.
  - `Resync` never carries one.
- The TUI compares each event's `session_id` with its own. That is one `Uuid`, with no set and no time window.
- The session id is not a credential. A client that sends someone else's id only makes that client skip the highlight of its writes. It grants nothing.

### 5. Own events neither reload nor highlight

- The reload that follows an own write starts after the write's response, and nudod answers only once the store has committed the write. That reload therefore shows the write, and the write's event brings nothing new, whenever it arrives.
- nudod emits each event after the commit (the `state.emit` calls in the handlers of `nudod/src/lib.rs`). So a reload sent after a foreign event has arrived shows that change.
- These two orderings, commit before respond and commit before emit, are what the protocol relies on. Today the handlers also emit before they respond. Nothing here depends on that order.
- This also removes the duplicate reload that `reload_includes()` exists to avoid, and the `last_reload` resets after commands.
- If the reload after an own write fails, the worker asks for one more reload, once. Today the skipped own event does that job (`self.wanted |= !reload.skipped.is_empty()` in `Worker::loaded`). Without the retry, the screen would stay behind the write until the next notice.
- **One case is accepted as a gap.** A write may get no answer within the client's 10 s timeout and still commit after the reload that follows it has read. Today the event of such a write still reloads, because `reload_includes` counts only confirmed writes. From now on it is dropped like any own event, so the screen shows the write at the next notice, reconnection or `r`. The footer already says that the save got no answer and may or may not have reached the server (`tui-write-no-answer`).

### 6. With a server that does not echo `session_id`, every event is foreign

An event without `session_id` is taken as another client's.

- With a new server this is the only correct rule: a write from an old CLI, from `curl` or from another client without the header really is foreign.
- With an older nudod, every event is foreign: one still on `main`, or a local one started before an upgrade. The cost is cosmetic, and it lasts until that server is upgraded:
  - own changes are highlighted for 5 s;
  - an own delete, or a move out of the list, can show "changed in …" in the footer;
  - every write costs one more reload, debounced.

### 7. What goes and what stays

| Place | Goes | Stays | Instead |
|---|---|---|---|
| `App` | `own_writes`, `confirmed_writes`, `OWN_WRITE_FOR`, `note_own_write`, `note_confirmed_write`, `wrote_before`, `has_pending_change`, `pending_changes()`, `apply_changes_before`, the own-write skip in `apply_changes` | `pending_changes`, each tagged with a generation; `highlights`; the footer counts (`OffscreenChanges`) | Session id (4, 5); generation tags (3) |
| `tui/worker.rs` | `ReloadInFlight.changes`, `ReloadInFlight.outdated`, `ReloadInFlight.started`, `ReloadInFlight.skipped`, `Worker::reload_includes` | `ReloadInFlight.load` and the view check; coalescing (one reload on its way, one more wanted) | Generation counter (3); one retry after a failed post-write reload (5) |
| `tui/job.rs` | `PendingWrite.written`, `Outcome.written`, `written_by`, the `note_*` calls in `finish` | The rest of `PendingWrite` (add input, undo entry, reorder to restore), `Outcome`, `AfterLoad` | Session id (4) |
| `InputQueue` | Nothing | All of it: each key reads the state the previous one left ([0022](0022-tui-worker-thread-without-optimistic-updates.md)) | |
| Event loop | `last_reload` and its resets after commands and on the day change; `Drained.commands`, whose only use is that reset; the leading-edge throttle | `RELOAD_DEBOUNCE`; "a notice is waiting" | First and last pending notice, with `RELOAD_CAP` (2) |

### 8. `J`/`K` stay optimistic

[0019](0019-manual-order-with-server-computed-positions.md) is unchanged: the task moves on screen at once, and the new place is saved as one write once the keys stop.

- As a plain write, each press would wait in `InputQueue` for its write and its reload. That is one write plus four reload requests, five round trips in a row.
- Measured below, that comes to about 25 ms a press with 5,000 tasks locally, and about 320 ms with 50 ms added to every request (`nudod --delay 0.05`).
- A held key repeats every 30 ms on the machine measured (`defaults read -g KeyRepeat` gives 2). With any remote latency, a held `J` would keep moving the task long after the key is released.
- The audit asked for a measurement against the real server over Tailscale before deciding. That run had no access to it, so [Measurements](#measurements) gives the way to take it.
- Changing this takes a new ADR.

## Consequences

- **It replaces the "Own writes" rule of [0022](0022-tui-worker-thread-without-optimistic-updates.md).** The rest of 0022 stands: one worker thread, `InputQueue`, and no optimistic updates.
- **The wire change is additive:** a request header, and an optional event field with `#[serde(default)]`. No migration.
  - An old client ignores the field, because `Event` has no `deny_unknown_fields`, and keeps its own heuristics.
  - An old server is covered by point 6.
- **Not implemented yet.** #418 (T16) implements it:
  - it removes the bookkeeping as in the table;
  - it adds the generations, the trailing debounce and the session id, with their tests.
  - Until then the code works as described in Context, and ARCHITECTURE.md says so.
- **#419 (T17)** reshapes `Worker` into a state machine afterwards, with fewer fields to model: `ReloadInFlight` keeps only its `Load` and its generation.
- **#407 (T06)** renamed `Flight` to `ReloadInFlight`, `covers()` to `reload_includes()`, `Sent` to `PendingWrite`, `Turns`/`Taken` to `InputQueue`/`Drained` and `Elsewhere` to `OffscreenChanges` before #418 landed. This record uses the new names. #418 deletes `reload_includes()` and most of `ReloadInFlight`.
- **The Flutter apps** ([0020](0020-flutter-for-desktop-and-mobile.md)) follow the same contract with their own client: one id per app run, sent on every request.
- **A full reload is four requests, five with the Completed page, not one snapshot.** A write that lands between them can leave the screen briefly inconsistent. Its event brings another reload, so the screen converges.
- **Not every write emits an event.** `POST /projects/resolve` can create a project and `GET /projects/inbox` creates the inbox, both without one. Other clients see them at their next reload. That is outside this decision.
- **The cost of a reload grows with the open and recently completed tasks.** At 5,000 tasks the task list is 129 KB gzip and 1.25 MB of JSON. The client's time to parse it was not measured.

## Alternatives considered

- **A normalized client cache**, applying the `Task` from each response and event to the local lists.
  - Rejected. The client would duplicate what the server computes:
    - the position of a new or moved task, and the renumbering when the gap runs out ([0019](0019-manual-order-with-server-computed-positions.md));
    - the order of the projects ([0024](0024-projects-ordered-most-used-first.md)) and their open and overdue counts.
  - The events are not enough to do it, either. A move, a delete and a restore take the subtasks along, but the event names only the parent. A renumbering is not announced at all (see the comment on `reorder_task` in `nudod/src/lib.rs`).
  - It would also need reconciliation and rollback when a write fails or events cross.
  - Fowler calls this event-carried state transfer, as opposed to event notification.
  - The TanStack Query docs describe both ways, refetching and writing the response into the cache. TkDodo, one of its maintainers, prefers to refetch.
  - Replicache's poke-then-pull has the same shape as this decision.
  - Revisit it only if remote reload latency becomes a measured problem.
- **A `request_id` per write**, the audit's proposal.
  - The TUI would need a set of recent ids with eviction.
  - Every write method of `client.rs`, or a builder, would have to carry the id.
  - It answers the same question, "did I write this?", with more state. The session id needs one value per process and no plumbing.
- **A time window as the fallback for old servers.** It keeps the very code this decision removes, for a temporary version skew. Detecting the server version through `/health` was set aside too: more machinery for the same skew.
- **Today's leading-edge throttle.** A burst costs two reloads, and an agent that writes continuously causes a reload every 300 ms. The trailing debounce costs one reload per burst, and at most one a second under a continuous stream. The price is 300 ms more before another client's change shows.
- **`J`/`K` as plain writes**, one per press, dropping the optimistic reorder (about 250 lines). Rejected for now; see point 8.

## Measurements

**Audit (2026-11-09, commit `4485354`):**
- a full reload takes 46 ms on the server with 5,000 tasks;
- the payload is 36 KB gzip with 1,000 tasks;
- a `PATCH` takes about 1 ms.

**Re-run for this record:**
- **Setup:**
  - `nudod` release build at `5a31add`, on an Apple M1, over loopback;
  - a throwaway database, with no backups and no config file;
  - `curl` with `Accept-Encoding: gzip`, the same encoding `nudo` asks for;
  - the median `time_total` of 10 runs after one warm-up.
- **Data:**
  - 12 projects and the inbox;
  - 40 % of the tasks completed at random times over the last 90 days;
  - 10 % subtasks;
  - 30 % with a few lines of notes;
  - 35 % with a due date between 20 days ago and 40 days ahead.
- **Requests:** the ones `Load::run` makes in the default view, without the Completed page.

| Request | 1,000 tasks (627 open) | 5,000 tasks (3,043 open) | 5,000, `--delay 0.05` |
|---|---|---|---|
| `GET /projects?today=…` | 1.3 ms | 3.7 ms | 66 ms |
| `GET /tasks?status=all&completed_since=…` | 4.0 ms, 25.9 KB gzip (256 KB raw) | 17.9 ms, 129 KB gzip (1.25 MB raw) | 81 ms |
| `GET /tasks/count?status=completed&completed_before=…` | 0.7 ms | 0.9 ms | 58 ms |
| `GET /projects/paths?machine=…` | 0.7 ms | 0.6 ms | 58 ms |
| **Reload, 4 requests in a row** | **6.6 ms, 26.9 KB gzip** | **23.2 ms, 130 KB gzip** | **263 ms** |
| Completed page (`limit=100`), only while it shows | 1.5 ms, 5.5 KB gzip | 2.1 ms, 5.7 KB gzip | 62 ms |
| `POST /tasks/{id}/reorder` | 0.8 ms | 1.2 ms | 59 ms |
| `PATCH /tasks/{id}` | 0.8 ms | 0.8 ms | 57 ms |

Both sets are kept, and both say the same thing: a reload costs tens of milliseconds on the server, and a write about one.

- At 5,000 tasks this reload takes half the audit's 46 ms, and at 1,000 the payload is 27 KB instead of 36 KB.
- The audit's machine, build and data were not recorded. The size depends mostly on the amount of notes and on the share of open tasks, since the reload leaves out tasks completed before yesterday.

**Against a real server**, with this machine's `nudo` settings and without writing anything:

- One `J`/`K` press as a plain write would cost about five round trips plus the server times above.
- The round trip is the median of `GET /health`:

  ```sh
  for i in $(seq 10); do
    curl -s -o /dev/null -w '%{time_total}\n' "$NUDO_SERVER/health"
  done | sort -n | sed -n 5p
  ```

- The reload requests can be timed the same way. Add `-H "Authorization: Bearer $NUDO_TOKEN" -H 'Accept-Encoding: gzip'` and use the paths in the table.

## Sources

- Martin Fowler, ["What do you mean by "Event-Driven"?"](https://martinfowler.com/articles/201701-event-driven.html) (2017): event notification as opposed to event-carried state transfer.
- TkDodo, ["Using WebSockets with React Query"](https://tkdodo.eu/blog/using-web-sockets-with-react-query): "so I'd personally rather stick to query invalidation."
- TkDodo, ["Mastering Mutations in React Query"](https://tkdodo.eu/blog/mastering-mutations-in-react-query): "I personally think that most of the time, invalidation should be preferred."
- TanStack Query docs: ["Invalidations from Mutations"](https://tanstack.com/query/latest/docs/framework/react/guides/invalidations-from-mutations) and ["Updates from Mutation Responses"](https://tanstack.com/query/latest/docs/framework/react/guides/updates-from-mutation-responses).
- Replicache, ["How Replicache Works"](https://doc.replicache.dev/concepts/how-it-works): "A poke is a contentless hint delivered over pubsub to all relevant Replicaches that they should pull."
- [RFC 6648](https://www.rfc-editor.org/rfc/rfc6648), "Deprecating the "X-" Prefix and Similar Constructs in Application Protocols".
