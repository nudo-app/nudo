---
name: nudo
description: "Persistent task list of the current repo or directory, managed with the `nudo` CLI. Use when the user wants to add, list, complete, edit or delete their tasks or to-dos («add a task: …», «what's pending here?», «mark … as done», «añade una tarea», «apunta que…», «¿qué tengo pendiente?», «márcala como hecha»), or asks about tasks due today or overdue, or wants the TUI to look different («cambia el tema», «hazme un tema oscuro con naranja», «ponlo más compacto», «use the mono theme», «make the TUI comfortable»). Not for your own in-session plan or todo list."
---

# nudo

nudo keeps the user's tasks anchored to a project: a git repo (any subdirectory belongs to the repo root) or a directory initialized with `nudo init`. Tasks persist across sessions and are shared with the user's own `nudo` CLI and TUI (`nudo tui`).

## Rules

- Use only the `nudo` CLI, always with `--json`. Never touch the database or the HTTP API directly.
- The project comes from the working directory. To act on another one, pass `-C <dir>`, or `--project <name or id>` to `add` and `ls` (the only way for a project with no folder; `nudo projects` lists them all, and a name several share fails with `ambiguous`); for the global view, `ls --all`.
- Never run `nudo init`, `nudo link`, `nudo rename`, `nudo projects rm`, `nudo rm`, `nudo comment rm`, `nudo remote rm`, `nudo dep rm`, `nudo stop`, `nudo backup` or `nudo config set/unset` unless the user asked for that. If a command fails with code `no_project`, tell the user and offer `nudo init` there or `--inbox`. If its hint mentions `nudo link`, or `nudo init` fails with code `project_moved`, the project may have moved: tell the user and offer the hint's commands instead, and never run them unasked. The same goes for `nudo init` failing with `project_exists`: the project exists but has no path on this machine, so tell the user and offer the hint (`nudo link <project>`).
- Never run plain `nudo config` (with or without `--json`): it prints the whole config file, the server's token included. Use `nudo config get <key> --json`.
- Write titles as the user would: short and imperative, in the user's language. Put details in `--notes` (Markdown), not in the title (to add text to notes that already exist use `--append-notes` or `--prepend-notes`; never read the notes, modify them and write them back with `--notes`, a failed read would wipe them; if you must rewrite them, read `notes_md` and `notes_hash` with `nudo show <id> --json`, edit, and write with `--notes "…" --if-unchanged <notes_hash>`: if someone changed the notes meanwhile it fails with `notes_changed` and writes nothing, so read again and redo the edit): titles are limited to 230 characters on one line, with no tabs or other control characters.
- Pass due dates as the user said them; the CLI understands `today`, `tomorrow`, weekdays, `+3d`, `+2w`, `2026-10-20`, and the same words in Spanish, French, German, Portuguese, Russian, Chinese and Japanese (`hoy`, `mañana`, `viernes`, `demain`, `morgen`, `завтра`, `明天`, `明日`); every language is accepted whatever the environment. A bare weekday means the next one, never today.
- Refer to tasks by their `short_id`, both with the user and in CLI calls. Copy it verbatim from the latest CLI output; never cut it from `id` or retype it from memory.
- For "what's pending?", list open tasks with their `short_id`, grouped (overdue, today, upcoming, no date) and keeping the CLI order inside each group. Do not dump JSON.
- For "what did I do yesterday?", a standup or a daily summary, use `nudo standup --json`: `yesterday.completed` (the previous working day: on a Monday it is Friday, and `weekend.completed`, with `weekend.from` and `weekend.to`, holds Saturday and Sunday; `weekend` only exists on Mondays), `today.completed`, `today.overdue`, `today.due` and `tomorrow.due`, each in the CLI's order. Name the projects the user mentioned as arguments.
- Relative references ("the last one", "that one", «la última», «esa») mean what you last showed the user, in the order you showed it. If they could point to more than one task (e.g. last shown vs. last created), ask which one before changing anything; do not act first and offer to undo.
- After a change, report what the CLI returned (title and `short_id`), not what you expected it to do.

## Commands

