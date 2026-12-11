# 0109. Terminal.app turns icons off when its font is not a Nerd Font

- Status: Accepted; amends [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) (point 6); amended by [0127](0127-the-icons-row-can-go-back-to-automatic.md) (point 3)
- Date: 2026-12-11

## Context

The icons of the TUI are Nerd Font glyphs. Terminal.app's default font, SF Mono, does not have them, and each one shows as a box with a question mark. [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) point 6 decided on no font detection, because no terminal tells a program its font, and `tui.icons` was on unless the user turned it off.

Terminal.app is the exception: it keeps the font of every profile in its preferences (`com.apple.Terminal`), as an archived `NSFont` whose name is the PostScript name (`Basic` is `SFMonoTerminal-Regular`, a Hack Nerd Font Mono profile is `HackNFM-Regular`). `defaults export com.apple.Terminal -` reads them in about 8 ms and asks for no permission. [0102](0102-terminal-app-keeps-the-plain-underline.md) and [0105](0105-terminal-app-draws-block-glyphs-as-backgrounds.md) already tell Terminal.app apart with `TERM_PROGRAM=Apple_Terminal`.

## Decision

1. **In Terminal.app, the default of `tui.icons` depends on the font.** With `TERM_PROGRAM=Apple_Terminal` and no explicit `tui.icons` (neither in the config file nor in `NUDO_TUI_ICONS`), the default is `false` if the font of the default profile (`Default Window Settings`, `Basic` if missing) or of the startup profile (`Startup Window Settings`) is not a Nerd Font. A profile that does not exist or has no `Font` counts as not a Nerd Font, because Terminal.app draws it with SF Mono.
2. **A Nerd Font is told by its PostScript name**: it contains `nerd`, or a piece split by `-` or a space ends in `NF`, `NFM` or `NFP`.
3. **An explicit value always wins.** The detected value is reported by `nudo config get tui.icons` with source `default`.
4. **Detection is lazy and cached**: it only runs when nothing sets the value, once per run, also across the hot reloads of the settings.
5. **Anything not understood leaves the icons on**: no preferences, an unknown format, another operating system (the preferences are only read on macOS), or any other terminal, tmux or ssh, where `TERM_PROGRAM` is not `Apple_Terminal`. There is no error.

## Consequences

- With the default profile, Terminal.app shows the plain symbols instead of boxes, with no setup.
- If one of the two profiles is a Nerd Font and the other is not, icons are off in the Nerd Font windows too; `tui.icons = true` fixes it.
- A patched font with an odd name is taken for a regular one; `tui.icons = true` fixes it too.
- A font change with the TUI open applies on restart.
- Linux and Windows do not change: the code that reads the preferences is only compiled on macOS.

## Alternatives considered

- **Detect the "?" box.** The terminal does not let a program read what it draws: the cursor position gives the same width with or without the glyph, `DECRQCRA` is not in Terminal.app, and a screenshot needs the screen recording permission.
- **AppleScript (`font name of current settings of front window`).** More precise, since it names the font of the window, but it may ask for the automation permission and takes about 100 ms.
- **Read only the default profile.** A window opened with the startup profile would show the boxes.
