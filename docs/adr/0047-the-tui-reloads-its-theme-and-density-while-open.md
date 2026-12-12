# 0047. The TUI reloads its theme and its density while it is open

- Status: Accepted; amends [0045](0045-the-tui-colours-come-from-an-embedded-theme.md); amended by [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) (`tui.icons` reloads too) and [0089](0089-the-tui-also-reloads-blink-stage-pill-key-hints-and-author.md) (`tui.blink`, `tui.stage_pill`, `tui.key_hints`, `author`) and [0092](0092-the-tui-changes-its-language-while-it-is-open.md) (`lang`) and [0110](0110-the-tui-follows-the-terminal-and-a-late-answer-is-never-a-key.md) (the terminal is queried again) and [0134](0134-the-theme-row-opens-a-searchable-list-that-previews.md) (the open TUI draws the theme under the picker's selection)
- Date: 2026-11-17

## Context

[0045](0045-the-tui-colours-come-from-an-embedded-theme.md) point 2 says the theme is "loaded at startup. There is no hot reload", and rejects hot reload as "more machinery for a file nobody edits while the TUI is open". Once themes are files the user writes (`tui.theme`, user themes, `tui.density`), that is the file edited most while the TUI is open: the result is only seen by restarting. Point 8 of 0045 also installs the chosen theme in `OnceLock`s (`theme::install`), which cannot be replaced.

The work came in two parts (#598): the watcher, the message and the density first, then the theme.

## Decision

1. **What reloads.** A change to `tui.theme` or `tui.density` in `config.toml`, or to any `*.toml` file in the themes folder, is applied to the open TUI in under a second. The whole folder is watched, not only the `extends` chain of the theme in use, because a new theme may override an embedded one. The other keys (`tui.icons`, `lang`, `server`, `token`, `author`, `autostart`) still need a restart. The terminal is not queried again: what was detected at startup (light or dark, 24-bit colour, background) is kept and only the styles change.
2. **Who watches.** A thread in `tui/runtime/settings.rs`, with the shape of `follow.rs`, polls a fingerprint (path, modification time and length) of the config file and of each `*.toml` in the themes folder every 250 ms, so additions and removals are noticed too. When the fingerprint changes it waits until it repeats unchanged on the next tick and only then loads, so a half-written file is never read. It is not spawned without a config path. The paths are parameters of `spawn`, so tests use temporary folders, and `std::fs` stays in `runtime/` (ADR 0035).
3. **What it sends.** `BgMsg::Settings(Result<Settings, String>)`, only if the result differs from the last one sent (the settings the TUI started with, at first). A `touch` sends nothing, and two consecutive errors with the same text give a single warning. The `String` is the error already formatted: the theme's arrives translated, the config's in English from `nudo-core`, as at startup.
4. **Environment.** Variables win as at startup, because the thread loads through `Config::load`: with `NUDO_TUI_DENSITY` the density does not change, and with `NUDO_TUI_THEME` the theme's name is fixed but its content keeps reloading. An invalid `config.toml` warns even if the environment fixes both keys.
5. **Errors while running.** An invalid config, an unknown density or an invalid or missing theme or an `extends` cycle keeps everything as it was, and the footer says so (`tui-settings-reload-failed`, with the error last so that the footer cuts only the detail). The next change reloads again. A deleted `config.toml` counts as empty, as at startup, and a broken file in the themes folder that the current theme does not use changes nothing. Startup stays strict: a theme that fails to load still stops the TUI (0045 point 7).
6. **Styles.** `Theme` stays `Copy` and keeps `styles: &'static Styles`. The `OnceLock`s of the installed theme (`theme::install`) go away. A reloaded theme leaks its `Styles` with `Box::leak` (about 340 B per applied edit), and only if they differ from the current ones; the default theme keeps its fixed `OnceLock`, and startup takes the same path as a reload, without querying the terminal again. `Styles` is not carried by value because at about 340 B `clippy::large_types_passed_by_value` would fail on every `theme: Theme` passed by value.

## Consequences

- Amends point 2 of 0045 (the theme is not read only at startup) and, from point 8, what it says about the `OnceLock`s and `theme::install` and about where the styles come from.
- Revisits the two alternatives 0045 rejected. Hot reload is no longer rejected. `Box::leak` is accepted, but only for reloaded themes: 0045 rejected it for the default theme, which has a fixed `OnceLock`, and the reason here is that a reloaded theme has no fixed place to live.
- Built in two parts (#598). The first (watcher, message, density) came with this record. The second removed `install` and `installed`, added `Theme::restyled` and made `Settings` carry the loaded theme, so a change to a theme applies to the open TUI and a broken theme keeps everything as it was and warns.
- The poll costs a few `stat` calls every 250 ms while the TUI is open.
- A restore that keeps the modification time and the length of a file (`cp -p`, `tar -x`) is not noticed, and neither is an edit that keeps the length and lands within one timestamp tick of the previous one on a filesystem with coarse timestamps (accepted limitations).

## Alternatives considered

- **Watching only the `extends` chain.** A theme that appears and overrides an embedded one, or becomes the target of an `extends`, would be missed.
- **`notify`/inotify.** A dependency and a platform-dependent backend for a handful of files; polling is what `follow.rs` already does.
- **Applying a successful load immediately, without waiting for a second equal fingerprint.** It can read a half-written file.
- **`Styles` by value in `Theme`.** It breaks `large_types_passed_by_value` in CI.
- **Making the `OnceLock`s replaceable.** A `OnceLock` is set once; a lock around it would make every colour lookup pay for it.