```sh
nudo add "Title" --json [--due <date>[ HH:MM]] [--notes "…"] [--parent <id>] [--inbox | --project <name or id>] [-l <label>]... [--stage <stage>]
nudo ls --json [--all | --project <name or id>] [--today | --overdue | --upcoming | --no-date] [--done | --unblocked] [--stage <stage>]
nudo standup [<project>...] [--date <date>] --json    # yesterday (+ weekend on Mondays)/today/tomorrow; every project if none (names or ids)
nudo show <id> --json                 # task (with its comments, links and dependencies) + subtasks (everything under it, flat, in tree order; `parent_id` gives the tree)
nudo done <id>... --json [--at <when>] # undo <id>... reopens; --at: yesterday, 2026-10-18, "2026-10-18 21:30", RFC 3339
nudo edit <id> --json [--title "…"] [--due <date> | --no-due] [--notes "…"] [--parent <id> | --no-parent]
                                      # [--project <name|id>]  (moves it, with everything under it, to that project)
                                      # [--append-notes "…"] [--prepend-notes "…"]  (add text to the notes after a blank line; not with --notes)
                                      # [--if-unchanged <notes_hash>]  (with --notes: fail with notes_changed unless the notes still have that hash)
                                      # [--author "<model> · <role>"]  (who changes the notes, for their history)
                                      # [-l <label>]... [--unlabel <label>]... [--stage <stage> | --no-stage]
nudo stage ls --json [-p <project>]  # the project's stages; see `stage init|add|edit|rm|mv` below
nudo reorder <id> (--before <id> | --after <id>) --json  # among siblings only; returns the task with its new position
nudo rm <id>... --json                # soft delete (with everything under them); returns the tasks named
nudo comment add <id> --json [--author "<model> · <role>"] -- "…"   # comment on a task (Markdown); returns the comment
nudo comment add <id> --json [--reply-to <comment id>] [--question] [--option "…"]... -- "…"
                                      # reply to a comment; ask a question (--option, repeatable, implies --question)
nudo comment withdraw <comment id> --json  # a question nobody will answer any more; returns the comment
nudo comment ls <id> --json           # its comments, oldest first
nudo notes history <id> [<n>] --json  # the previous versions of the notes, newest first (each `seq`, `notes_md`, `replaced_at`, `replaced_by`), or version <n>
nudo notes restore <id> <n> --json [--author "…"]  # put version <n> back; the notes it replaces become a version, so it can be undone
nudo comment edit <comment id> --json -- "…"   # replace a comment's text; returns the comment
nudo comment rm <comment id>... --json  # delete for good; returns {"deleted": [the ids as given]}
nudo watch --comments [--json] [--task <id>]... [--project <name or id> | --all] [--author "…"]... [--not-author "…"]... [--since <cursor>]
                                      # runs until stopped, one line per new comment: follow it with Monitor instead of polling
nudo remote add <id> <url> --json [--service <forge>] [--new-remote] [--name <text>]  # link a task to an issue, PR or web page by its URL; returns the link
nudo remote ls <id> --json            # its links
nudo remote rm <id> <link id>... --json  # unlink; returns {"detached": [the ids as given]}
nudo remote find <url> --json [--service <forge>]  # every task that links that issue, PR or web page, the oldest link first; `[]` if none
nudo dep add <id> <depends on> --json  # <id> waits for the other task; returns <id>'s task plus `created` (false if it already depended on it)
nudo dep rm <id> <depends on> --json  # returns {"task", "depends_on"} (full ids); `not_found` if it was not a dependency
nudo search <words> --json [--here] [--open | --done]  # every project, open and completed, by default;
                                      # each task also has `snippet`: the matching notes excerpt, or null;
                                      # a task id or short-id prefix finds that task first
nudo projects --json                  # projects with open task counts and their paths here
nudo labels --json [--project <name or id>]  # this project's labels with open task counts
nudo theme list --json                # the TUI's themes: embedded (default, mono and 20 from well-known families) and the user's, with `replaces_embedded`
nudo theme check <file> --json        # whether a TUI theme file is valid; fails with code `config` and the reason if not
nudo theme show [name] --json        # {"name","source","path","background","light"}; background is `rrggbb` or null; no name = the TUI's theme
nudo config get <key> --json          # {"key","source","value"}; source: env, file or default
nudo config set <key> <value> --json  # only when the user asks
nudo config unset <key> --json        # back to the default; only when the user asks
nudo init --json                      # make a plain directory a project
nudo link <project> --json            # point a moved project to this directory, attach one with no path on this machine, or, from a repo whose remote no project has, make the project follow that remote (a renamed repo or another forge)
nudo rename <name> --json [--project <name or id>]  # rename this project, or another one
nudo projects rm <project> --yes --json  # delete a project with all its tasks and labels, for good; only when the user asks. Without --yes it fails with `confirm_required`; the inbox can't be deleted
```

