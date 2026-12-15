# Changelog

The English copy of the release notes the TUI shows (`w`). A test keeps it identical to them; see [docs/release.md](docs/release.md).

## v0.3.0

**`nudo upgrade` updates nudo**

It updates nudo and nudod through the channel they were installed with (Homebrew, cargo or the installer) and restarts the local server. `u` in the versions dialog (`v`) does it from the TUI and relaunches it in the same place.

**A running nudo notices updates**

When its binary is updated underneath an open TUI, the header shows ↻ and the new version. Press `r` in the versions dialog (`v`) to relaunch it.

**More stage colours, tidier factory**

The stage colour picker offers 18 more fixed colours, and the factory view hides the stages that have no tasks.
