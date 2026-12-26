# Command line

Run these from anywhere inside a repo or a directory project. Task ids are the last 6 characters shown by `nudo ls`; `nudo <command> --help` is the full reference of each command.

## Tasks

```sh
nudo add "Write the Dockerfile" --due tomorrow   # today, friday, +3d, 2026-10-20, mañana, viernes… (also fr, de, pt, ru, zh, ja); add a time: "tomorrow 10:00", "2026-10-20 18:30", "9:15" (today)
nudo add "Pin the base image" --parent ca7389    # subtask, of a task or of another subtask (IDs are the last 6 characters shown)
nudo ls                                          # open tasks of this project
nudo ls --all --today                            # every project; also --overdue, --upcoming, --no-date, --done
nudo add "Buy milk" --project groceries          # to a project by name or id, wherever you are
nudo ls -p groceries                             # the open tasks of that project
nudo show ca7389                                 # a task with its notes and everything under it
nudo done ca7389                                 # mark it done
nudo done ca7389 --at yesterday                  # done at a past time
nudo undo ca7389                                 # mark it as not done again
nudo edit ca7389 --due friday --notes "…"        # --title, --due, --no-due, --notes
nudo edit ca7389 --parent 4f2e1b                 # make it a subtask; --no-parent moves it back to the top level
nudo edit ca7389 --project api                   # move a top-level task, with everything under it, to another project (name or id)
nudo reorder ca7389 --before 4f2e1b              # place it right before (or --after) a sibling; j/k in the TUI
nudo rm ca7389                                   # delete it with everything under it (several ids at once work too)
nudo search docker                               # every project, open and completed
nudo search docker --here --open                 # this project's open tasks; also --done
nudo search ca73                                 # a task id or short-id prefix finds that task first
```

Subtasks nest to any depth. `ls` and `show` indent each level by 4 columns up to the sixth; deeper lines keep that indent and start with their level (`7› ○ …`). In `show` the levels count from the task's own subtasks. In `show --json`, `subtasks` is a flat list of everything under the task, each followed by its own, and `parent_id` gives the tree.

## Standup

```sh
nudo standup                                     # done yesterday (Monday: Friday, then the weekend); done, overdue and due today; due tomorrow
nudo standup --date 2026-11-16                   # as of another day (also relative: -3, yesterday)
nudo standup api web                             # only those projects (names or ids)
```

## Projects, labels and stages

```sh
nudo init                                        # make this directory a project (see Notes)
nudo link <project>                              # this directory is that project (moved, or on another machine)
nudo rename <name>                               # rename the current project; --project for another
nudo projects                                    # --paths: also their paths on this machine
nudo projects rm api                             # delete a project with all its tasks and labels, on every machine
nudo edit ca7389 -l "type/bug" --unlabel ui      # labels of this project, created on first use; also add -l
nudo labels                                      # this project's labels with their open tasks
nudo labels rename ui frontend                   # rename a label on every task that has it
nudo labels color ui ff8800                      # colour of a label
nudo labels rm ui                                # delete a label from every task
nudo stage ls                                    # this project's stages with their colours (`-p` for another project)
nudo stage init                                  # add planning, ready, in-progress and on-review after the stages it has
nudo stage add review                            # add a stage
nudo stage edit review --tone accent             # rename or recolour a stage
nudo stage rm review --to ready                  # delete a stage; --to moves its tasks (needed if it has any)
nudo stage mv review --after ready               # reorder a stage; also --before
```

## Comments, notes, dependencies and links

```sh
nudo comment add ca7389 "Wait for the release?"  # signed as --author, NUDO_AUTHOR, `author` in the config or your system name
nudo comment ls ca7389                           # the comments of a task
nudo comment edit <comment> -- <text>            # change a comment
nudo comment rm <comment>…                       # delete comments for good
nudo comment withdraw <comment>                  # withdraw a question so it no longer waits for an answer
nudo notes history ca7389                        # the versions of the notes that edits replaced; `notes history ca7389 <version>` shows one
nudo notes restore ca7389 <version>              # bring back an old version of the notes
nudo dep add ca7389 4f2e1b                       # ca7389 waits for 4f2e1b, and is blocked until it is done
nudo dep rm ca7389 4f2e1b                        # it no longer waits for it
nudo remote add ca7389 https://github.com/acme/app/pull/7  # link a task to an issue, PR or web page; --service for an unknown host
nudo remote ls ca7389                            # the links of a task
nudo remote rm ca7389 <link>…                    # unlink
nudo remote find <url>                           # the tasks linked to a URL
```

## Agents and scripts

More in [agents.md](agents.md).

```sh
nudo skill path                                  # where the nudo skill for AI agents is on disk (nudo writes it on every run); link it: ln -s "$(nudo skill path)" ~/.claude/skills/nudo
nudo watch                                       # one line per change to this project's tasks and projects, for a script or an agent to react to
nudo watch -a                                    # every project; `-p api` for another one
nudo watch --task ca7389                         # only that task and everything under it (deletions under it are not reported); repeat it for more
nudo watch --comments --not-author "Opus 5.5"    # new comments only; also --author
nudo watch --json --since <cursor>               # resume after the last line's `cursor` without losing events; an unknown cursor prints `resync`
```

