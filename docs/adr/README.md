# Architecture decision records

An architecture decision record (ADR) holds one decision: what was decided, why, what follows from it and what was set aside. The records are kept forever, so the reasons behind the code stay readable after the code changes.

How the system looks today is in [ARCHITECTURE.md](../../ARCHITECTURE.md). The roadmap is in [ROADMAP.md](../../ROADMAP.md).

## Rules

- **When to write one.** Only if the architecture (layers, processes, sync, who writes), a data format or a schema, the API or the protocol, distribution or the licence changes, or if there is a discarded alternative someone could propose again. UI tweaks, texts, colours and minor behaviours carry their rationale in the commit or the PR, not in an ADR.
- **One decision per file**: `YYYY-MM-DD-kebab-title.md`, named by the date of the decision and without a number. Two records of the same day sort by title. Cite one by its file name without `.md`. The 97 records of 0001–0177 that remain keep their `NNNN-kebab-title.md` names; they are not renamed, consolidated or archived. The other 80 were removed because they were below the bar (see [the decision](2026-12-17-adrs-below-the-bar-are-pruned.md), which says how to recover them). See also [the naming decision](2026-12-16-adrs-are-named-by-date-and-written-only-for-lasting-decisions.md).
- **The index below is frozen** as the history of the numbered records that remain: new records do not add a row to it. What is current is the `Status` line of each file; list the new ones with `ls docs/adr` (dates sort after numbers).
- **Date** is the day the decision was taken, not the day it was written down.
- **Immutable once accepted.** Only the `Status` line of an accepted record may change. A correction or a reversal is a new record.
  - One exception, on 2026-12-13, before the repository went public: personal details of the author's setup (home paths, host names and ports, first- and second-person notes) were removed from 0001, 0002, 0007, 0034, 0038 and 0124 without a new record. No decision changed.
  - One exception, on 2026-12-17: the 80 numbered records that did not meet the bar were removed, and in the records that stay a mention of a removed one was dropped from `Status` and a link to it became plain text, "NNNN (pruned)". See [the decision](2026-12-17-adrs-below-the-bar-are-pruned.md).
