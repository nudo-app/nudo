# 0039. Remote links: when a source is registered, linking twice is a no-op, and one entry per link

- Status: Accepted, amended by [0046](0046-the-detail-shows-remote-links-as-short-references.md) and [0094](0094-remote-links-known-forges-any-url-shared-by-tasks.md); amends [0038](0038-remote-links-named-by-the-forge.md)
- Date: 2026-11-15

## Context

A council of agents groomed the build of [0038](0038-remote-links-named-by-the-forge.md) on 2026-11-15 (MiniMax, Opus, Gemini and Step, with Claude moderating; issue #552, nudo task 44862a). Checked against the code, three of its points leave a question open:

- **Point 4** says which sources are accepted and which are registered, but not what happens to a new source that is neither a key of the task's project nor asked for with `--new-remote`, nor what `--new-remote` does on a source that is already registered. Projects are created on their own when a repo is resolved (`insert_project` in `store/projects.rs`, called from `store/resolve.rs`), so a repo that belongs to another project is the normal case, and registering a source means "a sync imports here".
- **Point 5** says that linking an item a live task already holds fails, but agents repeat commands, and a second `nudo remote add` with the same task and URL would fail for no reason.
- **Point 12** says "one line per link", but a remote title may be longer than the detail is wide, and every other value of the detail wraps.

Accepted records are immutable except for their `Status` line, so these clarifications go in a record of their own.

## Decision

1. **Linking never fails because of the source's project** (amends point 4). When a link is added:
   - a source already in `project_remotes` is accepted as it is. `--new-remote` on it changes nothing, since `source` is the primary key and the row already names its project;
   - a new source is registered **for the task's project** only if its `<host>/<owner>/<repo>` is a key of that project (`project_by_any_key`), or if `--new-remote` is given;
   - in any other case the link is created and **nothing is registered**. A source is never registered for a project other than the task's: that decision has to be asked for from that project.

2. **Linking an item twice to the same task returns the existing link** (amends point 5). Linking an item that **another** live task holds still fails with that task (`409 link_taken`). Linking it again to the **same** task answers `200` with the link it already has, unchanged, because agents repeat the command. The source is still registered by point 1, so a repeated command with `--new-remote` does what the first one did not.

3. **Each link is one entry of the detail's fields** (amends point 12). A long title wraps like the other values of the detail, and each row it takes is its own OSC 8 piece of the same hyperlink.

## Consequences

- A task can link an issue of any repo, and only the repos of the task's own project, or the ones asked for, are imported by a sync.
- `nudo remote add` is idempotent for the same task, so an agent may run it again after a failure without checking first.
- The TUI places one hyperlink piece per wrapped row, as it already does for the links in the notes.
- Not built yet as of 2026-11-15, as 0038.

## Alternatives considered

- **Failing when the source belongs to another project.** Breaks the normal case of a bug in a dependency, which 0038 point 4 already rules out.
- **Registering the source for the project that has its repo as a key.** Would make a link from one project decide what another project imports.
- **`--new-remote` moving an already registered source to the task's project.** The same: one project would take a source away from another without being asked.
- **Failing on a second link to the same task.** Makes agents check before every `add`, for nothing.
- **Truncating a long title to one row.** Hides the title, while every other value of the detail wraps.
