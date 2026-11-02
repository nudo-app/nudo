# Proposal: distribution and installation

How to install `nudo` and `nudod` on macOS, Linux and Windows without compiling them, with a `curl … | sh` one-liner and its PowerShell equivalent.

## Current state

- It only installs from source: rustup and `cargo install --path crates/nudo-cli` and `crates/nudod`. The binaries end up in `~/.cargo/bin`.
- **macOS and Linux** work: local mode with `nudod` auto-start and, on Linux, a server with Docker Compose.
- **Windows** compiles, but it would not work:
  1. **Paths:** `home()` in `crates/nudo-core/src/config.rs` only reads `HOME`, which does not usually exist on Windows (there it is `USERPROFILE`). Without it there is no configuration, database or log. It should use `%APPDATA%` and `%LOCALAPPDATA%`, for example with the `dirs` crate.
  2. **Auto-start:** in `crates/nudo-cli/src/autostart.rs`, the way of detaching `nudod` from the terminal (`process_group`) only exists on Unix. Windows needs `DETACHED_PROCESS` or `CREATE_NO_WINDOW` so that it neither opens a console nor closes with it.
  3. **Shutdown:** `nudod` only listens for Ctrl+C on Windows. `nudo stop` works because it goes over HTTP (`/shutdown`), but the final copy is lost if Windows closes it some other way.

## One-line installers

macOS and Linux:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/<user>/nudo/releases/latest/download/nudo-installer.sh | sh
```

Windows (`irm` downloads the script and `iex` runs it; `-ExecutionPolicy Bypass` keeps the script execution policy from blocking it):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/<user>/nudo/releases/latest/download/nudo-installer.ps1 | iex"
```

uv, Bun and Deno install the same way. To update, run the same line again.

### What each script does

1. Detects the system and processor (`uname` in `sh`; in PowerShell, `$env:PROCESSOR_ARCHITECTURE`).
2. Downloads the right archive from the release: a `.tar.gz` on macOS and Linux, a `.zip` on Windows.
3. Verifies its checksum.
4. Copies `nudo` and `nudod` to a user folder, without sudo or administrator rights: `~/.local/bin` on macOS and Linux, and `%LOCALAPPDATA%\nudo\bin` on Windows.
5. Adds that folder to the `PATH` if it is missing. On Windows the user's `PATH` is changed, not the system's (`[Environment]::SetEnvironmentVariable(..., "User")`). A new terminal is needed for it to take effect.

### Windows specifics

- **No signing:** when downloaded with `irm`, the `.exe` does not get the "downloaded from the Internet" mark, so SmartScreen usually does not warn. Defender can still scan it, and occasionally gives false positives on new unsigned binaries.
- **ARM:** also compile `aarch64-pc-windows-msvc`, or let ARM laptops use the x86_64 version, which works emulated.

## Tool: dist

Do not write the scripts by hand; use [dist](https://github.com/axodotdev/cargo-dist) (formerly cargo-dist), the de facto tool for this in Rust. With `dist init`:

- It generates a CI workflow that, when a `v0.x.y` tag is created, builds for each system and processor and publishes the release.
- It generates and uploads `nudo-installer.sh` and `nudo-installer.ps1`, with checksums and `PATH` handling taken care of.
- Optionally, also a Homebrew formula and an `.msi`.

Targets:

| System | Targets |
|---|---|
| macOS | `aarch64-apple-darwin`, `x86_64-apple-darwin` |
| Linux | `aarch64-unknown-linux-musl`, `x86_64-unknown-linux-musl` (static, like the Docker image) |
| Windows | `x86_64-pc-windows-msvc` and, optionally, `aarch64-pc-windows-msvc` |

### Where it builds

dist generates CI for **GitHub Actions**. Making releases on Forgejo would mean adapting the workflow to Forgejo Actions and having macOS and Windows runners. The simplest route is to build and publish the releases on GitHub and keep developing on Forgejo.

## Other related pieces

- Publish the Docker image to a registry (ghcr.io), so it does not have to be built with `build: .`.
- `nudod service install` to keep `nudod` always on: launchd (macOS), systemd (Linux) and a Windows service.
- Later on, the packages for the Flutter desktop app. Packaging and signing are still to be decided.

## Proposed order

One branch with two commits:

1. Windows support: paths with `%APPDATA%`/`%LOCALAPPDATA%` and starting `nudod` detached from the console.
2. `dist init`: release workflow and `sh` and PowerShell installers.