Subtasks nest to any depth: `--parent` (in `add` and `edit`) takes a task of the same project that is neither the task itself nor under it (a server older than API 24 allows one level only, and says so). `edit --no-parent` moves a subtask back to the top level.

Labels belong to a project. `-l` (repeatable) adds a label, creating it in the task's project if none has that name; names match ignoring case and keep their first spelling, and may hold spaces, `/`, `:` or commas (`-l "type/bug" -l "priority: high"`). `--unlabel` (repeatable) removes one, and a name the project has no label for fails with `not_found`, so check `nudo labels` for the spelling. Adding a label the task has, or removing one it lacks, changes nothing. Use labels the project already has before inventing new ones, and add labels only when the user asks for them.

Links record which issue, pull request or web page a task is about. A forge's URL (GitHub, GitLab, Gitea, Forgejo, Bitbucket, Azure DevOps, Gitee, SourceHut, Gerrit, Launchpad, Pagure) is an issue or pull request, in any of its views; a self-hosted forge needs `--service` (`forgejo`, `github`...) unless its path is its own (`/-/merge_requests/N`, `/_git/…/pullrequest/N`), and any other URL (a Jira ticket, a wiki page) is a web link, `kind` `link`, with no state; `--service web` makes a page of a forge's host a web link. They are not synchronised. Linking an item the task already has returns the same link; several tasks may link the same item, each with a link of its own, and `remote add` prints the other tasks that link it (not with `--json`). `--name <text>` gives the link a text the TUI detail shows instead of its short reference (useful for a web link whose URL is long), still a hyperlink to the URL; repeat `remote add` with a new `--name` to change it, `--name ''` to remove it. `--new-remote` also registers the item's repo as a remote of the task's project: use it only when the user asks. The task's `links` are `[{"id", "short_id", "source", "kind", "remote_id", "url", "title", "state", "name"}]`, `[]` when there are none.

`nudo watch` follows the server's events and writes one flushed line per event, so `Monitor` can react to a new comment as it arrives. `--comments` limits it to new comments (it needs a server that announces them, or fails with `server_too_old`); without it, it prints the changes to tasks and projects instead. It follows the current project; `--project` names another and `--all` every one. `--task <id>` (repeatable) follows only those tasks and everything under them, whatever the project (deletions under them are not reported). `--author` and `--not-author` (repeatable, `--comments` only) match the comment's author exactly after trimming, and `""` is the empty author: `--not-author "<your own author>"` hides your own comments. Each line is `short task id, author and the first line of the comment`, with `…` if it goes on; `--json` prints the event instead, `{"type":"comment_added","comment":{…},"project_id":"…","parent_id":null}` (with a `session_id` when the writer sent one), compact on one line. `--json` lines carry a `cursor`; `--since <cursor>` starts after that event, so nothing between two runs is lost. On a reconnection it resumes from the last event it saw and prints nothing; it prints a `resync` line (`{"type":"resync"}` with `--json`) only when the server could not resume (an unknown or pruned cursor, or a server that keeps no log, which also warns with `--since`): comments may have been missed, so list them again. It exits 1 if it cannot connect at first or the session is revoked, and 0 when stopped or when its pipe closes.

