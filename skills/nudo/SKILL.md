---
name: nudo
description: "Persistent task list of the current repo or directory, managed with the `nudo` CLI. Use when the user wants to add, list, complete, edit or delete their tasks or to-dos («add a task: …», «what's pending here?», «mark … as done», «añade una tarea», «apunta que…», «¿qué tengo pendiente?», «márcala como hecha»), or asks about tasks due today or overdue. Not for your own in-session plan or todo list."
---

# nudo

nudo keeps the user's tasks anchored to a project: a git repo (any subdirectory belongs to the repo root) or a directory initialized with `nudo init`. Tasks persist across sessions and are shared with the user's own `nudo` CLI and TUI (`nudo tui`).

## Rules

- Use only the `nudo` CLI, always with `--json`. Never touch the database or the HTTP API directly.
- The project comes from the working directory. To act on another one, pass `-C <dir>`; for the global view, `ls --all`.
- Never run `nudo init`, `nudo link`, `nudo rename`, `nudo rm`, `nudo stop`, `nudo backup` or `nudo config set/unset` unless the user asked for that. If a command fails with code `no_project`, tell the user and offer `nudo init` there or `--inbox`. If its hint mentions `nudo link`, or `nudo init` fails with code `project_moved`, the project may have moved: tell the user and offer the hint's commands instead, and never run them unasked. The same goes for `nudo init` failing with `project_exists`: the project exists but has no path on this machine, so tell the user and offer the hint (`nudo link <project>`).
- Write titles as the user would: short and imperative, in the user's language. Put details in `--notes` (Markdown), not in the title: titles are limited to 230 characters on one line, with no tabs or other control characters.
- Pass due dates as the user said them; the CLI understands `today`, `tomorrow`, weekdays, `+3d`, `+2w`, `2026-10-20`, and the same words in Spanish, French, German, Portuguese, Russian, Chinese and Japanese (`hoy`, `mañana`, `viernes`, `demain`, `morgen`, `завтра`, `明天`, `明日`); every language is accepted whatever the environment. A bare weekday means the next one, never today.
- Refer to tasks by their `short_id`, both with the user and in CLI calls. Copy it verbatim from the latest CLI output; never cut it from `id` or retype it from memory.
- For "what's pending?", list open tasks with their `short_id`, grouped (overdue, today, upcoming, no date) and keeping the CLI order inside each group. Do not dump JSON.
- For "what did I do yesterday?", a standup or a daily summary, use `nudo standup --json`: `yesterday.completed`, `today.completed`, `today.overdue`, `today.due` and `tomorrow.due`, each in the CLI's order. Name the projects the user mentioned as arguments.
- Relative references ("the last one", "that one", «la última», «esa») mean what you last showed the user, in the order you showed it. If they could point to more than one task (e.g. last shown vs. last created), ask which one before changing anything; do not act first and offer to undo.
- After a change, report what the CLI returned (title and `short_id`), not what you expected it to do.

## Commands

```sh
nudo add "Title" --json [--due <date>] [--notes "…"] [--parent <id>] [--inbox] [-l <label>]...
nudo ls --json [--all] [--today | --overdue | --upcoming | --no-date] [--done]
nudo standup [<project>...] --json    # yesterday/today/tomorrow; every project if none (names or ids)
nudo show <id> --json                 # task + subtasks
nudo done <id>... --json [--at <when>] # undo <id>... reopens; --at: yesterday, 2026-10-18, "2026-10-18 21:30", RFC 3339
nudo edit <id> --json [--title "…"] [--due <date> | --no-due] [--notes "…"] [--parent <id> | --no-parent]
                                      # [-l <label>]... [--unlabel <label>]...
nudo rm <id>... --json                # soft delete (subtasks too); returns the deleted tasks
nudo search <words> --json [--here] [--open | --done]  # every project, open and completed, by default;
                                      # each task also has `snippet`: the matching notes excerpt, or null;
                                      # a task id or short-id prefix finds that task first
nudo projects --json                  # projects with open task counts and their paths here
nudo labels --json [--project <name or id>]  # this project's labels with open task counts
nudo init --json                      # make a plain directory a project
nudo link <project> --json            # point a moved project to this directory, or attach one with no path on this machine
nudo rename <name> --json [--project <name or id>]  # rename this project, or another one
```

Subtasks are one level deep: `--parent` (in `add` and `edit`) must be a top-level task of the same project, and a task with subtasks cannot become one. `edit --no-parent` moves a subtask back to the top level.

Labels belong to a project. `-l` (repeatable) adds a label, creating it in the task's project if none has that name; names match ignoring case and keep their first spelling, and may hold spaces, `/`, `:` or commas (`-l "type/bug" -l "priority: high"`). `--unlabel` (repeatable) removes one, and a name the project has no label for fails with `not_found`, so check `nudo labels` for the spelling. Adding a label the task has, or removing one it lacks, changes nothing. Use labels the project already has before inventing new ones, and add labels only when the user asks for them.

## JSON

A task:

```json
{"id": "01a15147-9835-7251-b56c-18344f81213f", "short_id": "81213f", "project_id": "…",
 "parent_id": null, "title": "…", "notes_md": "", "due_date": "2026-10-19",
 "completed_at": null, "created_at": "…",
 "labels": [{"id": "…", "project_id": "…", "name": "type/bug", "color": "d93f0b", "description": ""}], …}
```

On failure the exit code is non-zero and stderr has `{"error": "…", "code": "…", "hint": "…"}`. Codes: `no_project`, `nested_project`, `project_moved`, `project_exists`, `path_taken`, `not_found`, `ambiguous` (short ID matches several tasks: use more characters), `invalid` (also adding and removing the same label at once), `control_character` (a title, notes, label or project name has a control character, such as an escape sequence or, in a title, a line break or tab: strip them from copied text and retry; notes keep line breaks and tabs), `transport` (server unreachable; relay the message).

`done`, `undo` and `rm` check every ID before changing anything, so a bad ID changes nothing. If they still fail midway, the error carries `applied`: the tasks already changed. Report those and do not retry them.

The server starts by itself on first use when it is local; there is nothing to set up.
