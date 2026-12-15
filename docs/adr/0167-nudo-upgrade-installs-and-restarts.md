# 0167. `nudo upgrade` installs and restarts

- Status: Accepted; amends 0161 and 0163
- Date: 2026-12-15

## Context

nudo is installed in three ways that update differently (ADR 0155, 0158): the cargo-dist installer, Homebrew and `cargo install`. ADR 0161 left the update to the user: the TUI names the command and installs nothing. Updating also means replacing `nudod`, which may be running, and restarting it so the new version answers; the API-level warning (ADR 0051) stays on until someone does it, and a `nudo` already open keeps running an executable that is gone. One command should do all of it, on macOS, Linux and Windows.

## Decision

1. **`nudo upgrade` updates `nudo`, and `nudod` if one is installed beside it, through the channel that installed them, and leaves the new `nudod` running.** The channel is `install_channel::detect()`:
   - Homebrew: `<prefix>/bin/brew upgrade nudo [nudod]`, with `brew`'s own `brew update` first (nudo does not set `HOMEBREW_NO_AUTO_UPDATE`). Without it a tap that was not fetched yet would answer "already up to date".
   - crates.io: `cargo install nudo [nudod] --locked`, with the `cargo` next to the running binary, else the one in `$CARGO_HOME/bin` (`~/.cargo/bin`), else the one in the `PATH`.
   - dist installer: each app's installer is downloaded from `releases/latest/download/{nudo,nudod}-installer.{sh,ps1}` with `ureq` into a temporary folder and run from there with `sh` (or `powershell -NoProfile -ExecutionPolicy Bypass -File` on Windows), never piped into a shell, so the exit code is the script's own.
   - `Unknown` (a development build, an archive downloaded by hand): an error, since nothing says how it was installed.
2. **It asks, unless told not to.** In a terminal it lists the commands and asks `[y/N]`; `-y` skips the question, and `--json` never asks. Without a terminal and without `-y` it is a usage error rather than a guess.
3. **A failing command stops everything.** The children run with the terminal's own handles (with `--json` their output goes to stderr, so stdout keeps the one JSON answer). The first one that fails ends the run with its exit code, and `nudod` is not touched.
4. **The server is restarted only after all of it worked.** With a server on this machine, `autostart::restart_local` stops it and starts the new one, and `/health` is asked for its version: "nudo vX · nudod vX running". With autostart off the old one is left running and the user is told to restart it. A server on another machine is not touched: the text says it is updated where it runs. Only `nudo upgrade` restarts `nudod`; the server does not watch its own file.
5. **`nudo upgrade --check` installs nothing.** It prints the current version, the latest, the channel and the commands that would run (`--json`: its own `Serialize` type, not a wire type), and exits with 0 if `nudo` is up to date and 1 if there is a newer release. `nudo upgrade` asks GitHub itself, with no daily limit and whatever `update_check` says: it was asked for.
6. **The path of `nudo` after an update is `install_channel::stable_exe()`.** With Homebrew it is `<prefix>/bin/nudo`, since the keg the running binary lives in is removed by the update; elsewhere `current_exe()` without the ` (deleted)` Linux adds to a replaced file, and, on Windows, without the `.<pid>.old` of point 7. `autostart` looks for `nudod` beside it.
7. **Windows.** A running `nudo.exe` cannot be overwritten, nor can the `nudod.exe` the server has open. `nudo upgrade` stops the local server, renames `nudo.exe` to `nudo.exe.<pid>.old` and only then runs the installer; if a step fails it puts the file back and starts the server it stopped. Every `nudo` that starts on Windows deletes the `nudo.exe.*.old` files beside it, best effort: one still in use stays until the next start.
8. **The installers are told where they installed before, and to leave the shell alone** (see the next section): `<APP>_INSTALL_DIR` from the `install_prefix` in that app's receipt (`<APP>_UNMANAGED_INSTALL` for a `flat` one), and `<APP>_NO_MODIFY_PATH=1`.
9. **The TUI follows** (built in the next two tasks, not yet): `u` in the versions dialog confirms and runs `nudo upgrade -y`, with the number of drafts that will be lost (they are discarded), and relaunches itself; a TUI that was not the one updating notices that its executable changed and offers `r` to relaunch. This changes point 1 of ADR 0161, "the TUI installs nothing", and point 5 of ADR 0163, "the TUI still installs and restarts nothing", and the command that the dialog shows becomes `nudo upgrade` (point 3 of 0163).
10. **The code.** `upgrade/plan.rs` is pure (channel, system and what is installed in, the steps out; finding `brew` and `cargo`), `upgrade/run.rs` runs them and checks the new server, `upgrade/windows.rs` has the `.old` names and the cleanup, and `commands/upgrade.rs` talks to the machine through a `Host`, so that the order of asking, running and restarting is tested without installing anything. `fetch_latest` and the comparison of versions moved from `tui/runtime/update_check.rs` and `tui/shared/update.rs` to `latest_release.rs`, which the TUI and the command share.

