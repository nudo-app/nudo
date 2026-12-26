# 0033. The TUI opens web, mail and file links on a plain click

- Status: Accepted; amends 0032; amended by [0156](0156-nudo-on-windows.md) (§2 opener on Windows) and [2026-12-25-the-tui-asks-before-opening-a-file-that-can-run](2026-12-25-the-tui-asks-before-opening-a-file-that-can-run.md) (§1 and §5, file links)
- Date: 2026-11-13

## Context

0032 made the web, mail and file links in notes and comments OSC 8 hyperlinks and left opening them to the terminal (point 5): "nudo does not open links". Under mouse capture, the terminal only keeps the clicks made with its bypass modifier (cmd+click in iTerm2 and Ghostty, shift+click in others), so a plain click on a web link did nothing, while a plain click on a link to another task followed it (#523). The address of a web link is no longer on screen, so `f`/`F` and `enter`, which only chose and followed task links (#525), could not reach it either (#526).

## Decision

1. **What opens.** A plain click (the button released where it went down, without a drag) on a web, mail or file link, or `enter` on the one `f`/`F` chose, opens it. The link's address is the one `target` (0032 point 2) let through: an `http`, `https`, `mailto` or `file` URL of printable ASCII only. File links open like the others, by the user's decision: the same click with the terminal's modifier would open them anyway.
2. **Through the system's opener, never through a shell.** `open` on macOS, `xdg-open` elsewhere, with the address as its one argument (`tui/runtime/opener.rs`). The address always starts with its scheme, so it cannot be read as an option. nudo does not wait for it: a thread of its own waits for the child so that it leaves no zombie. Only a failure to start the opener is reported, in the footer; how it ends is not watched.
3. **Through `Io`.** The app never launches anything: it leaves the address for the event loop, as it leaves text for the clipboard, and the loop hands it to `Io::open_url`. `Tty` runs the opener; the tests' `FakeIo` records the address, or fails on request.
4. **Over SSH, copy.** When `SSH_CONNECTION`, `SSH_CLIENT` or `SSH_TTY` is set and not empty when the TUI starts, the opener would run on the server. A click or `enter` then copies the address with OSC 52, which reaches the user's clipboard over SSH too, and the footer says why; the terminal's modifier-click still opens the link where the user sits.
5. **Modifiers stay the terminal's.** A release with `shift`, `alt` or `ctrl` held does not open a web link: terminals that bypass mouse capture with one of those open the link themselves, and nudo must not open it a second time. Task links keep following on any click.
6. **`f`/`F` and `enter` cover every link.** `f`/`F` step through all the links the detail drew, task links and web links alike, in reading order; a link wrapped over several rows is one stop and shows reversed on all of them. `enter` follows a task link, or opens (or, over SSH, copies) a web link.

## Alternatives

- **Only `http`, `https` and `mailto`, with `file:` copied.** A file link can lead to something that runs (an `.app` or a `.command` on macOS, a `.desktop` file under `xdg-open`), and a plain click is easy to make by accident. Rejected by the user: a file link opens as the terminal's modifier-click would open it.
- **Doing nothing over SSH.** Leaves the click without any effect; copying gives the user the address on the right machine.
- **A shell, or `$BROWSER`.** A shell parses the address; `$BROWSER` covers only web pages and is rarely set. The system's opener takes every scheme here and the user's choice of application.

## Consequences

- A plain click and `enter` open web, mail and file links; nothing changes for terminals' modifier-clicks.
- A terminal that reports cmd+click as a plain click (SGR mouse reporting has no bit for super) would open the link twice. If one in use does, a `tui.open_links = false` setting is the follow-up.
- An SSH environment left stale inside tmux or screen (a session started locally and attached over SSH, or the other way round) makes the wrong choice: a copy is harmless, and opening fails visibly or opens on the server's desktop.
- `xdg-open` exits non-zero when no application is set for the scheme; that is not reported.
- A double click to select a word inside a web link opens it on the first release, as a task link is followed.
