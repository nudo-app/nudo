# The TUI offers nudo init in a directory without a project

- Status: Accepted; amends [0011](0011-directory-projects-need-nudo-init.md)
- Date: 2026-12-20

## Context

[0011](0011-directory-projects-need-nudo-init.md) makes a plain directory a project only after `nudo init`, "so that projects are not created by accident". Opening `nudo` (the TUI) in such a directory lands on the inbox, and the user has to leave and run `nudo init`. That clashes with the idea that nudo works for any directory.

## Decision

1. **The CLI asks before the TUI opens**, as plain text on stderr: `There is no project in <path>. Create a project in this folder? [y/N]`. On `y` or `yes` it does what `nudo init` does (with its `project_moved` and `project_exists` errors, shown the same way) and the TUI opens on the new project. Anything else opens the TUI on the inbox, as before. A "no" is not remembered.
2. **When it does not ask:** without an interactive terminal (stdin or stdout is not a TTY), with `--json`, `--all` or `--follow`; in the home directory or in `/`; in a git repo (it already gets its project on resolution); in a directory inside a project; and when the directory looks like a moved project, which the TUI already reports with its hint to `nudo link`. `/tmp` is asked.
3. **Only the TUI asks.** `nudo add` and the other commands keep failing with their hint, because agents and scripts use them. The key convention is the one of `projects rm`, `upgrade` and `uninstall`: `[y/N]`, "no" by default.

## Consequences

A project is still never created without an explicit `y`, so the reason of 0011 holds. `nudo init` stays the way to make one from scripts and other commands.

## Alternatives considered

- **An in-memory project that is created on the server with the first task.** Rejected: a project would appear without anyone saying so, which is what 0011 avoids.
- **A dialog inside the TUI.** Rejected: more work for the same result, since the question is needed before the TUI knows its starting project.
