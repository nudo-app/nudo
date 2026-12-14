# 0156. nudo runs on Windows: native paths, `explorer.exe`, a detached daemon and a Windows CI job

- Status: Accepted (not implemented); amends [0033](0033-tui-opens-web-links-on-a-plain-click.md) §2 and [0152](0152-ci-and-the-image-are-built-on-github-actions.md) §1
- Date: 2026-12-14

## Context

nudo builds and runs on macOS and Linux. The code already avoids Unix-only dependencies where it can (`nix` and `signal-hook` only on Unix, `EXE_SUFFIX` for the daemon's name, crossterm for the terminal), but several places assume a Unix system:

- Config, data and state directories come from `XDG_*_HOME` or else `HOME`. In PowerShell neither exists, so they resolve to nothing; in Git Bash `HOME` exists, so the same person would get two databases depending on the shell.
- The TUI opens links with `open` on macOS and `xdg-open` elsewhere (0033 §2).
- `nudo` starts `nudod` in its own process group only on Unix; on Windows, Ctrl-C or closing the console would kill the daemon. `nudod` waits for no signal outside Unix.
- The repository has no `.gitattributes`. A checkout with CRLF line endings (Git for Windows, `actions/checkout` on a Windows runner) puts `\r` into `V1__init.sql`, and refinery checksums a migration's SQL without normalizing it: that binary would reject a database created on Linux or macOS. The architecture test on migrations ignores `\r`, so it would not notice.
- 0152 §1 pins the CI jobs to `ubuntu-24.04`, so nothing proves that a change keeps working on Windows.

Windows binaries come from the distribution channel of 0155, which this record adds a target to.

## Decision

1. **Paths.** Config is `%APPDATA%\nudo\config.toml`. Data and state are in `%LOCALAPPDATA%\nudo\`: the database does not go in the roaming profile, which is copied between machines and would carry a SQLite file in use. The precedence is the same on every system: `NUDO_CONFIG`, then `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_STATE_HOME` if set (and not empty), then the platform's folders. `HOME` is never read on Windows, so Git Bash and PowerShell share the same files. `~` in a path (`expand_tilde`, `tilde`) means `std::env::home_dir()`, and the backup command uses it too instead of reading `HOME`.
2. **Opening links.** On Windows, `explorer.exe <url>`, with the address as its one argument and no shell, like `open` and `xdg-open` (0033 §2). The address starts with its scheme and is printable ASCII, so it cannot be read as an option or a path. This amends 0033 §2, "`open` on macOS, `xdg-open` elsewhere". The rest of 0033 does not change.
3. **Autostart.** `nudo` starts `nudod` with the creation flags `CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW`: the daemon does not receive the console's Ctrl-C, does not die when the console closes, and opens no window of its own.
4. **Shutdown.** `nudod` shuts down cleanly (the same path as `SIGTERM` on Unix) on Ctrl-Break, Ctrl-Close and Ctrl-Shutdown, through tokio's Windows signals. `nudo stop` keeps working as it does today.
5. **Line endings.** A `.gitattributes` makes the repository LF on every system (`* text=auto eol=lf`), and checks out `*.sql` as LF regardless of `core.autocrlf`. The reason is the refinery checksum above: the SQL embedded in a binary built on Windows must be byte-equal to the one built elsewhere.
6. **CI.** `ci.yml` gets a Windows job on `windows-2025` that builds and tests the workspace. It is required, as part of the `check` gate, once its tests are green. This amends 0152 §1, which pins the jobs to `ubuntu-24.04`: the Windows job is the exception, and the rest stay as they are. Actions stay pinned by commit SHA and the default permission stays `contents: read`.
7. **Targets.** `x86_64-pc-windows-msvc` only, built on a native runner and added to the cargo-dist targets of 0155 §2 (the archive is a `.zip` with `nudo.exe` and `nudod.exe`, and cargo-dist supplies a PowerShell installer). This is the maintainer's decision of 2026-12-14. ARM64 is for later. This ADR does not name a cargo-dist version.
8. **Permissions.** The config file's mode `0600` and the directory fsync are Unix only. Under `%APPDATA%` the profile's ACL already limits access to the user, so nudo sets nothing on Windows.

## Consequences

- One person has one database on Windows, from any shell.
- A link click on Windows opens the default browser through `explorer.exe`; as with `xdg-open`, how the opener ends is not watched.
- The Windows job is an extra required check, and its cache and run time add to every pull request.
- Not built yet. Paths, the opener, autostart, shutdown, `.gitattributes`, and the Windows CI job do not exist. Also pending: reading a local remote like `C:/repos/x` as a path, not as scp with host `C`, in project identity; the `\\?\` prefix `canonicalize()` returns; the editor's fallback, which is `vi`; and the tests that assume a Unix (`sh`, `kill`, `HOME`).
- Out of scope: winget and scoop, an MSI, a Windows service, ARM64, the author's name from the system, and detecting cloud folders on Windows.

## Alternatives considered

- **Keep `HOME` as a fallback on Windows.** Rejected: Git Bash sets it and PowerShell does not, so the database would depend on the shell.
- **The database in `%APPDATA%`.** Rejected: the roaming profile syncs between machines, and a live SQLite file must not.
- **`cmd /c start` or `ShellExecute` through a shell.** Rejected: `start` parses the address, and `&` or `^` in a URL change its meaning. `explorer.exe` takes it as one argument.
- **Fix the CRLF only in CI, with `git config core.autocrlf false`.** Rejected: every contributor on Windows and every source build would still hit it. A `.gitattributes` fixes it for all of them.
- **Normalize the SQL before the checksum.** Rejected: it would change how every existing database is checksummed. 0153 shows how costly a migration change is.
- **A Windows service for `nudod`.** Rejected for now: autostart from `nudo` is how it starts on the other systems.

Note (2026-12-14): the dist target `x86_64-pc-windows-msvc`, with a `.zip` archive and the PowerShell installers, is built by the Release workflow (#20).
