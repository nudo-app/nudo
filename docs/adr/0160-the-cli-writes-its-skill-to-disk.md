# 0160. The CLI writes its skill to disk on startup

- Status: Accepted
- Date: 2026-12-14

## Context

The nudo skill (`SKILL.md` and the default theme it points to) lived only in the repository, so using it meant cloning the repo and linking the checkout. Someone who installed nudo with Homebrew, the installer or `cargo install` had no way to get it, and any copy would drift from the binary they run.

## Decision

1. **The binary embeds the skill.** The source is `crates/nudo-cli/skill/SKILL.md`, inside the crate: an `include_str!` of `skills/` would break `cargo publish`, whose package carries only `crates/nudo-cli/`. `skills/nudo/SKILL.md` stays as a copy for the repository and for tools that install from it, and a test keeps it equal. The default theme is `theme::DEFAULT`, already kept equal to `skills/nudo/default-theme.toml` by a test.
2. **It is written on every start.** `skill::ensure_installed()` is the first line of `main()`, so the TUI, agents and every subcommand run it. The folder is `<data_dir>/skill/nudo` (`~/.local/share/nudo/skill/nudo`; on Windows `%LOCALAPPDATA%\nudo\skill\nudo`): its own subfolder because on Windows the data and state directories are one and the database is there, and named `nudo` so a link to it carries the skill's name. It never fails: no output and no change to the exit code.
3. **File by file, by content.** A file whose content on disk is equal is left alone; otherwise it is written to a temporary file in the same folder and renamed over (atomic on Unix, replacing on Windows), the theme first and then `SKILL.md`.
4. **`nudo skill path [--json]`** makes sure the files are there and prints the folder, so it can be linked once into an agent's skills folder (`ln -s "$(nudo skill path)" ~/.claude/skills/nudo`). Here a failure is an error. It needs no server.

## Consequences

- Everyone with the binary gets the skill with no Node and no agent, always at the binary's version: after an update the first run rewrites it and a link made once stays valid.
- Every run reads two small files; nothing is written when they are current.
- A read-only data folder leaves the skill missing, silently, until `nudo skill path` reports why.

## Alternatives considered

- **Write to a new folder and rename it over the old one.** Renaming a directory onto a non-empty one fails, and on Windows it does not replace directories.
- **A `.version` file with the crate's version.** A `cargo install` from a branch would keep the old skill until the version is bumped; comparing content has no such gap.
- **A symlink to `skills/nudo` in git.** It breaks on Windows and in clones made by tools that install skills.
- **Creating the link for the user or detecting agents, an uninstall step, an off switch.** Left out: one command to link it is enough, and the files are small.