- **Superseding** (golden path UC6 in [ARCHITECTURE.md](../../ARCHITECTURE.md#golden-paths)): write the new record first. If it replaces an older one, set the old one's status to `Superseded by [<record>](…)` and do not delete it. If it changes only part of it, use `Amended by [<record>](…)`. Then update ARCHITECTURE.md, which is mandatory when a record amends or supersedes another (the current state is read there, not in the chain), then the code, and, if it can be mechanised, a test that pins the new rule.
- **Do not invent the reasons.** If a section has nothing to say, write "Not recorded at the time."
- A decision that is accepted but not built yet keeps `Accepted` and says so under Consequences.
- Records 0001–0025 were moved out of PLAN.md on 2026-11-09. Notes added during the move are marked `Note (2026-11-09, moved from PLAN.md): …`.

## Template

```markdown
# Title

- Status: Accepted
- Date: YYYY-MM-DD

## Context

What forces the decision: the problem, the constraints, what exists.

## Decision

What was decided, in the active voice.

## Consequences

What follows, good and bad, including what is not built yet.

## Alternatives considered

- The option, and why it was set aside.
```

## Index

Frozen: this is the history of the numbered records that remain of 0001–0177 (the pruned ones have no row). Records named by date are not listed here.

| # | Decision | Date | Status |
|---|---|---|---|
| [0001](0001-central-server-with-offline-outbox.md) | Central server with an offline outbox | 2026-10-19 | Accepted (outbox not implemented), amended by 0068 |
| [0002](0002-rust-for-server-and-cli.md) | Rust for the server and the CLI | 2026-10-19 | Accepted |
| [0003](0003-tauri-for-the-apps.md) | Tauri for the desktop and mobile apps | 2026-10-19 | Superseded by 0020 |
| [0004](0004-linux-and-docker-reference-server.md) | Linux and Docker for the reference server | 2026-10-19 | Accepted |
| [0005](0005-litestream-snapshots-and-restore-test.md) | Litestream, daily snapshots and a weekly restore test | 2026-10-19 | Superseded by 0006 |
| [0006](0006-configurable-backups.md) | Configurable backups | 2026-10-19 | Superseded by 0007 |
| [0007](0007-backups-on-change-to-a-folder.md) | Backups on change, to a folder | 2026-10-19 | Accepted, amended by 0064 |
| [0008](0008-tui-before-desktop-app.md) | A TUI before the desktop app | 2026-10-19 | Accepted |
| [0009](0009-local-mode-autostarts-nudod.md) | Local mode starts nudod on demand | 2026-10-19 | Accepted |
| [0010](0010-project-identity-from-repo-root-and-remote.md) | Project identity from the repo root and its remote | 2026-10-19 | Accepted, amended by 0023 and 0095 |
| [0011](0011-directory-projects-need-nudo-init.md) | Directories without git become projects with nudo init | 2026-10-19 | Accepted; nesting rule superseded by 0017 |
| [0012](0012-multi-user-within-an-instance.md) | Multi-user within an instance | 2026-10-20 | Accepted (not implemented), amended by 0048; refined by 0049 |
| [0013](0013-push-notifications-through-own-gateway.md) | Push notifications through our own gateway | 2026-10-20 | Accepted (not implemented) |
| [0014](0014-moved-projects-repaired-with-nudo-link.md) | Moved projects are repaired with nudo link | 2026-10-31 | Accepted, amended by 0071 |
| [0015](0015-second-machine-link-adds-a-path.md) | On another machine, nudo link adds a path | 2026-11-01 | Accepted |
| [0016](0016-project-delete-is-permanent-and-tui-only.md) | Deleting a project is permanent and only in the TUI | 2026-11-01 | Accepted |
| [0017](0017-nested-directory-projects.md) | Directory projects can be nested | 2026-11-01 | Accepted |
| [0018](0018-shared-api-types-no-client-crate.md) | Shared API types and no nudo-client crate, for now | 2026-11-01 | Accepted; amended by 0101 |
| [0019](0019-manual-order-with-server-computed-positions.md) | Manual order with positions computed by the server | 2026-11-01 | Accepted |
| [0020](0020-flutter-for-desktop-and-mobile.md) | Flutter for desktop and mobile | 2026-11-02 | Accepted (not implemented); amended by 0067 |
| [0021](0021-languages-fluent-slang-none-in-nudod.md) | Languages: Fluent in the terminal, slang in Flutter, none in nudod | 2026-11-02 | Accepted |
| [0022](0022-tui-worker-thread-without-optimistic-updates.md) | The TUI does not block on the server: one worker thread, no optimistic updates | 2026-11-02 | Accepted, amended by 0026 |
| [0023](0023-identify-a-repo-by-all-its-remotes.md) | Identify a repo by all its remotes | 2026-11-02 | Accepted; amends 0010, amended by 0071 and 0095 |
| [0024](0024-projects-ordered-most-used-first.md) | Projects ordered most used first | 2026-11-03 | Accepted |
| [0025](0025-purge-soft-deleted-tasks-after-90-days.md) | nudod purges soft-deleted tasks after 90 days | 2026-11-08 | Accepted |
| [0026](0026-full-reloads-with-sse-notices.md) | Full reloads, with SSE events as notices and own writes known by a session id | 2026-11-09 | Accepted; amends 0022; amended by 0100 |
| [0027](0027-tokenless-nudod-refuses-cross-site-requests.md) | A nudod without a token refuses cross-site and DNS-rebinding requests | 2026-11-09 | Accepted |
| [0028](0028-control-characters-refused-in-text-and-escaped-on-output.md) | Control characters are refused in stored text and escaped on output | 2026-11-09 | Accepted, amended by 0032 |
| [0029](0029-per-project-labels-with-rgb-colors.md) | Labels belong to a project and have an RGB color | 2026-11-10 | Accepted; amended by 0144 |
| [0030](0030-task-comments.md) | Comments travel inside their task and are deleted for good | 2026-11-13 | Accepted, amended by 0031, 0040, 0041 and 0100 |
| [0031](0031-look-up-one-comment.md) | One comment can be looked up by a fragment of its ID | 2026-11-13 | Accepted |
| [0032](0032-tui-links-as-osc-8-hyperlinks.md) | Links in the TUI are OSC 8 hyperlinks | 2026-11-13 | Accepted; amends 0028, amended by 0033 |
| [0033](0033-tui-opens-web-links-on-a-plain-click.md) | The TUI opens web, mail and file links on a plain click | 2026-11-13 | Accepted; amends 0032; amended by 0156 |
| [0034](0034-remote-links-to-items-of-several-remotes.md) | Remote links: a task can be linked to items of several remotes | 2026-11-14 | Superseded by 0038 |
| [0035](0035-tui-role-folders-are-layers.md) | The TUI's role folders are layers | 2026-11-15 | Accepted |
| [0038](0038-remote-links-named-by-the-forge.md) | Remote links: the forge names the repo, and a link keeps the remote's state | 2026-11-14 | Accepted, amended by 0039, 0072 and 0094 |
| [0039](0039-remote-links-registration-idempotence-and-wrapping.md) | Remote links: when a source is registered, linking twice is a no-op, and one entry per link | 2026-11-15 | Accepted, amended by 0094; amends 0038 |
| [0040](0040-a-comment-carries-the-name-of-whoever-writes-it.md) | A comment carries the name of whoever writes it | 2026-11-15 | Accepted; amends 0030 |
| [0041](0041-a-comment-body-can-be-edited.md) | A comment body can be edited | 2026-11-15 | Accepted; amends decision 2 of 0030 |
| [0045](0045-the-tui-colours-come-from-an-embedded-theme.md) | Every colour of the TUI comes from a theme | 2026-11-16 | Accepted, amended by 0132 |
| [0048](0048-devices-pair-with-a-single-use-code.md) | Devices pair with a single-use code | 2026-11-17 | Accepted; amends 0012, amended by 0066 |
| [0049](0049-nudod-speaks-plain-http-behind-a-proxy.md) | nudod speaks plain HTTP behind a proxy | 2026-11-17 | Accepted; refines 0012 |
| [0050](0050-nudod-names-the-client-by-its-trusted-proxies.md) | nudod names the client by its trusted proxies | 2026-11-17 | Accepted; refines 0049, amended by 0057 and 0066 |
| [0051](0051-nudod-publishes-an-api-version.md) | nudod publishes an API version | 2026-11-17 | Accepted |
| [0053](0053-publish-the-image-to-ghcr-with-kaniko.md) | The nudod image is published to ghcr.io on a version tag, built with kaniko | 2026-11-17 | Accepted, amended by 0152 |
| [0054](0054-a-due-date-with-a-time-is-a-local-wall-clock-time.md) | A due date with a time is a local wall-clock time | 2026-11-17 | Accepted |
| [0056](0056-code-blocks-are-highlighted-by-the-language-of-their-fence.md) | Code blocks are highlighted by the language of their fence | 2026-11-19 | Accepted; amends 0045 |
| [0057](0057-the-shutdown-waits-ten-seconds-for-open-connections.md) | The shutdown waits ten seconds for open connections | 2026-11-27 | Accepted; amends 0050 |
| [0059](0059-tasks-depend-on-other-tasks-and-blocked-is-derived.md) | Tasks depend on other tasks, and "blocked" is derived | 2026-11-27 | Accepted |
| [0062](0062-exit-codes-tell-usage-errors-and-partial-failures-apart.md) | Exit codes tell usage errors and partial failures apart | 2026-11-27 | Accepted |
| [0063](0063-invalid-input-carries-a-stable-reason.md) | Invalid input carries a stable reason | 2026-11-27 | Accepted; amends 0021 |
| [0064](0064-a-clean-shutdown-leaves-a-marker-in-the-backup-folder.md) | A clean shutdown leaves a marker in the backup folder | 2026-11-27 | Accepted; amends 0007 |
| [0066](0066-nudo-token-has-at-least-32-characters.md) | `NUDO_TOKEN` has at least 32 characters | 2026-11-27 | Accepted; amends 0048 and 0050 |
| [0067](0067-the-dart-wire-types-are-generated-from-nudo-core.md) | The Dart wire types are generated from `nudo_core` | 2026-11-28 | Accepted; amends 0020 |
| [0068](0068-client-chosen-task-id.md) | The client may choose the id of a new task | 2026-11-28 | Accepted; amends 0001, amended by 0177 |
| [0069](0069-app-stack.md) | The stack of the Flutter app | 2026-11-28 | Accepted; builds on 0020 |
| [0071](0071-a-project-follows-a-repo-whose-remote-changes.md) | A project follows a repo whose remote changes | 2026-11-29 | Accepted; amends 0014 and 0023, amended by 0095 |
| [0072](0072-a-task-has-a-stage.md) | A task has a stage | 2026-12-03 | Accepted; amends 0038; amended by 0081, 0099 and 0112 |
| [0081](0081-the-open-stage-hands-a-task-to-agents.md) | The `open` stage hands a task to agents | 2026-12-06 | Accepted; amends 0072 |
| [0082](0082-the-grooming-stage-is-called-refinement.md) | The grooming stage is called refinement | 2026-12-06 | Accepted; amends 0072 and 0081; amended by 0112 |
| [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) | The TUI writes config.toml from the dashboard | 2026-12-08 | Accepted; amended by 0092 |
| [0088](0088-a-projects-completions-arrive-in-utc-quarter-hours.md) | A project's completions arrive in UTC quarter hours | 2026-12-08 | Accepted |
| [0092](0092-the-tui-changes-its-language-while-it-is-open.md) | The TUI changes its language while it is open | 2026-12-08 | Accepted; amends 0087 |
| [0094](0094-remote-links-known-forges-any-url-shared-by-tasks.md) | Remote links: every known forge, any web URL, and several tasks per item | 2026-12-08 | Accepted, amended by 0104; amends 0038 and 0039 |
| [0095](0095-project-keys-use-the-forges-repo-path.md) | Project keys use the forge's repo path | 2026-12-08 | Accepted; amends 0010, 0023 and 0071 |
| [0099](0099-a-completed-task-keeps-the-stage-it-had.md) | A completed task keeps the stage it had | 2026-12-09 | Accepted; amends 0072; amended by 0112 |
| [0100](0100-adding-a-comment-announces-a-comment-added-event.md) | Adding a comment announces a `comment_added` event | 2026-12-09 | Accepted; amends 0030 and 0026 |
| [0101](0101-nudo-follows-events-through-a-shared-reader.md) | `nudo` follows `/events` through a shared reader | 2026-12-09 | Accepted; amends 0018 |
| [0103](0103-a-question-holds-its-task-in-needs-input.md) | A question holds its task in `needs-input` | 2026-12-09 | Accepted; amends 0030, 0041 and 0072; amended by 0114 and 0136 |
| [0104](0104-a-link-can-have-a-name-shown-instead-of-its-reference.md) | A link can have a name that the detail shows instead of its short reference | 2026-12-09 | Accepted; amends 0094 |
| [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md) | A stage is a free id, `refinement` and `wip` are renamed, and `ci` goes | 2026-12-11 | Accepted; amends 0072, 0082 and 0099 |
| [0114](0114-a-task-with-open-questions-can-lose-its-stage.md) | A task with open questions can lose its stage | 2026-12-11 | Accepted; amends 0103; amended by 0136 |
| [0115](0115-an-edit-of-the-notes-can-require-that-they-did-not-change.md) | An edit of the notes can require that they did not change | 2026-12-11 | Accepted |
| [0116](0116-notes-keep-their-previous-20-versions.md) | Notes keep their previous 20 versions | 2026-12-11 | Accepted |
| [0117](0117-each-stage-is-ordered-by-entry.md) | Each stage of the factory view is ordered by entry | 2026-12-11 | Accepted |
| [0123](0123-every-projects-dashboard-shows-the-stats-of-every-project.md) | Every project's dashboard shows the stats of every project | 2026-12-11 | Accepted; extends 0088 |
| [0124](0124-several-remote-servers-are-kept-each-with-its-own-token.md) | Several remote servers are kept, each with its own token | 2026-12-11 | Accepted; amends 0048 |
| [0126](0126-the-preparing-stage-is-called-planning.md) | The preparing stage is called planning | 2026-12-11 | Accepted; amends 0112 |
| [0132](0132-the-embedded-themes-include-a-catalog-of-twenty.md) | The embedded themes include a catalog of twenty, generated from their sources | 2026-12-12 | Accepted; amends 0045; §6 amended in place |
| [0136](0136-closing-the-last-open-question-sends-the-task-to-open.md) | Closing the last open question sends the task to `open` | 2026-12-12 | Accepted; amends 0103 and 0114 |
| [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md) | A stage's colour can be a tone or a role of the theme | 2026-12-12 | Accepted; amends 0112, 0132 and 0081 |
| [0141](0141-what-the-tui-state-may-ask-the-system.md) | What the TUI's state may ask the system | 2026-12-12 | Accepted; amends 0035 |
| [0144](0144-labels-are-renamed-recoloured-and-deleted-by-id.md) | Labels are renamed, recoloured and deleted by id | 2026-12-12 | Accepted; amends 0029 |
| [0146](0146-six-mixed-stage-tones-between-the-ansi-ones.md) | Six mixed stage tones between the ANSI ones | 2026-12-12 | Accepted; amends 0137 |
| [0152](0152-ci-and-the-image-are-built-on-github-actions.md) | CI and the image are built on GitHub Actions, for amd64 and arm64, with signed provenance | 2026-12-13 | Accepted, amended by 0155 and 0156; amends 0053 |
| [0153](0153-the-schema-restarts-at-v1-before-the-first-release.md) | The schema restarts at V1 before the first release | 2026-12-13 | Accepted; a one-time exception to never editing an applied migration |
| [0154](0154-nudos-licence.md) | nudo's licence: AGPL-3.0-or-later, MPL-2.0 for the app, a CLA and a trademark policy | 2026-12-13 | Accepted, amended by 0155 |
| [0155](0155-distribution-with-cargo-dist-and-crates-io.md) | nudo is distributed with cargo-dist on GitHub Releases and as crates on crates.io | 2026-12-14 | Accepted; amends 0154 and 0152, amended by 0158 |
| [0156](0156-nudo-on-windows.md) | nudo runs on Windows: native paths, `explorer.exe`, a detached daemon and a Windows CI job | 2026-12-14 | Accepted (not implemented); amends 0033 and 0152 |
| [0158](0158-a-homebrew-tap.md) | A Homebrew tap: `nudo-app/homebrew-tap`, updated by the Release workflow with a fine-grained token | 2026-12-14 | Accepted; amends 0155 |
| [0160](0160-the-cli-writes-its-skill-to-disk.md) | The CLI writes its skill to disk on startup | 2026-12-14 | Accepted |
| [0161](0161-the-tui-says-when-a-newer-version-exists.md) | The TUI says when a newer version exists | 2026-12-15 | Accepted, amended by 0167 |
| [0162](0162-release-notes-live-in-the-catalogs-and-show-once-in-the-tui.md) | Release notes live in the catalogs and show once in the TUI | 2026-12-14 | Accepted; amended by 0170 |
| [0166](0166-eighteen-fixed-colour-pairs-in-the-stage-picker.md) | Eighteen fixed colour pairs in the stage picker | 2026-12-15 | Accepted; amends 0146 and 0137 |
| [0167](0167-nudo-upgrade-installs-and-restarts.md) | `nudo upgrade` installs and restarts | 2026-12-15 | Accepted; amends 0161 |
| [0170](0170-the-english-release-notes-are-copied-to-changelog-md-for-the-github-release.md) | The English release notes are copied to CHANGELOG.md for the GitHub Release | 2026-12-15 | Accepted; amends 0162 |
| [0177](0177-the-cli-and-the-tui-retry-for-a-few-seconds-what-did-not-reach-nudod.md) | The CLI and the TUI retry for a few seconds what did not reach nudod | 2026-12-16 | Accepted; amends 0068 |
