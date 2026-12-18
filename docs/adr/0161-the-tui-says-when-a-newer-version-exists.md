# 0161. The TUI says when a newer version exists

- Status: Accepted, amended by 0167 and by [2026-12-18-the-tui-checks-for-a-newer-version-every-two-hours](2026-12-18-the-tui-checks-for-a-newer-version-every-two-hours.md)
- Date: 2026-12-15

## Context

Someone who installed nudo has no way to learn that a newer version exists, other than looking at the repository. nudo is installed in three ways that update differently (ADR 0155, 0158): the cargo-dist installer, Homebrew and `cargo install`. The release notes shown after an update (ADR 0162) already depend on knowing which one this binary came from.

## Decision

1. **The TUI only says it; it installs nothing.** The header shows `v<X.Y.Z> available` and, when there is room, the command that updates this installation: `brew upgrade nudo` for Homebrew, `cargo install nudo --locked` for crates.io, and for the installer, "run the installer again" with the URL of `releases/latest/download/nudo-installer.sh` (`.ps1` on Windows). When a `nudod` is installed beside this `nudo` (`install_channel::nudod_installed`: in the same folder, which is `~/.cargo/bin` for cargo and the installer, or in the `bin` of the Homebrew prefix), the command names it too, in every channel: `brew upgrade nudo nudod`, `cargo install nudo nudod --locked`, and "run the nudo and nudod installers again" with the URL as a shell pattern, `.../download/{nudo,nudod}-installer.sh`, to keep the line short (on Windows, where PowerShell does not expand the pattern, the URL of the latest release, with both scripts). An old `nudod` would leave the API-level warning on.
2. **The channel is `install_channel::detect()`.** The command is chosen from it. With `Unknown` (a development build, an archive downloaded by hand) nothing is asked and nothing is shown, as for the release notes (ADR 0162).
3. **The check is on by default and is made by the TUI alone.** A thread with `ureq` sends one `GET https://api.github.com/repos/nudo-app/nudo/releases/latest` with `User-Agent: nudo/<semver>`, a total timeout of 5 seconds, and reads only `tag_name`. Nothing else is sent: no identifier, no installation id, no configuration. The CLI, `--json`, `nudod` and the other `nudo` commands never ask.
4. **At most one request a day.** `last_update_check` (seconds since the epoch) and `latest_version` are kept in `tui.json`, with `#[serde(default)]`. A start within 24 hours of the last check makes no request, and a version already known to be newer is shown from `tui.json`. A failed request (no network, a 403 from GitHub's rate limit, a 404, a body that is not what was expected) says nothing, keeps the last known version and counts as a check: the next one is a day away. A clock set back makes the check due.
5. **Only the semver counts.** The tag is read without its `v`, and `nudo_core::VERSION` without its `+commit`, and they are compared with the `semver` crate. A latest version that is a pre-release, or that cannot be read, is not news, and a local version newer than the published one shows nothing (`releases/latest` already leaves pre-releases out).
6. **Two switches.** `update_check = false` in `config.toml` (`NUDO_UPDATE_CHECK=false`, like the other boolean keys) and `NUDO_NO_UPDATE_CHECK`, set to anything but empty or `0`, which wins over the file.
7. **The code.** `tui/shared/update.rs` holds what is pure: when a check is due (`Update::is_due`), the comparison, the reading of the answer and the command of each channel. `tui/runtime/update_check.rs` is the thread and the request; the request and the clock are handed to it, so a test never reaches the network. The answer comes back as `BgMsg::Update` through the TUI's one background channel, and the notice is `tui/view/update_notice.rs`, laid out with the API-level warning on the right of the header: they take what room is left and never decide the layout.

## Consequences

- nudo makes a request to GitHub, which learns the IP of whoever starts the TUI, once a day at most. The setting and the variable turn it off, and the README and `docs/configuration.md` say so.
- The check is on by default and the user can turn it off; a nudo with no network, or behind a proxy that refuses GitHub, never shows the notice and never complains.
- A new release is noticed the next day at the latest, not at once.
- A user of the installer who sees the notice copies the command from the screen; there is no key that runs it.

## Alternatives considered

- **Install the update from the TUI.** Out of scope for now. The PowerShell installer of v0.2.0 verifies no hash, Windows locks the running `nudo.exe`, and a binary replaced under a running daemon is a second thing to get right.
- **Use axoupdater** (the library behind cargo-dist's `install-updater = true`). Its blocking API pulls in tokio with its `full` features and reqwest, a second HTTP stack beside `ureq` (ADR 0155), and it only knows the installer's receipt, not Homebrew or crates.io.
- **Ask on every start.** GitHub rate-limits unauthenticated requests by IP, and a daily answer is enough for a notice.
- **Ask from `nudod` or from the CLI.** The server would make requests nobody started, and the CLI's output, `--json` included, would have to carry a notice or leave it out.
- **Off by default.** Nobody would see the notice, which is what it is for.