`reorder` sets the order that `nudo ls` shows (the TUI's "No date" section shows it reversed). To order N subtasks, chain `--after` with the previous one. Tasks that are not siblings (different project or parent), or a task against itself, fail with `invalid`.

A task may have a stage (where it is in its working life). Stages belong to the project and are identified by their id (`[a-z0-9]+(-[a-z0-9]+)*`, up to 32 characters). Every project has `open` and `needs-input`; the rest (`planning`, `ready`, `in-progress`, `on-review`, or any other) exist only where someone configured them. `--stage <id>` sets it on `add` and `edit` (`--no-stage` clears it) and filters `ls`; `open` is the user's: they set it (`o` in the TUI) to give agents the green light on a task, so do not set or clear it yourself; `--json` tasks carry `stage` (null when none). A stage the task's project does not have fails with `stage_not_in_project` (code `invalid`), whose message lists the project's stages: do not configure stages to get past it, ask the user. Against a server too old to know stages, `--stage` and `--no-stage` fail with `server_too_old`.

The stages of a project are changed with `nudo stage` (`-p <project>` on each subcommand, otherwise the current project), and only when the user asks for it: `stage ls` (`--json` is the array of stages: `id`, `name`, `color`, `color_light`, `blink` and, when the stage follows the theme, `tone`), `stage init` (appends `planning`, `ready`, `in-progress` and `on-review` to a project that has no factory; with one it writes nothing and says so), `stage add <id> [--name T] [--color HEX] [--color-light HEX] [--tone TONE] [--blink] [--after ID | --before ID]` (the tone comes from a palette when no colour is given; `--tone` is a terminal colour such as `red` or `bright-blue`, or a role: `accent`, `success`, `warning`, `danger`, and conflicts with `--color`), `stage edit <id> [--name T | --no-name] [--color HEX] [--color-light HEX | --no-color-light] [--tone TONE] [--blink | --no-blink]` (`--color` clears the tone), `stage rm <id> [--to <id>|none]` (a stage with tasks fails with `stage_in_use` unless `--to` says where they go) and `stage mv <id> (--after ID | --before ID)`. `open` and `needs-input` cannot be removed (`mandatory_stage`) but can be renamed and recoloured; `open` always stays first (moving it, or putting a stage `--before open`, fails with `invalid`), while `needs-input` can be moved. Each write replaces the project's list as it was read: the last write wins. Against a server below API level 12 these fail with `server_too_old` (`--tone` needs level 18).

Dependencies say which task waits for which: `dep add A B` makes A depend on B (B blocks A). A task is `blocked` while any live dependency is still open, and is unblocked by itself when that one is completed; the `blocked` label is for what is external and means nothing to `--unblocked`. A task's `depends_on` and `blocks` are `[{"id", "short_id", "project_id", "title", "completed_at"}]` (live tasks only), and `blocked` is a boolean. Use `nudo ls --unblocked --json` (not with `--done`) to pick the tasks that can be started now, in the right order, and also leave out those with the `blocked` label. Adding a dependency twice changes nothing (it says so, and `--json` has `created: false`); one that would close a cycle fails with `dependency_cycle`, and a task on itself with `invalid`. They may cross projects. Against a server too old to know them, `dep` and `--unblocked` fail with `server_too_old`.

The notes keep their previous 20 versions, recorded by every change (replacing, `--append-notes`, restoring): if notes were overwritten by mistake, `nudo notes history <id>` finds the version and `nudo notes restore <id> <n>` puts it back. Pass `--author` when you change notes, as you do with comments. Against a server too old to keep them, `nudo notes` fails with `server_too_old`.

Comments are a discussion on a task, kept apart from its notes: use them to leave a question, a proposal or a finding, for example to open a discussion with the user before starting work on a task, and keep `--notes` for what the task is. Pass the text after `--`, so a body that starts with a hyphen (a Markdown list) is not read as an option. Comments have no undo, and `comment edit` replaces the whole text.

A comment may be a question: `comment add --question` (or `--option "…"`, repeatable, for the answers it suggests) makes it one, and `--reply-to <comment id>` makes a comment a reply, which answers a question. Creating a question moves the task to `needs-input` by itself, and while it has an open question (not withdrawn and with no reply) the task cannot take another stage (`edit --no-stage` parks it without one, keeping the question open; `o` in the TUI does the same): `edit --stage …` fails with `open_questions`, whose message names the question ids and whose hint says to reply with `comment add --reply-to <id>` or to `comment withdraw <id>`. A reply to the question is what closes it, so the user answers and the task is theirs to move on. Do not answer your own questions, and do not withdraw one just to move a task on: withdraw only a question that no longer applies. In `--json`, comments carry `kind` (`note` or `question`), `options`, `reply_to` (a comment id or null) and `withdrawn_at`; `nudo show` also lists the open questions in its text. Against a server too old to know them, these flags and `comment withdraw` fail with `server_too_old`.

## TUI appearance

- `tui.density` is `compact` or `comfortable`; `tui.background` is `terminal` (the default) or `theme` (draw on the theme's own background, with 24-bit colour and a theme that has `[background]`); `tui.theme` is a name from `nudo theme list --json` (the embedded ones, `default` and `mono` among them, and the user's). Read them with `nudo config get <key> --json`; set or unset them only when the user asks, and before setting `tui.theme` check that the name is in `theme list` (and run `nudo theme check` on a user theme you did not just write): `set` does not check it. Then `get` again: if `source` is `env`, `NUDO_TUI_THEME` or `NUDO_TUI_DENSITY` wins over the file; tell the user.
- The themes folder is `themes` next to the config file, which is `$NUDO_CONFIG` if set, else `$XDG_CONFIG_HOME/nudo/config.toml`, else `~/.config/nudo/config.toml`. Get it with the shell, and create it if it is missing:
  ```sh
  themes="$(dirname "${NUDO_CONFIG:-${XDG_CONFIG_HOME:-$HOME/.config}/nudo/config.toml}")/themes"
  ```
- To make a theme when asked, write `<name>.toml` there (letters, digits, `-` and `_`; never overwrite a file, nor use `default` or `mono` unless the user wants to replace that theme), with `extends = "default"` and only the keys that change. Every key, and what it is for, is in `default-theme.toml` beside this file (a copy of the embedded `default` theme: read it, never edit it). Run `nudo theme check <file> --json` and fix it until it passes, then set `tui.theme` if the user wants to use it.
- Changes to `tui.theme`, `tui.background`, `tui.density` and the theme files reach the open TUI within a second; an invalid theme leaves the previous one, and the TUI's footer says why, but stops a TUI that is starting. You cannot see the TUI: say what changed and let the user look, then adjust.

## JSON

A task:

```json
{"id": "01a15147-9835-7251-b56c-18344f81213f", "short_id": "81213f", "project_id": "…",
 "parent_id": null, "title": "…", "notes_md": "", "due_date": "2026-10-19",
 "completed_at": null, "created_at": "…",
 "labels": [{"id": "…", "project_id": "…", "name": "type/bug", "color": "d93f0b", "description": ""}],
 "comments": [{"id": "…", "short_id": "4d5e6f", "task_id": "…", "body_md": "…", "author": "…", "created_at": "…", "kind": "note", "options": [], "reply_to": null, "withdrawn_at": null}], …}
```

Sign your comments: pass `--author` with your model and your role in the task (for example `--author "DeepSeek 4.1 Flash · reviewer"`), or set `NUDO_AUTHOR` in your environment; otherwise the comment carries the name of the machine's user. `author` is `""` for a comment with none. `comments` is always there, oldest first, `[]` when there are none. Like tasks, each comment has a `short_id`: use it to name the comment in `nudo comment edit` and `nudo comment rm`.

On failure the exit code is non-zero (1: failure without changes; 2: usage error; 3: something was applied before the failure, see `applied`/`deleted`/`detached`: do not retry it as is) and stderr has `{"error": "…", "code": "…", "hint": "…"}`. Codes: `no_project`, `nested_project`, `project_moved`, `project_exists`, `path_taken`, `not_found`, `ambiguous` (short ID matches several tasks, or several comments in `comment edit`, `comment withdraw` or `comment rm` or links in `remote rm`: use more characters), `invalid` (also adding and removing the same label at once, or an empty comment), `control_character` (a title, notes, comment, label or project name has a control character, such as an escape sequence or, in a title, a line break or tab: strip them from copied text and retry; notes and comments keep line breaks and tabs), `dependency_cycle` (the dependency would close a cycle), `open_questions` (the task has open questions, so it cannot take a stage other than `needs-input`: answer or withdraw them, or park it with `--no-stage`), `notes_changed` (`--if-unchanged` did not match: the notes changed since you read them; read `notes_md` and `notes_hash` again and retry), `server_too_old` (the server does not know the command: relay the message), `transport` (server unreachable; relay the message), `io` (local failure, such as nudod could not be started or its log opened: relay the message).

`done`, `undo`, `rm`, `remote rm` and `comment rm` check every ID before changing anything, so a bad ID changes nothing. If `done`, `undo` or `rm` still fail midway (a server failure), the error carries `applied`: the tasks already changed. Report those and do not retry them. `remote rm` carries `detached` in that case, the links already unlinked, and `comment rm` carries `deleted`, the comments already gone.

The server starts by itself on first use when it is local; there is nothing to set up.
