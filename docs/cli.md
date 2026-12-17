# Command line

Then, from anywhere inside a repo:

```sh
nudo add "Write the Dockerfile" --due tomorrow   # today, friday, +3d, 2026-10-20, mañana, viernes… (also fr, de, pt, ru, zh, ja); add a time: "tomorrow 10:00", "2026-10-20 18:30", "9:15" (today)
nudo add "Pin the base image" --parent ca7389    # subtask (IDs are the last 6 characters shown)
nudo ls                                          # open tasks of this project
nudo ls --all --today                            # every project; also --overdue, --upcoming, --no-date, --done
nudo standup                                     # done yesterday (Monday: Friday, then the weekend); done, overdue and due today; due tomorrow
nudo standup --date 2026-11-16                   # as of another day (also relative: -3, yesterday)
nudo standup api web                             # only those projects (names or ids)
nudo done ca7389                                 # also: undo, rm, show
nudo done ca7389 --at yesterday                  # done at a past time
nudo edit ca7389 --due friday --notes "…"        # --title, --due, --no-due, --notes
nudo edit ca7389 --parent 4f2e1b                 # make it a subtask; --no-parent moves it back to the top level
nudo edit ca7389 --project api                   # move it, with its subtasks, to another project (name or id)
nudo edit ca7389 -l "type/bug" --unlabel ui      # labels of this project, created on first use; also add -l
nudo labels                                      # this project's labels with their open tasks
nudo stage ls                                    # this project's stages with their colours; `init` adds planning, ready, in-progress and on-review, `add`, `edit`, `rm --to` and `mv` change the list (`-p` for another project)
nudo comment add ca7389 "Wait for the release?"  # signed as --author, NUDO_AUTHOR, `author` in the config or your system name; also: comment ls ca7389, comment edit <comment> -- <text>, comment rm <comment>… (deleted for good)
nudo remote add ca7389 https://github.com/acme/app/pull/7  # link a task to an issue, PR or web page; --service for an unknown host
nudo remote ls ca7389                            # also: remote rm ca7389 <link>…, remote find <url> (the tasks linked to it)
nudo device add laptop                          # a single-use code, as text and as a QR, to pair a new device; the server must require a token
nudo login https://nudo.example/nudo ABCD-EFGH    # on the new device: pair it with the server (asks for the code if it is missing); saves `server` and the token in that URL's `[[remote]]` entry
nudo device ls                                   # the devices with access to the server; also: device revoke <name or id> (cuts it off at once)
nudo search docker                               # every project, open and completed
nudo search docker --here --open                 # this project's open tasks; also --done
nudo search ca73                                 # a task id or short-id prefix finds that task first
nudo skill path                                  # where the nudo skill for AI agents is on disk (nudo writes it on every run); link it: ln -s "$(nudo skill path)" ~/.claude/skills/nudo
nudo upgrade                                     # update nudo (and nudod, if installed) through Homebrew, cargo or the installer that installed them, and restart the local nudod; asks first unless you pass `-y`
nudo upgrade --check                             # install nothing: the latest release and the command that would run; exits 1 if nudo is behind, 0 if not
nudo uninstall                                   # remove nudo and nudod the way they were installed, the skill link and the receipts, and stop the local server; your tasks stay
nudo uninstall --purge                           # also delete the config, tasks and backups (never a backup.dir you chose); --dry-run only shows what would go
nudo projects                                    # --paths: also their paths on this machine
nudo export > backup.json
nudo backup                                      # back up the database now
```

- In a plain directory, run `nudo init` once first. It also works inside another directory project, though not inside a git repo: the nearest one wins from then on, but there is no hierarchy. Tasks stay in the project they were added to, and `nudo ls` shows only the current project, not the ones around or inside it. Paths are per machine, so where the inner project hasn't been initialized, its directories still belong to the outer one. If a directory that holds a project later becomes a git repo, the repo takes over its subdirectories, and the inner project's tasks are only reachable from the global views; `nudo init` in the repo lists those projects.
- If a plain directory or a repo without a remote moves, run `nudo link <project>` from its new location. nudo suggests it when a project with the same directory name has a path that no longer exists, and `nudo projects` marks those projects. A missing path is only a hint (it may be an unmounted disk), so nothing changes on its own. `nudo init --new` creates a new project instead. Paths are per machine, and a repo with a remote needs none of this, unless its remote changed (the repo was renamed on the forge, or moved to another forge): in the same checkout, change the remote and run any `nudo` command, and the project takes the new key; in a clone in another directory, run `nudo link <project>`, which does the same and moves the path. The old remote stays as an alias, so clones that still have it keep finding the project. nudo suggests `link` when a known checkout has the new remote now.
- To use a plain directory project on another machine, `cd` to the directory there and run `nudo link <project>`: when the project has no path on that machine, `link` adds this one instead of moving anything. `nudo init` there fails with `project_exists` (the key is taken) and points to that command.
- `nudo rename <name>` renames the current project, or another one with `--project <name or id>`. Only the name changes: the project is still found by its key and paths, and a later `resolve` or `link` keeps the new name. Names need not be unique, so two directories called the same can be told apart this way; the inbox can't be renamed. `nudo projects rm <project>` deletes a project, by name or id, with all its tasks and labels, on every machine. In a terminal it asks first (unless the project is empty); without one, or with `--json`, it needs `--yes` and fails with the code `confirm_required` otherwise. The inbox can't be deleted, and a git repo gets a new, empty project the next time you run `nudo` in it.
- `--inbox` adds a task to the inbox from anywhere.
- `-C <dir>` runs as if started in another directory.
- `--json` prints JSON (errors go to stderr as JSON too), for scripts and agents.