## Server and devices

More in [server.md](server.md).

```sh
nudo stop                                        # stop the local server (it starts again on the next command)
nudo device add laptop                           # a single-use code, as text and as a QR, to pair a new device; the server must require a token
nudo login https://nudo.example/nudo ABCD-EFGH   # on the new device: pair it with the server (asks for the code if it is missing); saves `server` and the token in that URL's `[[remote]]` entry
nudo device ls                                   # the devices with access to the server
nudo device revoke <name or id>                  # cut a device off at once
nudo user invite ana                             # admin only: a single-use code, good for 24 hours, as text and as a QR, that creates the user `ana` when it is redeemed with `nudo login` or the app
nudo user ls                                     # the users of the server, the admin first
nudo user rm ana                                 # admin only, and it can't be undone: revokes the sessions of `ana`, passes the shared projects they own to the oldest other member and sends their private ones to the trash; the name becomes free
nudo project share ana                           # invite the user `ana` to the current project, who is an editor of it once they accept (owner only; `-p` names another project)
nudo project unshare ana                         # stop sharing it with `ana`: the owner removes anyone, and a member can remove themself to leave
nudo project members                             # who the project is shared with, its owner first
nudo project invitations                         # the projects others want to share with you, with the keys of the repos that would use them, if they have a folder
nudo project accept app                          # accept the invitation to `app`, after showing its keys (`--yes` skips the question)
nudo project decline app                         # discard it
```

## Settings, themes and the TUI

All settings in [configuration.md](configuration.md), the TUI in [tui.md](tui.md).

```sh
nudo config set backup.dir ~/Dropbox/nudo        # change a setting
nudo config get backup.dir                       # read a setting
nudo config unset backup.dir                     # back to the default
nudo theme list                                  # the themes of the TUI
nudo theme check <file>                          # is a theme file valid?
nudo theme show <name>                           # its background
nudo tui                                         # open the terminal UI (what plain `nudo` does in a terminal)
```

## Backups and export

More in [backups.md](backups.md).

```sh
nudo export > backup.json
nudo backup                                      # back up the database now
```

## Installation

More in [install.md](install.md).

```sh
nudo upgrade                                     # update nudo (and nudod, if installed) through Homebrew, cargo or the installer that installed them, and restart the local nudod; asks first unless you pass `-y`
nudo upgrade --check                             # install nothing: the latest release and the command that would run; exits 1 if nudo is behind, 0 if not
nudo uninstall                                   # remove nudo and nudod the way they were installed, the skill link and the receipts, and stop the local server; your tasks stay
nudo uninstall --purge                           # also delete the config, tasks and backups (never a backup.dir you chose); --dry-run only shows what would go
```

## Notes

- In a plain directory, run `nudo init` once first (opening the TUI in one that is in no project offers to run it for you; see [the TUI](tui.md)). It also works inside another directory project, though not inside a git repo: the nearest one wins from then on, but there is no hierarchy. Tasks stay in the project they were added to, and `nudo ls` shows only the current project, not the ones around or inside it. Paths are per machine, so where the inner project hasn't been initialized, its directories still belong to the outer one. If a directory that holds a project later becomes a git repo, the repo takes over its subdirectories, and the inner project's tasks are only reachable from the global views; `nudo init` in the repo lists those projects.
- If a plain directory or a repo without a remote moves, run `nudo link <project>` from its new location. nudo suggests it when a project with the same directory name has a path that no longer exists, and `nudo projects` marks those projects. A missing path is only a hint (it may be an unmounted disk), so nothing changes on its own. `nudo init --new` creates a new project instead. Paths are per machine, and a repo with a remote needs none of this, unless its remote changed (the repo was renamed on the forge, or moved to another forge): in the same checkout, change the remote and run any `nudo` command, and the project takes the new key; in a clone in another directory, run `nudo link <project>`, which does the same and moves the path. The old remote stays as an alias, so clones that still have it keep finding the project. nudo suggests `link` when a known checkout has the new remote now.
- To use a plain directory project on another machine, `cd` to the directory there and run `nudo link <project>`: when the project has no path on that machine, `link` adds this one instead of moving anything. `nudo init` there fails with `project_exists` (the key is taken) and points to that command.
- `nudo rename <name>` renames the current project, or another one with `--project <name or id>`. Only the name changes: the project is still found by its key and paths, and a later `resolve` or `link` keeps the new name. Names need not be unique, so two directories called the same can be told apart this way; the inbox can't be renamed. `nudo projects rm <project>` deletes a project, by name or id, with all its tasks and labels, on every machine. In a terminal it asks first (unless the project is empty); without one, or with `--json`, it needs `--yes` and fails with the code `confirm_required` otherwise. The inbox can't be deleted, and a git repo gets a new, empty project the next time you run `nudo` in it.
- `--inbox` adds a task to the inbox from anywhere.
- `--project <name or id>` (`add`, and `ls` where it is also `-p`) chooses the project by its name instead of the directory, which is how to reach one that has no folder. If several projects share the name, nudo lists their ids to use instead.
- `-C <dir>` runs as if started in another directory.
- `--json` prints JSON (errors go to stderr as JSON too), for scripts and agents.
