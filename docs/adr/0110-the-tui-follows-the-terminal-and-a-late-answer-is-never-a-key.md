# 0110. The TUI follows the terminal's mode, and a late answer is never a key

- Status: Accepted; amends [0047](0047-the-tui-reloads-its-theme-and-density-while-open.md), amended by [0133](0133-the-tui-can-be-drawn-on-the-themes-background.md)
- Date: 2026-12-11

## Context

Point 1 of [0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) says "the terminal is not queried again". #929 contradicted it without a record: the loop asks the terminal for its colours (`OSC 10`, `OSC 11` and `DA1`, 300 ms) on regaining focus and, since a pane of a multiplexer in the background gets no focus reports, every 2 s without input, so that the TUI follows a switch between light and dark.

Two things go wrong when the answer comes after the 300 ms:

- **It arrives as keys.** crossterm 0.29 reads `ESC ]` as `Alt+]`, the text as the characters it spells, `ESC \` as `Alt+\` and a BEL terminator as `Ctrl+g`. The keymap ignores modifiers, so `1`, `0`, `r` and `g` change the view, reload and open "Go to project", and the rest is typed into the picker (`b:abab/b2b2/bfbf11;rgb:2121/2525/2b2b`). The `DA1` reply is dropped by `event::read`.
- **It turns following off.** A `Timeout` was treated as `Silent`, which stops asking for the rest of the session. A timeout is not "unsupported": `UnsupportedTerminal` already tells the terminals that cannot answer, because the `DA1` reply comes first.

## Decision

1. **When it asks.** At startup, on regaining focus once input settles, and when idle. Over SSH only on focus. It never asks with input waiting. This replaces point 1 of 0047.
2. **`Late` is not `Silent`.** `TerminalAnswer::Late` is a `Timeout`; `Silent` stays for a terminal that cannot answer or a broken pipe, and only `Silent` turns asking off. The mapping is the pure `answer_of`. `Io::terminal_theme` returns `Option<TerminalAnswer>`, `None` for "not asked".
3. **Backoff.** Each `Late` doubles the idle interval, from 2 s up to 64 s, and the first answer with colours brings it back to 2 s. Focus always asks. A terminal that never answers blocks the loop at most 300 ms every 64 s.
4. **A late answer is never a key.** `runtime/late_reply.rs`, a pure state machine over events that is always on, holds an `Alt+]` and the characters of an answer (`0-9 ; : / a-f A-F r g`) that follow, and swallows them all at an `Alt+\` or `Ctrl+g`. Any other event, more than 64 held events, or 100 ms (`REPLY_GAP`) without the next one gives back what was held, in order, so no real key is lost. It is always on because a person does not type `Alt+]` and `1` in a burst, and it covers startup and several answers in a row.

## Consequences

- A late answer is not used for its colours: the next question will be.
- An answer cut before its `Alt+]` still escapes; the terminal writes it at once and the backoff makes it rarer.
- A real `Alt+]` waits up to 100 ms before it is handled.

## Alternatives considered

- **Mode 2031** (the terminal reports the switch by itself, `CSI ? 997 ; n n`). With crossterm 0.29 the parser keeps all input until a `c` or a `u` arrives, so it would eat keys; it needs a parser of our own or crossterm's support.
- **Not asking when idle.** A pane in the background would never follow the switch.
- **Filtering only while a question is open.** It would not cover the answers that come after it, which is the case.
