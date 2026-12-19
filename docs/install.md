# Install

nudo is two binaries: `nudo` (the CLI and terminal UI) and `nudod` (the server). Install both: `nudo` looks for `nudod` next to itself or on your `PATH`, and starts it when nothing answers. Pick one way.

Prebuilt binaries exist for macOS and Linux, on arm64 and x86_64, and for Windows on x86_64. Windows ARM64 has no binaries yet.

## Homebrew

On macOS and Linux, from the [nudo tap](https://github.com/nudo-app/homebrew-tap).

```sh
brew install nudo-app/tap/nudo nudo-app/tap/nudod
```

Homebrew 7 trusts third-party formulae one by one: the first install asks once for each (press `y`) and remembers the answer, so `brew upgrade` and `nudo upgrade` keep working. Use the full names (`nudo-app/tap/nudo`): Homebrew does not load a short name from a tap it does not trust. To trust the whole tap instead, run `brew trust nudo-app/tap` before installing. Older Homebrew has no trust step.

In scripts and CI, with no terminal to ask, the same command installs both formulae without a prompt and remembers the trust too.

Update with `nudo upgrade`, or `brew upgrade`.

## Installer scripts

From the [latest Release](https://github.com/nudo-app/nudo/releases/latest), one script per binary. They install into `~/.cargo/bin` (or `$CARGO_HOME/bin`) and add it to your `PATH` if needed:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.sh | sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/nudo-app/nudo/releases/latest/download/nudod-installer.sh | sh
```

## Windows

In PowerShell, from the [latest Release](https://github.com/nudo-app/nudo/releases/latest), one script per binary. They install into `%USERPROFILE%\.cargo\bin` (or `%CARGO_HOME%\bin`) and add it to your `PATH` if needed; open a new terminal afterwards:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.ps1 | iex"
powershell -ExecutionPolicy Bypass -c "irm https://github.com/nudo-app/nudo/releases/latest/download/nudod-installer.ps1 | iex"
```

You can also unzip `nudo-x86_64-pc-windows-msvc.zip` and `nudod-x86_64-pc-windows-msvc.zip` from the Release into one folder on your `PATH`. `cargo binstall` and `cargo install` work on Windows too.

## cargo binstall

Downloads the same prebuilt binaries, with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

```sh
cargo binstall nudo nudod
```

## cargo install

Builds from [crates.io](https://crates.io/crates/nudo). You need Rust, which you can install with [rustup](https://rustup.rs) (per user, no sudo):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install nudo nudod
```

## From the repo

Clone it, then, with Rust installed as above:

```sh
cargo install --path crates/nudo-cli
cargo install --path crates/nudod
```

## After installing

The binaries go to `~/.cargo/bin`, which rustup and the installer scripts add to your `PATH`. Open a new terminal, or run `source ~/.cargo/env`, and `nudo` works from any directory.

## Updating

Run `nudo upgrade`, which uses the channel that installed nudo, or run the same commands again (`cargo binstall` and `cargo install` also take `--force`).

The TUI tells you in its header when a newer version exists, with the command to update it. For that it asks GitHub for the latest release, at most every two hours while the TUI is open; turn it off with `update_check = false` in `config.toml` or `NUDO_NO_UPDATE_CHECK=1` ([configuration](configuration.md)). It installs nothing by itself: press `u` in the versions dialog (`v`) to run `nudo upgrade` and relaunch the TUI in the same place, and if the binary is updated while the TUI is open, the header shows a `↻` notice and `r` relaunches it.

## Uninstalling

Run `nudo uninstall`. It shows what it will do and asks first, then:

- removes the skill link at `~/.claude/skills/nudo` (on Windows, `%USERPROFILE%\.claude\skills\nudo`) if it points to nudo's skill;
- stops the local `nudod`;
- removes `nudo` and `nudod` the way each was installed: `brew uninstall` for Homebrew, `cargo uninstall` for `cargo install`, `cargo binstall` and installs from the repo, and deleting the files for the installer scripts and the Windows zip;
- deletes the installer receipts and the skill's files.

Your tasks, settings and backups stay. `nudo uninstall --purge` deletes them too ([where files live](configuration.md#where-files-live)); to keep a copy first, run `nudo export > nudo.json`. `nudo uninstall --dry-run` only shows what would be removed, and `-y` skips the question.

It never deletes:

- a `backup.dir` you chose, or a database you pointed `NUDO_DB` at; `--purge` lists them for you to remove;
- links to the skill in other agents' folders;
- the `PATH` line the installer added to your shell profile, which rustup uses too;
- a server on another machine or in Docker. If this device is paired with one, revoke it from another device with `nudo device revoke`.

On Windows, `nudo.exe` cannot delete itself while it runs: it is deleted as soon as `nudo uninstall` ends, so close any other nudo first.

If `nudo` no longer runs, remove it by hand the way you installed it:

```sh
brew uninstall nudo-app/tap/nudo nudo-app/tap/nudod   # Homebrew
cargo uninstall nudo nudod                            # cargo install, cargo binstall, from the repo
```

With the installer scripts or the zip, delete `nudo` and `nudod` from the folder they went to (`~/.cargo/bin` by default) and the receipts in `~/.config/nudo` and `~/.config/nudod` (on Windows, `%LOCALAPPDATA%\nudo` and `%LOCALAPPDATA%\nudod`). The folders with your data are listed in [where files live](configuration.md#where-files-live).
