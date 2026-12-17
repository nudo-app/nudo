# `nudo uninstall` removes what each channel installed

- Status: Accepted
- Date: 2026-12-17

## Context

nudo is installed through six channels: Homebrew, the installer scripts, the Windows zip, `cargo binstall`, `cargo install` and installs from the repo. Each leaves the binaries somewhere else, and nudo leaves more behind: a running `nudod`, the installer receipts, the skill written to the data folder ([0160](0160-the-cli-writes-its-skill-to-disk.md)) and, often, a link to it in an agent's skills folder. There was no command and no documented way to take it all away.

`nudo upgrade` ([0167](0167-nudo-upgrade-installs-and-restarts.md)) already finds the channel, but only knows three: the release binaries carry `+<commit>` in their version, so binstall, the zip and installs from the repo are `Unknown`, and `upgrade` cannot help them. On Windows a running `nudo.exe` cannot be deleted; `upgrade` renames it and the next `nudo` deletes the old file, but after an uninstall there is no next `nudo`.

## Decision

1. **A `nudo uninstall` command**, not only documentation. It shows the exact commands and paths and asks; without a terminal it needs `-y`, and `--json` alone is not consent, unlike `nudo upgrade`, since removing cannot be undone. `--dry-run` only shows the plan.
2. **Each app goes the way it came, decided per app** (`nudo` and `nudod` can differ): its installer receipt means its files are deleted; a path under Homebrew's `Cellar` means `brew uninstall`; an entry in `$CARGO_HOME/.crates2.json`, which `cargo install` (from crates.io or a path) and `cargo binstall` write, with the binary in cargo's `bin`, means `cargo uninstall`; anything else (the zip, a copy, a development build) means deleting the file the process runs from and the `nudod` beside it. No channel is left without a plan.
3. **By default it keeps the user's data.** It removes the skill link at `~/.claude/skills/nudo` only if it points to nudo's skill, stops the local `nudod` (a remote one or one in a container is not touched), removes the binaries, the receipts and the skill's files. `--purge` also deletes the config, data and state folders.
4. **What the user chose is never deleted**: a `backup.dir`, the database of `NUDO_DB`, a `NUDO_NUDOD`. `--purge` lists them. A folder is only deleted if nudo made it (its name is `nudo`, `nudod`, `skill` or `themes`, and it is not the root or the home folder); any other goes to the list.
5. **On Windows the running `nudo.exe` is deleted after the process ends**, by a hidden PowerShell started on the way out that waits for this process id (`Wait-Process -Id`) and then deletes the file or runs `cargo uninstall nudo`.

## Consequences

- The pure plan (`uninstall/plan.rs`) is tested for every channel, system and mix; the machine is behind a `Host` trait, as in `nudo upgrade`.
- `autostart::stop_local` reports a server that refuses to stop (one in a container) as an answer, so uninstall can go on; `nudo stop` still turns it into its error.
- On Windows the deletion fails silently if another `nudo.exe` holds the file; the command says to close any other nudo first.
- Links to the skill outside `~/.claude/skills/nudo`, and the `PATH` line in the shell profile (which rustup shares), stay; the documentation says so.

## Alternatives considered

- **Only documentation.** Recommended at first; the user chose a command that uninstalls.
- **A command that only prints the steps.** Less code, but the user still does the work, which is what the command is for.
- **`MoveFileEx` with `MOVEFILE_DELAY_UNTIL_REBOOT`.** Needs administrator rights and leaves the file until a restart.
- **`cmd /c ping … & del`.** Waits a fixed time and races with the process ending.
- **The `self-replace` crate.** A dependency for what is a few lines.
- **Deleting data without `--purge`, or a chosen `backup.dir` with it.** A `backup.dir` can be a synced folder the user shares with other things; deleting it is too costly a mistake.