## What the dist installers do

Read in the installers of release v0.2.0, which `dist` 0.34.0 generated (`dist-workspace.toml`; the receipt says `"provider":{"source":"cargo-dist","version":"0.34.0"}`), and in the scripts of both apps:

- **Checksum.** The `.sh` installer carries the SHA-256 of each archive and verifies the download with `sha256sum` (`verify_checksum`); if `sha256sum` is not installed it prints "skipping sha256 checksum verification" and goes on. The `.ps1` installer verifies nothing: it downloads the `.zip`, expands it and copies the binaries (there is no `Get-FileHash` or comparison in it). So on Windows the trust is TLS to `github.com` alone, which is what the command a user types by hand already was (ADR 0161, "Install the update from the TUI"). On Unix the checksum sits in the same file as the download, so it catches a damaged or mismatched archive, not a compromised release. Each installer is pinned to its own version: it downloads from `releases/download/v<version>`, so the `latest` installer and its archives cannot disagree.
- **Install directory.** `NUDO_INSTALL_DIR` for `nudo` and `NUDOD_INSTALL_DIR` for `nudod` (the older generic `CARGO_DIST_FORCE_INSTALL_DIR` is the fallback and is not used, as it would apply to both). Its value is the directory that has `bin` inside: with it set, the installer forces the layout `cargo-home` and writes into `<dir>/bin`, which is what `install_prefix` in the receipt holds for the default install (`$CARGO_HOME` or `~/.cargo`) and for the `cargo-home` and `hierarchical` layouts. A receipt with the layout `flat` records the `bin` folder itself as the prefix; there the variable is `<APP>_UNMANAGED_INSTALL`, which installs into that folder as it is. The receipts are `<config>/nudo/nudo-receipt.json` and `<config>/nudod/nudod-receipt.json` (`$XDG_CONFIG_HOME`, else `~/.config`, or `%LOCALAPPDATA%` on Windows), the same place `install_channel` already looks for the first. A `nudod` with no receipt of its own takes the prefix of the `nudo` one, since the same installer put both there; with neither, the installer's default applies.
- **Shell profile.** With `<APP>_NO_MODIFY_PATH=1` the `.sh` installer skips `add_install_dir_to_path` and the other profile writes (`.profile`, `.bashrc`, `.zshrc`, fish) and the `.ps1` skips `Add-Path`, which edits the user's `Path` in the registry. Both also skip it when the install directory is already on the `PATH`. The one side effect: the receipt is rewritten with `"modify_path":false`, which nothing in nudo reads (`install_channel` only checks that the file exists).

## Consequences

- One command updates everything on all three channels and the `nudod` that answers is the new one; the API-level warning goes away without a manual `nudo stop`.
- On Windows the dist channel is installed without checking a hash. It is the same trust as running the installer by hand, and it is written down here, not hidden; the fix is for the release to publish the hash where the `.ps1` can check it, which would be a change to cargo-dist's template or a hash `nudo upgrade` itself verifies.
- `nudo upgrade` runs scripts and package managers with the user's permissions and the network; the question before it, and `-y` only when the user wrote it, are what stand between a keystroke and that.
- The first update to a version that has `nudo upgrade` is still manual: the version running does not have it.
- With Homebrew and crates the older `nudo` may keep running after the update until it is restarted; the new `nudod` is already the one that answers.
- Point 9 is built by later tasks; until then the TUI keeps showing the manual command.

## Alternatives considered

- **axoupdater** (and `install-updater = true`, the `nudo-update` binary of cargo-dist). Rejected again for the reasons of ADR 0161: tokio with its `full` features and reqwest next to `ureq`, and it knows only the installer's receipt, not Homebrew or crates.io. `install-updater` stays off in `dist-workspace.toml`.
- **`nudod` restarting itself when its file changes.** The server would make a decision about its own life that nobody asked for, on every channel and every system; the command that installed the update is the one that knows it is time.
- **Piping the installer into a shell** (`curl ... | sh`). The exit code would be the shell's, and a download that stops halfway could run a script cut in the middle; a file in a temporary folder is run whole or not at all.
- **Leave the shell-profile edit on.** The installer would append to the profile again on every update if the install directory were not already on the `PATH`; the first install made that choice.
- **`HOMEBREW_NO_AUTO_UPDATE=1` for speed.** A tap that was not updated would report nothing to do right after a release.
